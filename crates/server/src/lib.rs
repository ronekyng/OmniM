use axum::http::{header, HeaderValue};
use axum::{
    extract::{DefaultBodyLimit, Path, Query, Request, State},
    http::{Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Json, Response},
    routing::{delete, get, post, put},
    Router,
};
use omnim_amir::{AmirConfig, AmirEngine, AmirError};
use omnim_core as c;
use omnim_model::{Project, LIBRARY};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path as FsPath, PathBuf},
    sync::Arc,
};
use tokio::sync::RwLock;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;
use uuid::Uuid;

pub mod mutation;
use mutation::ApiError;

/// Shared application state: project + Omcom executor + AMIR AI engine
pub struct AppState {
    pub project: SharedProject,
    pub executor: RwLock<omnim_omcom::Executor>,
    pub amir: Option<AmirEngine>,
    /// Current project file. Mutable so Save-As can retarget the session;
    /// `None` means ephemeral (no writes).
    pub save_path: RwLock<Option<String>>,
    /// Root for project files (`OMNIM_PROJECTS_DIR` or the project's parent
    /// directory). Open/Save-As reject paths that resolve outside it.
    pub projects_root: PathBuf,
    /// Whether a project has been explicitly opened/created in this server
    /// session. The workspace is gated on this (UI-DAT-01).
    pub session_open: RwLock<bool>,
    /// SECURITY_PRIVACY §2 (UI-SEC-01): bind/auth facts for the local-only
    /// notice surfaces (banner, about/settings dialog).
    pub system: SystemInfo,
    /// DATA_INTEGRITY §6 (UI-DAT-08): the on-disk fingerprint recorded when the
    /// file was opened/saved, used to detect external modification.
    pub file_state: RwLock<Option<FileState>>,
    /// SECURITY_PRIVACY §3 (UI-SEC-02): local capability role. Server-side
    /// enforcement is authoritative; UI hiding is usability only.
    pub role: Role,
}

/// SECURITY_PRIVACY §3 (UI-SEC-02): capability roles. The local service has no
/// authentication; `OMNIM_ROLE` selects the session capability, defaulting to
/// `admin` for the single-user local app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Viewer,
    Modeler,
    Admin,
}

impl Role {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "viewer" => Some(Self::Viewer),
            "modeler" => Some(Self::Modeler),
            "admin" => Some(Self::Admin),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Viewer => "viewer",
            Self::Modeler => "modeler",
            Self::Admin => "admin",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Viewer => 0,
            Self::Modeler => 1,
            Self::Admin => 2,
        }
    }

    pub fn allows(self, required: Self) -> bool {
        self.rank() >= required.rank()
    }
}

#[derive(Clone, Debug)]
pub struct FileState {
    pub path: String,
    pub mtime_ms: u128,
    pub hash: u64,
}

fn fnv1a64_bytes(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn compute_file_state(path: &str) -> Option<FileState> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let bytes = std::fs::read(path).ok()?;
    Some(FileState {
        path: path.to_string(),
        mtime_ms,
        hash: fnv1a64_bytes(&bytes),
    })
}

async fn refresh_file_state(state: &SharedState) {
    let path = state.save_path.read().await.clone();
    let next = path.and_then(|p| compute_file_state(&p));
    *state.file_state.write().await = next;
}

#[derive(Clone, Debug)]
pub struct SystemInfo {
    pub host: String,
    pub port: u16,
}

impl SystemInfo {
    pub fn loopback(&self) -> bool {
        matches!(self.host.as_str(), "127.0.0.1" | "::1" | "localhost")
    }
}

pub type SharedProject = Arc<RwLock<Project>>;
pub type SharedState = Arc<AppState>;

pub fn create_router(project: SharedProject, save_path: Option<String>) -> Router {
    create_router_with_system(
        project,
        save_path,
        SystemInfo {
            host: "127.0.0.1".into(),
            port: 0,
        },
    )
}

pub fn create_router_with_system(
    project: SharedProject,
    save_path: Option<String>,
    system: SystemInfo,
) -> Router {
    create_router_with_role_and_system(project, save_path, system, Role::Admin)
}

/// SECURITY_PRIVACY §3 (UI-SEC-02): build the router with an explicit local
/// capability role (used by role-matrix tests and `OMNIM_ROLE`).
pub fn create_router_with_role(
    project: SharedProject,
    save_path: Option<String>,
    role: Role,
) -> Router {
    create_router_with_role_and_system(
        project,
        save_path,
        SystemInfo {
            host: "127.0.0.1".into(),
            port: 0,
        },
        role,
    )
}

fn create_router_with_role_and_system(
    project: SharedProject,
    save_path: Option<String>,
    system: SystemInfo,
    role: Role,
) -> Router {
    let amir = AmirConfig::from_env().ok().and_then(|cfg| {
        let provider_name = cfg.provider.clone();
        match AmirEngine::new(cfg) {
            Ok(engine) => {
                println!("  AMIR AI engine initialized (provider: {})", provider_name);
                Some(engine)
            }
            Err(e) => {
                println!("  AMIR AI engine initialization failed: {}", e);
                None
            }
        }
    });

    let projects_root = resolve_projects_root(save_path.as_deref());
    let file_state = save_path.as_deref().and_then(compute_file_state);
    let state = Arc::new(AppState {
        project,
        executor: RwLock::new(omnim_omcom::Executor::new()),
        amir,
        save_path: RwLock::new(save_path),
        projects_root,
        session_open: RwLock::new(false),
        system,
        file_state: RwLock::new(file_state),
        role,
    });
    build_router(state)
}

/// UI-FBK-10 §9: the route table is part of the diagnostics bundle. The list
/// below must mirror `build_router` exactly — the unit test next to it scans
/// this source file and fails when a route is added without updating the list.
pub const ROUTE_TABLE: &[&str] = &[
    "/api/administrative",
    "/api/administrative/ancestors/{id}",
    "/api/administrative/code/{code}",
    "/api/administrative/{id}",
    "/api/administrative/{id}/children",
    "/api/amir/chat",
    "/api/amir/describe",
    "/api/amir/explain",
    "/api/amir/translate",
    "/api/assemblies",
    "/api/breakdown",
    "/api/breakdown/{id}",
    "/api/breakdown/{id}/ancestors",
    "/api/breakdown/{id}/children",
    "/api/breakdown/{id}/descendants",
    "/api/breakdown/{id}/link-admin",
    "/api/breakdown/{id}/link-obj",
    "/api/catalog",
    "/api/catalog/export",
    "/api/catalog/import",
    "/api/catalog/instantiate",
    "/api/catalog/preview",
    "/api/catalog/{id}",
    "/api/catalog/{id}/connectors",
    "/api/catalog/{id}/feature-tree",
    "/api/catalog/{id}/params",
    "/api/catalog/{id}/params/{idx}",
    "/api/catalog/{id}/publish",
    "/api/components",
    "/api/components/{id}",
    "/api/components/{id}/features",
    "/api/components/{id}/features/{fid}",
    "/api/components/{id}/rebuild",
    "/api/components/{id}/section",
    "/api/diagnostics",
    "/api/earthwork",
    "/api/export/ifc",
    "/api/genrule",
    "/api/grids",
    "/api/grids/{id}",
    "/api/health",
    "/api/import/ifc",
    "/api/joints",
    "/api/joints/{id}",
    "/api/lifecycle",
    "/api/lifecycle/{id}/link/{obj_id}",
    "/api/materials",
    "/api/measurements",
    "/api/measurements/{id}",
    "/api/mesh",
    "/api/object-types/{type}/properties",
    "/api/objects",
    "/api/objects/{from}/connect/{to}",
    "/api/objects/{id}",
    "/api/objects/{id}/bom",
    "/api/objects/{id}/material",
    "/api/objects/{id}/parent",
    "/api/objects/{id}/prop",
    "/api/objects/properties/batch",
    "/api/objects/{id}/properties",
    "/api/objects/{id}/transform",
    "/api/omcom",
    "/api/project",
    "/api/project/current",
    "/api/project/meta",
    "/api/project/dependencies",
    "/api/project/file-check",
    "/api/project/new",
    "/api/project/open",
    "/api/project/recent",
    "/api/project/save",
    "/api/project/save-as",
    "/api/project/snapshots",
    "/api/project/snapshots/{id}/restore",
    "/api/redo",
    "/api/schedules/openings",
    "/api/series",
    "/api/series/load",
    "/api/series/save",
    "/api/series/{id}",
    "/api/series/{id}/answers",
    "/api/series/{id}/constraints",
    "/api/series/{id}/constraints/{idx}",
    "/api/series/{id}/select",
    "/api/series/{id}/selectors",
    "/api/series/{id}/spec",
    "/api/sketches",
    "/api/sketches/{id}",
    "/api/sketches/{id}/constraints",
    "/api/sketches/{id}/constraints/{idx}",
    "/api/sketches/{id}/entities",
    "/api/sketches/{id}/entities/{idx}",
    "/api/sketches/{id}/extrude",
    "/api/sketches/{id}/revolve",
    "/api/sketches/{id}/solve",
    "/api/changelog",
    "/api/stats",
    "/api/system",
    "/api/terrain/{id}/contours",
    "/api/terrain/{id}/elevation",
    "/api/tree",
    "/api/undo",
    "/api/undo-status",
];

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Stable hash of the sorted route table (diagnostics only, no security role).
pub fn routes_hash() -> String {
    let joined = ROUTE_TABLE.join("\n");
    format!("{:016x}", fnv1a64(joined.as_bytes()))
}

/// TELEMETRY §7: in-app release notes without a network link — the changelog
/// is embedded at build time, so the entry works offline and cannot dead-link.
async fn changelog() -> impl IntoResponse {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/markdown; charset=utf-8",
        )],
        include_str!("../../../docs/status/CHANGELOG.md"),
    )
}

async fn system_info(State(state): State<SharedState>) -> Json<serde_json::Value> {
    let data_dir = state.projects_root.to_string_lossy().into_owned();
    Json(serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "host": state.system.host,
        "port": state.system.port,
        "loopback": state.system.loopback(),
        "auth": "none",
        "role": state.role.as_str(),
        "data_dir": data_dir,
    }))
}

async fn diagnostics() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "server_version": env!("CARGO_PKG_VERSION"),
        "routes_hash": routes_hash(),
        "route_count": ROUTE_TABLE.len(),
    }))
}

/// SECURITY_PRIVACY §3 (UI-SEC-02): classify a request's required role.
/// Reads are viewer; project/model edits are modeler; catalog/series editing,
/// project settings and diagnostics are admin. Analysis POSTs stay readable.
fn is_admin_mutation(method: &Method, path: &str) -> bool {
    if method == Method::PUT && path == "/api/project/meta" {
        return true;
    }
    if path == "/api/catalog/instantiate" || path == "/api/catalog/preview" {
        return false;
    }
    if path == "/api/catalog"
        || path.starts_with("/api/catalog/")
        || path == "/api/materials"
        || path.starts_with("/api/materials/")
        || path == "/api/components"
        || path.starts_with("/api/components/")
    {
        return true;
    }
    if path == "/api/series/save" {
        return true;
    }
    if path == "/api/series" || path.starts_with("/api/series/") {
        // Loading external series into the session and selecting from a
        // series create project content (modeler); definition edits are admin.
        return path != "/api/series/load" && !path.ends_with("/select");
    }
    false
}

fn required_role(method: &Method, path: &str) -> Role {
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        if path == "/api/diagnostics" {
            Role::Admin
        } else {
            Role::Viewer
        }
    } else if method == Method::POST
        && (path == "/api/earthwork"
            || path == "/api/catalog/preview"
            || path.starts_with("/api/amir/"))
    {
        Role::Viewer
    } else if is_admin_mutation(method, path) {
        Role::Admin
    } else {
        Role::Modeler
    }
}

/// SECURITY_PRIVACY §3 (UI-SEC-02): server-side capability enforcement. UI
/// hiding is usability only; every mutating endpoint is checked here.
async fn role_guard(State(state): State<SharedState>, req: Request, next: Next) -> Response {
    let required = required_role(req.method(), req.uri().path());
    if !state.role.allows(required) {
        return (
            StatusCode::FORBIDDEN,
            format!(
                "OMNI-AUTH-0001: operation requires role '{}' (current role '{}')",
                required.as_str(),
                state.role.as_str()
            ),
        )
            .into_response();
    }
    next.run(req).await
}

fn build_router(state: SharedState) -> Router {
    let guard_state = state.clone();
    Router::new()
        .route("/api/health", get(health))
        .route("/api/diagnostics", get(diagnostics))
        .route("/api/system", get(system_info))
        .route("/api/changelog", get(changelog))
        .route("/api/project", get(get_project))
        .route("/api/project/save", post(save_project))
        .route("/api/project/save-as", post(save_project_as))
        .route("/api/project/recent", get(list_projects))
        .route("/api/project/current", get(current_project))
        // 2026-11-03 G2 UI-DAT-07: project metadata
        .route("/api/project/meta", get(get_project_meta).put(update_project_meta))
        .route("/api/project/dependencies", get(project_dependencies))
        .route("/api/project/file-check", get(check_project_file))
        // DATA_INTEGRITY §7 (UI-DAT-10): named snapshots for destructive ops.
        .route(
            "/api/project/snapshots",
            get(list_snapshots),
        )
        .route(
            "/api/project/snapshots/{id}/restore",
            post(restore_snapshot),
        )
        .route("/api/project/new", post(new_project))
        .route("/api/project/open", post(open_project))
        .route("/api/tree", get(get_tree))
        .route("/api/stats", get(get_stats))
        .route("/api/objects", get(list_objects))
        .route(
            "/api/objects/{id}",
            get(get_object).put(update_object).delete(delete_object),
        )
        .route("/api/objects", post(create_object))
        .route("/api/objects/{id}/prop", put(set_property))
        .route(
            "/api/object-types/{type}/properties",
            get(get_object_type_properties),
        )
        .route("/api/objects/{id}/bom", get(object_bom))
        .route("/api/objects/{id}/properties", put(update_properties))
        .route(
            "/api/objects/properties/batch",
            post(batch_update_properties),
        )
        .route("/api/objects/{id}/transform", put(transform_object))
        .route("/api/objects/{id}/parent", put(set_parent))
        .route("/api/objects/{from}/connect/{to}", post(connect))
        .route("/api/materials", get(list_materials).post(create_material))
        .route("/api/objects/{id}/material", put(assign_material))
        .route(
            "/api/measurements",
            get(list_measurements).post(create_measurement),
        )
        .route("/api/measurements/{id}", delete(delete_measurement))
        // 2026-10-29 P8-S1: grid datum
        .route("/api/grids", get(list_grids).post(create_grid))
        .route("/api/grids/{id}", put(update_grid).delete(delete_grid))
        // 2026-11-03 Phase 8-4: motion joints (ASSEMBLY §9)
        .route("/api/joints", get(list_joints).post(create_joint))
        .route("/api/joints/{id}", put(update_joint).delete(delete_joint))
        // 2026-11-03 Phase 8-2: terrain elevation query + grid earthwork
        .route("/api/terrain/{id}/elevation", get(terrain_elevation))
        // 2026-12-25 8-2-S1: terrain contour extraction + persistence
        .route("/api/terrain/{id}/contours", post(terrain_contours))
        .route("/api/earthwork", post(earthwork_balance))
        // 2026-11-03 Phase 8-1: door/window schedule over a container subtree
        .route("/api/schedules/openings", get(openings_schedule))
        .route("/api/lifecycle", get(list_lifecycle).post(create_lifecycle))
        .route("/api/lifecycle/{id}/link/{obj_id}", post(link_record))
        .route(
            "/api/administrative",
            get(list_administrative).post(create_administrative),
        )
        .route(
            "/api/administrative/{id}",
            get(get_administrative).delete(delete_administrative),
        )
        .route("/api/administrative/{id}/children", get(get_admin_children))
        .route(
            "/api/administrative/ancestors/{id}",
            get(get_admin_ancestors),
        )
        .route("/api/administrative/code/{code}", get(get_admin_by_code))
        .route("/api/breakdown", get(list_breakdown).post(create_breakdown))
        .route(
            "/api/breakdown/{id}",
            get(get_breakdown).delete(delete_breakdown),
        )
        .route("/api/breakdown/{id}/children", get(get_breakdown_children))
        .route(
            "/api/breakdown/{id}/descendants",
            get(get_breakdown_descendants),
        )
        .route(
            "/api/breakdown/{id}/ancestors",
            get(get_breakdown_ancestors),
        )
        .route("/api/breakdown/{id}/link-obj", post(link_breakdown_object))
        .route("/api/breakdown/{id}/link-admin", post(link_breakdown_admin))
        .route("/api/omcom", post(execute_omcom))
        .route("/api/mesh", get(get_mesh))
        .route("/api/export/ifc", get(export_ifc))
        // The 100 MB ceiling is an IFC-import need only; keeping it global
        // turned every JSON endpoint into a 100 MB bomb (`UI-SEC-04`).
        .route(
            "/api/import/ifc",
            post(import_ifc).layer(DefaultBodyLimit::max(100 * 1024 * 1024)),
        )
        .route("/api/genrule", post(genrule_create))
        .route("/api/undo", post(undo))
        .route("/api/redo", post(redo))
        .route("/api/undo-status", get(undo_status))
        .route("/api/amir/translate", post(amir_translate))
        .route("/api/amir/chat", post(amir_chat))
        .route("/api/amir/describe", post(amir_describe))
        .route("/api/amir/explain", post(amir_explain))
        .route("/api/sketches", get(list_sketches).post(create_sketch))
        .route(
            "/api/sketches/{id}",
            get(get_sketch).put(update_sketch).delete(delete_sketch),
        )
        .route("/api/sketches/{id}/entities", post(add_sketch_entity))
        .route(
            "/api/sketches/{id}/constraints",
            post(add_sketch_constraint),
        )
        .route("/api/sketches/{id}/solve", post(solve_sketch))
        .route(
            "/api/sketches/{id}/entities/{idx}",
            put(update_sketch_entity).delete(delete_sketch_entity),
        )
        .route(
            "/api/sketches/{id}/constraints/{idx}",
            delete(remove_sketch_constraint),
        )
        .route("/api/sketches/{id}/extrude", post(extrude_sketch_handler))
        .route("/api/sketches/{id}/revolve", post(revolve_sketch_handler))
        .route(
            "/api/components",
            get(list_components).post(create_component_handler),
        )
        .route(
            "/api/components/{id}",
            get(get_component).delete(delete_component),
        )
        .route(
            "/api/components/{id}/features",
            get(list_features).post(add_feature_handler),
        )
        .route(
            "/api/components/{id}/features/{fid}",
            put(update_feature_handler).delete(remove_feature_handler),
        )
        .route(
            "/api/components/{id}/rebuild",
            post(rebuild_component_handler),
        )
        .route("/api/components/{id}/section", get(section_handler))
        // === Catalog routes ===
        .route("/api/catalog", get(list_catalog).post(create_component_def))
        .route(
            "/api/catalog/{id}",
            get(get_component_def)
                .put(update_component_def)
                .delete(delete_component_def),
        )
        .route("/api/catalog/{id}/params", post(add_component_param))
        .route(
            "/api/catalog/{id}/params/{idx}",
            put(update_component_param).delete(delete_component_param),
        )
        .route("/api/catalog/{id}/connectors", post(add_connector))
        .route("/api/catalog/{id}/feature-tree", put(assign_feature_tree))
        .route("/api/catalog/{id}/publish", post(publish_component))
        .route("/api/catalog/export", post(export_catalog_handler))
        .route("/api/catalog/import", post(import_catalog_handler))
        // === Series routes ===
        .route("/api/series", get(list_series).post(create_series_handler))
        .route("/api/series/save", post(save_series_handler))
        .route("/api/series/load", post(load_series_handler))
        .route(
            "/api/series/{id}",
            get(get_series)
                .put(update_series_handler)
                .delete(delete_series_handler),
        )
        .route("/api/series/{id}/selectors", post(add_selector_handler))
        .route("/api/series/{id}/answers", post(add_answer_handler))
        .route("/api/series/{id}/spec", post(add_spec_component_handler))
        .route(
            "/api/series/{id}/constraints",
            post(add_param_constraint_handler),
        )
        .route(
            "/api/series/{id}/constraints/{idx}",
            put(update_param_constraint_handler).delete(delete_param_constraint_handler),
        )
        .route("/api/series/{id}/select", post(select_from_series))
        .route("/api/catalog/instantiate", post(instantiate_from_catalog))
        .route("/api/catalog/preview", post(preview_catalog_component))
        // 2026-10-30 assembly container (docs/specification/ASSEMBLY.md)
        .route("/api/assemblies", post(create_assembly_handler))
        .fallback_service(ServeDir::new("web"))
        // SECURITY_PRIVACY §5 (UI-SEC-04): client hardening headers. The CSP
        // matches the contract; `unsafe-inline` styles are required by the
        // design tokens and third-party viewport CSS.
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; script-src 'self'; connect-src 'self'",
            ),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .with_state(state)
        .layer(middleware::from_fn_with_state(guard_state, role_guard))
}

async fn health() -> &'static str {
    "ok"
}

async fn get_project(State(state): State<SharedState>) -> Json<Project> {
    Json(state.project.read().await.clone())
}

/// POST /api/project/save — explicit persistence point.
///
/// Independent of `OMNIM_EPHEMERAL`-driven auto-save, the client can force a
/// save. Responds 200 with the path that was written, or 400 when persistence
/// is disabled, 500 on write failure.
/// GET /api/project/file-check — DATA_INTEGRITY §6 (UI-DAT-08).
async fn check_project_file(State(state): State<SharedState>) -> Json<serde_json::Value> {
    let recorded = state.file_state.read().await.clone();
    let Some(recorded) = recorded else {
        return Json(
            serde_json::json!({ "tracked": false, "changed": false, "missing": false, "hash_changed": false }),
        );
    };
    let Some(current) = compute_file_state(&recorded.path) else {
        return Json(serde_json::json!({
            "tracked": true, "changed": true, "missing": true, "hash_changed": true
        }));
    };
    // The server auto-persists every mutation, so an mtime change alone is not
    // proof of an external write. Compare the on-disk bytes with what the
    // in-memory project serialises to right now; only a content difference is
    // an external modification (UI-DAT-08).
    let in_memory = {
        let p = state.project.read().await;
        serde_json::to_string_pretty(&*p).ok()
    };
    let equal = in_memory
        .as_deref()
        .and_then(|json| {
            std::fs::read(&recorded.path)
                .ok()
                .map(|bytes| bytes == json.as_bytes())
        })
        .unwrap_or(false);
    let hash_changed = current.hash != recorded.hash;
    Json(serde_json::json!({
        "tracked": true,
        "changed": !equal && hash_changed,
        "missing": false,
        "hash_changed": hash_changed,
    }))
}

#[derive(Serialize)]
struct MissingSeries {
    id: String,
    name: String,
    affected_objects: usize,
}

#[derive(Serialize)]
struct MissingComponentDef {
    id: String,
    name: String,
    affected_objects: usize,
}

#[derive(Serialize)]
struct MissingExternalFile {
    series_id: String,
    name: String,
    path: String,
}

#[derive(Serialize)]
struct DependencyReport {
    ok: bool,
    missing_series: Vec<MissingSeries>,
    missing_component_defs: Vec<MissingComponentDef>,
    missing_external_files: Vec<MissingExternalFile>,
    affected_objects: usize,
}

/// GET /api/project/dependencies — DATA_INTEGRITY §2.4 (UI-DAT-09).
///
/// Compares every catalog reference held by an object against what the server
/// can actually resolve (the project series store and the session library),
/// and checks that each standalone external series file still exists. The
/// report is informational: it never blocks opening or editing.
async fn project_dependencies(State(state): State<SharedState>) -> Json<DependencyReport> {
    let project = state.project.read().await;
    let library = LIBRARY.read().unwrap();
    let catalog = library.as_ref().map(|l| &l.catalog);

    let mut series: HashMap<String, (String, usize)> = HashMap::new();
    let mut defs: HashMap<String, (String, usize)> = HashMap::new();
    let mut affected: std::collections::HashSet<String> = std::collections::HashSet::new();

    for obj in project.objects.list() {
        let Some(cr) = obj.catalog_ref.as_ref() else {
            continue;
        };
        if !cr.series_id.is_empty()
            && project.series.get(&cr.series_id).is_none()
            && project.series.find_by_name(&cr.series_id).is_none()
        {
            let name = project
                .external_series_refs
                .iter()
                .find(|r| r.id == cr.series_id)
                .map(|r| r.name.clone())
                .unwrap_or_else(|| cr.series_id.clone());
            series.entry(cr.series_id.clone()).or_insert((name, 0)).1 += 1;
            affected.insert(obj.id.clone());
        }
        if !cr.component_def_id.is_empty()
            && !catalog
                .map(|c| {
                    c.get(&cr.component_def_id).is_some()
                        || c.find_by_name(&cr.component_def_id).is_some()
                })
                .unwrap_or(false)
        {
            defs.entry(cr.component_def_id.clone())
                .or_insert((cr.component_def_id.clone(), 0))
                .1 += 1;
            affected.insert(obj.id.clone());
        }
    }

    let missing_external_files: Vec<MissingExternalFile> = project
        .external_series_refs
        .iter()
        .filter(|r| r.source == "standalone")
        .filter_map(|r| {
            let path = r.path.as_ref()?;
            if FsPath::new(path).exists() {
                None
            } else {
                Some(MissingExternalFile {
                    series_id: r.id.clone(),
                    name: r.name.clone(),
                    path: path.clone(),
                })
            }
        })
        .collect();

    let missing_series: Vec<MissingSeries> = series
        .into_iter()
        .map(|(id, (name, affected_objects))| MissingSeries {
            id,
            name,
            affected_objects,
        })
        .collect();
    let missing_component_defs: Vec<MissingComponentDef> = defs
        .into_iter()
        .map(|(id, (name, affected_objects))| MissingComponentDef {
            id,
            name,
            affected_objects,
        })
        .collect();
    let ok = missing_series.is_empty()
        && missing_component_defs.is_empty()
        && missing_external_files.is_empty();
    Json(DependencyReport {
        ok,
        missing_series,
        missing_component_defs,
        missing_external_files,
        affected_objects: affected.len(),
    })
}

// ============================================================
// DATA_INTEGRITY §7 (UI-DAT-10): named snapshots for destructive ops
// ============================================================

#[derive(Serialize, Clone)]
struct SnapshotMeta {
    id: String,
    label: String,
    created_at: u64,
    object_count: usize,
    command_id: String,
}

#[derive(Serialize, Deserialize)]
struct SnapshotRecord {
    id: String,
    label: String,
    created_at: u64,
    object_count: usize,
    command_id: String,
    project: Project,
}

fn unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Snapshots live next to the project file (`<project dir>/.omnim.snapshots/`).
async fn snapshots_dir(state: &AppState) -> Option<PathBuf> {
    let path = state.save_path.read().await.clone()?;
    let parent = FsPath::new(&path).parent()?;
    let parent = if parent.as_os_str().is_empty() {
        FsPath::new(".")
    } else {
        parent
    };
    Some(parent.join(".omnim.snapshots"))
}

/// Write a named snapshot before a destructive operation. A no-op when the
/// session has no project path (ephemeral mode). Returns the snapshot id.
async fn write_snapshot(
    state: &AppState,
    project: &Project,
    label: &str,
    command_id: &str,
) -> Option<String> {
    let dir = snapshots_dir(state).await?;
    if std::fs::create_dir_all(&dir).is_err() {
        return None;
    }
    let record = SnapshotRecord {
        id: Uuid::new_v4().to_string(),
        label: label.to_string(),
        created_at: unix_secs(),
        object_count: project.objects.len(),
        command_id: command_id.to_string(),
        project: project.clone(),
    };
    let path = dir.join(format!("{}.json", record.id));
    let json = serde_json::to_string_pretty(&record).ok()?;
    if std::fs::write(&path, json).is_err() {
        return None;
    }
    Some(record.id)
}

fn read_snapshot(dir: &FsPath, id: &str) -> Option<SnapshotRecord> {
    // Defence in depth: only UUID-shaped ids can name a snapshot file.
    Uuid::parse_str(id).ok()?;
    let content = std::fs::read_to_string(dir.join(format!("{id}.json"))).ok()?;
    serde_json::from_str(&content).ok()
}

/// GET /api/project/snapshots — named snapshots, newest first.
async fn list_snapshots(State(state): State<SharedState>) -> Json<Vec<SnapshotMeta>> {
    let Some(dir) = snapshots_dir(&state).await else {
        return Json(Vec::new());
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Json(Vec::new());
    };
    let mut metas: Vec<SnapshotMeta> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                return None;
            }
            let content = std::fs::read_to_string(&path).ok()?;
            let record: SnapshotRecord = serde_json::from_str(&content).ok()?;
            Some(SnapshotMeta {
                id: record.id,
                label: record.label,
                created_at: record.created_at,
                object_count: record.object_count,
                command_id: record.command_id,
            })
        })
        .collect();
    metas.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Json(metas)
}

/// POST /api/project/snapshots/{id}/restore — replace the session with the
/// snapshot. The replacement is recorded as one undo step, so it is undoable
/// for the rest of the session (DATA_INTEGRITY §7).
async fn restore_snapshot(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let dir = snapshots_dir(&state)
        .await
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "persistence is disabled".into()))?;
    let record = read_snapshot(&dir, &id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("snapshot '{id}' not found")))?;

    let mut p = state.project.write().await;
    let before = p.clone();
    *p = record.project;
    {
        let mut exe = state.executor.write().await;
        exe.record_project_replace(before, &p);
    }
    let save_path = state.save_path.read().await.clone();
    mutation::persist(&save_path, &p);
    drop(p);
    refresh_file_state(&state).await;
    Ok(Json(serde_json::json!({
        "success": true,
        "snapshot": id,
        "object_count": record.object_count,
    })))
}

#[derive(Deserialize)]
struct BatchPropertiesRequest {
    ids: Vec<String>,
    properties: HashMap<String, String>,
}

/// POST /api/objects/properties/batch — apply the same property values to a
/// selection as one undo step. DATA_INTEGRITY §7: a batch touching more than
/// 20 objects takes a named snapshot first.
async fn batch_update_properties(
    State(state): State<SharedState>,
    Json(req): Json<BatchPropertiesRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if req.ids.is_empty() {
        return Err(ApiError::bad_request("ids must not be empty"));
    }
    if req.properties.is_empty() {
        return Err(ApiError::bad_request("properties must not be empty"));
    }
    let mut p = state.project.write().await;
    for id in &req.ids {
        if !p.objects.contains(id) {
            return Err(ApiError::not_found(format!("object '{id}' not found")));
        }
    }
    if req.ids.len() > 20 {
        write_snapshot(&state, &p, "Batch property update", "BATCH_SET_PROPERTY").await;
    }
    let mut ops = Vec::with_capacity(req.ids.len() * req.properties.len());
    for id in &req.ids {
        for (name, value) in &req.properties {
            ops.push(mutation::op_set_property(id, name, value));
        }
    }
    let save_path = state.save_path.read().await.clone();
    let before = p.clone();
    let mut exe = state.executor.write().await;
    exe.begin_transaction().map_err(ApiError::internal)?;
    let result = mutation::apply_locked(&save_path, &mut exe, c::Action::SetProperty, ops, &mut p);
    if result.success {
        // One undo step for the whole batch.
        exe.commit_as_replace(before, &p)
            .map_err(ApiError::internal)?;
    } else {
        let _ = exe.rollback(&mut p);
    }
    drop(exe);
    drop(p);
    mutation::require_success(result)?;
    Ok(Json(serde_json::json!({ "updated": req.ids.len() })))
}

async fn save_project(
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let Some(path) = state.save_path.read().await.clone() else {
        return Err((
            StatusCode::BAD_REQUEST,
            "persistence is disabled (OMNIM_EPHEMERAL=1)".into(),
        ));
    };
    // UI-DAT-08: never overwrite a file that changed outside the app. The
    // server auto-persists mutations, so the on-disk bytes normally equal the
    // in-memory serialisation; a difference means an external write.
    {
        let p = state.project.read().await;
        if let Ok(in_memory) = serde_json::to_string_pretty(&*p) {
            if let Ok(disk) = std::fs::read(&path) {
                if disk != in_memory.as_bytes() {
                    return Err((
                        StatusCode::CONFLICT,
                        "OMNI-IO-0008: project changed on disk; reload or save as".into(),
                    ));
                }
            }
        }
    }
    let p = state.project.read().await;
    p.save(&path).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("save failed: {}", e),
        )
    })?;
    drop(p);
    refresh_file_state(&state).await;
    Ok(Json(serde_json::json!({ "success": true, "saved": path })))
}

#[derive(Deserialize)]
struct SaveAsRequest {
    path: String,
}

/// POST /api/project/save-as — write the current project to a new file and
/// retarget subsequent explicit saves at it. Paths resolve inside the project
/// root only (`UI-SEC-03`).
async fn save_project_as(
    State(state): State<SharedState>,
    Json(req): Json<SaveAsRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let path = resolve_project_path(&state.projects_root, &req.path)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let p = state.project.read().await;
    p.save(path.to_string_lossy().as_ref()).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("save failed: {}", e),
        )
    })?;
    drop(p);
    *state.save_path.write().await = Some(path.to_string_lossy().into_owned());
    refresh_file_state(&state).await;
    Ok(Json(
        serde_json::json!({ "success": true, "saved": path.to_string_lossy() }),
    ))
}

// ── Project metadata (G2 UI-DAT-07, DATA_INTEGRITY §2.3) ───────────────────

#[derive(Serialize)]
struct ProjectMeta {
    /// Editable; unique within the projects root (rename = file rename).
    name: String,
    description: String,
    author: String,
    /// Display setting only: stored geometry stays metric.
    unit_system: String,
    mode_version: u32,
    /// Read-only: from the project file's mtime (None before first save).
    created_at: Option<u64>,
    modified_at: Option<u64>,
}

/// `GET /api/project/meta` — editable + read-only metadata.
async fn get_project_meta(State(state): State<SharedState>) -> Result<Json<ProjectMeta>, ApiError> {
    let p = state.project.read().await;
    let save_path = state.save_path.read().await.clone();
    let (created_at, modified_at) = save_path
        .as_deref()
        .map(FsPath::new)
        .map(|path| {
            let meta = std::fs::metadata(path).ok();
            (
                created_of(path, meta.as_ref()),
                meta.and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs()),
            )
        })
        .unwrap_or((None, None));
    Ok(Json(ProjectMeta {
        name: p.name.clone(),
        description: p.description.clone(),
        author: p.author.clone(),
        unit_system: p.unit_system.as_str().to_string(),
        mode_version: 1,
        created_at,
        modified_at,
    }))
}

fn created_of(path: &FsPath, meta: Option<&std::fs::Metadata>) -> Option<u64> {
    meta.and_then(|m| m.created().ok())
        .or_else(|| meta.and_then(|m| m.modified().ok()))
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        // Be honest rather than wrong: no created-time on platforms without it
        // falls back to `modified` once more at call-time (close for projects
        // saved once on day one); a true created stamp needs a meta record.
        .or_else(|| None)
        .filter(|v| {
            let _ = path;
            true
        })
}

#[derive(Deserialize)]
struct ProjectMetaRequest {
    /// Rename: slug-unique in the projects root (409 when taken).
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    unit_system: Option<String>,
}

/// `PUT /api/project/meta` — edit + persist. A save_path rename is a single
/// write-to-new-file-then-delete-old-file transaction: on any failure the old
/// project file survives.
///
/// Write-path note: project-file-level metadata lives **outside** the object
/// undo model (like `new_project` / `open_project`), so the handler holds the
/// project write lock directly; official `check_write_paths.py` entry.
#[allow(dead_code)]
async fn update_project_meta(
    State(state): State<SharedState>,
    Json(req): Json<ProjectMetaRequest>,
) -> Result<Json<ProjectMeta>, (StatusCode, String)> {
    // Validate first (unit system, rename target) before touching state.
    let unit_system = req
        .unit_system
        .as_deref()
        .map(omnim_model::UnitSystem::parse)
        .map(|parsed| {
            parsed.ok_or((
                StatusCode::BAD_REQUEST,
                format!(
                    "unknown unit_system '{}' (metric | imperial)",
                    req.unit_system.clone().unwrap_or_default()
                ),
            ))
        })
        .transpose()?;

    let mut p = state.project.write().await;
    let old_path = state.save_path.read().await.clone();

    if let Some(new_name) = req.name.as_deref() {
        let new_name = new_name.trim();
        if new_name.is_empty() {
            return Err((StatusCode::BAD_REQUEST, "project name is required".into()));
        }
        if new_name != p.name {
            let file_name = format!("{}.omnim", slugify_project_name(new_name));
            let root = resolve_projects_root(old_path.as_deref());
            let target = root.join(&file_name);
            let target = resolve_project_path(&root, &file_name)
                .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            std::fs::create_dir_all(&root)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
            if let Some(old) = old_path.as_deref() {
                if std::fs::canonicalize(&target)
                    .ok()
                    .zip(std::fs::canonicalize(old).ok())
                    .map(|(a, b)| a == b)
                    .unwrap_or(false)
                {
                    // Same file, pure in-place name change.
                } else if target.exists() {
                    return Err((
                        StatusCode::CONFLICT,
                        format!(
                            "a project named '{}' already exists in this root",
                            target.file_stem().unwrap_or_default().to_string_lossy()
                        ),
                    ));
                }
            }
            p.name = new_name.to_string();
            p.save(target.to_string_lossy().as_ref()).map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("save failed: {}", e),
                )
            })?;
            if let Some(old) = old_path.as_deref() {
                if let Ok(of) = std::fs::canonicalize(old) {
                    if of != std::fs::canonicalize(&target).unwrap_or_else(|_| of.clone()) {
                        std::fs::remove_file(of).ok();
                    }
                }
            }
            *state.save_path.write().await = Some(target.to_string_lossy().into_owned());
        } else {
            p.name = new_name.to_string();
        }
    }

    if let Some(description) = req.description {
        p.description = description;
    }
    if let Some(author) = req.author {
        p.author = author;
    }
    if let Some(unit) = unit_system {
        p.unit_system = unit;
    }
    let save_path = state.save_path.read().await.clone();
    mutation::persist(&save_path, &p);

    // Build the response inline: same values as GET (name from the freshly
    // updated project; timestamps from the (possibly new) save path).
    let sp = state.save_path.read().await.clone();
    let (created_at, modified_at) = sp
        .as_deref()
        .map(FsPath::new)
        .map(|path| {
            let md = std::fs::metadata(path).ok();
            (
                created_of(path, md.as_ref()),
                md.and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs()),
            )
        })
        .unwrap_or((None, None));
    Ok(Json(ProjectMeta {
        name: p.name.clone(),
        description: p.description.clone(),
        author: p.author.clone(),
        unit_system: p.unit_system.as_str().to_string(),
        mode_version: 1,
        created_at,
        modified_at,
    }))
}
// ============================================================
// Project session (project home: new / open / recent)
// ============================================================

/// Default project root: `OMNIM_PROJECTS_DIR`, else `~/.omnim/projects`.
pub fn default_projects_root() -> PathBuf {
    if let Ok(dir) = std::env::var("OMNIM_PROJECTS_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    dirs::home_dir()
        .map(|home| home.join(".omnim").join("projects"))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn resolve_projects_root(save_path: Option<&str>) -> PathBuf {
    if let Ok(dir) = std::env::var("OMNIM_PROJECTS_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Some(path) = save_path {
        if let Some(parent) = FsPath::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                return parent.to_path_buf();
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn slugify_project_name(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "project".into()
    } else {
        slug.to_string()
    }
}

/// Resolve a project path inside `root`, rejecting traversal and symlink
/// escapes (`UI-SEC-03`). The file need not exist (New/Save-As), but its
/// parent must, and the resolved path must stay under the canonical root.
fn resolve_project_path(root: &FsPath, input: &str) -> Result<PathBuf, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("path is required".into());
    }
    let candidate = FsPath::new(trimmed);
    if candidate.extension().and_then(|e| e.to_str()) != Some("omnim") {
        return Err("path must end with .omnim".into());
    }
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let file_name = joined
        .file_name()
        .ok_or_else(|| "path must name a file".to_string())?;
    let parent = joined.parent().unwrap_or(root);
    let canonical_root = root
        .canonicalize()
        .map_err(|e| format!("project root unavailable: {}", e))?;
    let canonical_parent = parent
        .canonicalize()
        .map_err(|e| format!("project directory unavailable: {}", e))?;
    let resolved = canonical_parent.join(file_name);
    if !resolved.starts_with(&canonical_root) {
        return Err("path is outside the allowed project root".into());
    }
    // Reborrow check because the final component may itself be a symlink that
    // points outside the canonical root (`UI-SEC-03` hardening).
    if joined.is_symlink() || joined.exists() {
        match joined.canonicalize() {
            Ok(canonical_file) => {
                if !canonical_file.starts_with(&canonical_root) {
                    return Err("path escapes the project root via symlink".into());
                }
            }
            Err(e) => return Err(format!("path is not resolvable: {}", e)),
        }
    }
    Ok(resolved)
}

/// Roots that import/read endpoints may read from (`UI-SEC-01`/`UI-SEC-02`).
/// Covers the workspace projects root, the per-user `.omnim` directory, the
/// server working directory and any extra `OMNIM_IMPORT_ROOTS` entries
/// (colon-separated). Everything else is rejected, closing the arbitrary
/// file-read primitive that import endpoints otherwise form.
fn import_roots(state: &AppState) -> Vec<PathBuf> {
    let mut roots = vec![state.projects_root.clone()];
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".omnim"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    if let Ok(extra) = std::env::var("OMNIM_IMPORT_ROOTS") {
        for part in extra.split(':').filter(|s| !s.trim().is_empty()) {
            roots.push(PathBuf::from(part.trim()));
        }
    }
    roots
}

/// Resolve a data-file path against the allowed import roots, rejecting
/// traversal and symlink escapes. The file need not exist, but the extension
/// must match and the canonical parent must canonicalize inside a root.
fn resolve_import_path(
    state: &AppState,
    input: &str,
    required_ext: &str,
) -> Result<PathBuf, String> {
    resolve_path_in_roots(input, required_ext, &import_roots(state))
}

/// Pure form of `resolve_import_path` so unit tests can pass explicit roots.
fn resolve_path_in_roots(
    input: &str,
    required_ext: &str,
    roots: &[PathBuf],
) -> Result<PathBuf, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("path is required".into());
    }
    let candidate = FsPath::new(trimmed);
    if candidate.extension().and_then(|e| e.to_str()) != Some(required_ext.trim_start_matches('.'))
    {
        return Err(format!("path must end with {}", required_ext));
    }
    let file_name = candidate
        .file_name()
        .ok_or_else(|| "path must name a file".to_string())?;
    for root in roots {
        // Unavailable roots are skipped, not fatal: some (e.g. home) may not
        // exist in CI sandboxes.
        let Ok(canonical_root) = root.canonicalize() else {
            continue;
        };
        let joined = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            root.join(candidate)
        };
        let Some(parent) = joined.parent() else {
            continue;
        };
        let Ok(canonical_parent) = parent.canonicalize() else {
            continue;
        };
        let resolved = canonical_parent.join(file_name);
        if !resolved.starts_with(&canonical_root) {
            continue;
        }
        // The final component may itself be a symlink pointing outside the
        // root; require the canonicalized file (when it exists) to stay
        // inside, and reject dangling ones.
        if joined.is_symlink() || joined.exists() {
            match joined.canonicalize() {
                Ok(canonical_file) => {
                    if !canonical_file.starts_with(&canonical_root) {
                        continue;
                    }
                }
                Err(_) => continue,
            }
        }
        return Ok(resolved);
    }
    Err(
        "path is outside the allowed import roots (projects root, ~/.omnim, server cwd; add extra roots via colon-separated OMNIM_IMPORT_ROOTS env)".into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "omnim-import-{}-{}",
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn accepts_file_under_allowed_root() {
        let root = temp_root("ok");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        let resolved = resolve_path_in_roots("sub/lib.omnimlib", ".omnimlib", &[root.clone()])
            .expect("nested file inside root resolves");
        assert!(resolved.starts_with(root.canonicalize().unwrap()));
        assert_eq!(resolved.file_name().unwrap(), "lib.omnimlib");
        // Absolute variants resolve the same way.
        let abs = root.join("lib.omnimlib");
        let via_abs =
            resolve_path_in_roots(abs.to_string_lossy().as_ref(), ".omnimlib", &[root.clone()])
                .expect("absolute file inside root resolves");
        assert_eq!(via_abs.file_name().unwrap(), "lib.omnimlib");
    }

    #[test]
    fn rejects_missing_ext_and_traversal() {
        let root = temp_root("ext");
        // Wrong extension is rejected even inside the root.
        assert!(resolve_path_in_roots("/etc/passwd", ".omnimlib", &[root.clone()]).is_err());
        // Traversal escapes the canonical root.
        let resolved = resolve_path_in_roots("../escape.omnimlib", ".omnimlib", &[root.clone()]);
        assert!(resolved.is_err(), "traversal must be rejected");
    }

    #[test]
    fn rejects_symlink_escape() {
        let root = temp_root("symlink");
        let outside = temp_root("outside");
        let target_outside = outside.join("secret.omnimlib");
        std::fs::write(&target_outside, "kept outside").unwrap();
        std::os::unix::fs::symlink(&target_outside, root.join("swap.omnimlib")).unwrap();
        let resolved = resolve_path_in_roots("swap.omnimlib", ".omnimlib", &[root.clone()]);
        assert!(
            resolved.is_err(),
            "symlink to inside-root path escapes containment"
        );
        let _ = root;
        let _ = outside;
    }
}

#[derive(Serialize)]
struct ProjectSummary {
    name: String,
    path: String,
    size: u64,
    modified: Option<u64>,
}

async fn list_projects(
    State(state): State<SharedState>,
) -> Result<Json<Vec<ProjectSummary>>, (StatusCode, String)> {
    std::fs::create_dir_all(&state.projects_root)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let mut projects = Vec::new();
    let entries = std::fs::read_dir(&state.projects_root)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("omnim") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs());
        let name = Project::load(path.to_string_lossy().as_ref())
            .map(|project| project.name)
            .unwrap_or_else(|_| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("project")
                    .to_string()
            });
        projects.push(ProjectSummary {
            name,
            path: path.to_string_lossy().into_owned(),
            size: meta.len(),
            modified,
        });
    }
    projects.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.cmp(&b.name)));
    projects.truncate(20);
    Ok(Json(projects))
}

#[derive(Serialize)]
struct CurrentProject {
    open: bool,
    name: String,
    path: Option<String>,
}

async fn current_project(State(state): State<SharedState>) -> Json<CurrentProject> {
    let p = state.project.read().await;
    Json(CurrentProject {
        open: *state.session_open.read().await,
        name: p.name.clone(),
        path: state.save_path.read().await.clone(),
    })
}

#[derive(Deserialize)]
struct NewProjectRequest {
    name: String,
    #[serde(default)]
    sample: bool,
}

/// Seed a small datum-only sample: two storeys and a four-line grid. Kept
/// geometry-free so it opens instantly and does not depend on the catalog.
fn seed_sample_project(project: &mut Project) {
    use omnim_model::grid::{GridAxis, GridLine};

    for (name, elevation) in [("Ground Floor", 0.0), ("Level 1", 3.9)] {
        let id = project
            .create_object(c::ObjectType::BuildingStorey, name)
            .id
            .clone();
        if let Some(obj) = project.objects.get_mut(&id) {
            obj.elevation = Some(elevation);
        }
    }
    for (label, axis, coordinate) in [
        ("A", GridAxis::AlongX, 0.0),
        ("B", GridAxis::AlongX, 6.0),
        ("1", GridAxis::AlongY, 0.0),
        ("2", GridAxis::AlongY, 8.0),
    ] {
        project.grids.insert(GridLine::new(label, axis, coordinate));
    }
    project.objects.rebuild_children();
}

async fn new_project(
    State(state): State<SharedState>,
    Json(req): Json<NewProjectRequest>,
) -> Result<Json<CurrentProject>, (StatusCode, String)> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "project name is required".into()));
    }
    std::fs::create_dir_all(&state.projects_root)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let file_name = format!("{}.omnim", slugify_project_name(name));
    let path = resolve_project_path(&state.projects_root, &file_name)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    if path.exists() {
        return Err((
            StatusCode::CONFLICT,
            format!(
                "a project named '{}' already exists in this root",
                path.file_stem().unwrap_or_default().to_string_lossy()
            ),
        ));
    }

    let mut project = Project::new(name);
    if req.sample {
        seed_sample_project(&mut project);
    }
    project.save(path.to_string_lossy().as_ref()).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("save failed: {}", e),
        )
    })?;

    let path_string = path.to_string_lossy().into_owned();
    {
        let mut p = state.project.write().await;
        *p = project;
        *state.save_path.write().await = Some(path_string.clone());
        state.executor.write().await.clear_history();
        *state.session_open.write().await = true;
    }
    // UI-DAT-08: a brand-new project starts a fresh tracking baseline (its
    // file was just written above), so reused paths never read as external.
    refresh_file_state(&state).await;
    let p = state.project.read().await;
    Ok(Json(CurrentProject {
        open: true,
        name: p.name.clone(),
        path: Some(path_string),
    }))
}

#[derive(Deserialize)]
struct OpenProjectRequest {
    path: String,
}

async fn open_project(
    State(state): State<SharedState>,
    Json(req): Json<OpenProjectRequest>,
) -> Result<Json<CurrentProject>, (StatusCode, String)> {
    let path = resolve_project_path(&state.projects_root, &req.path)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    if !path.exists() {
        return Err((
            StatusCode::NOT_FOUND,
            format!("project file not found: {}", path.to_string_lossy()),
        ));
    }
    let project = Project::load(path.to_string_lossy().as_ref())
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("open failed: {}", e)))?;
    let path_string = path.to_string_lossy().into_owned();
    let name = project.name.clone();
    {
        let mut p = state.project.write().await;
        *p = project;
        *state.save_path.write().await = Some(path_string.clone());
        state.executor.write().await.clear_history();
        *state.session_open.write().await = true;
    }
    refresh_file_state(&state).await;
    Ok(Json(CurrentProject {
        open: true,
        name,
        path: Some(path_string),
    }))
}

#[derive(Serialize, Clone)]
struct TreeNode {
    id: String,
    name: String,
    object_type: String,
    ifc_class: String,
    has_geometry: bool,
    children: Vec<TreeNode>,
}

async fn get_tree(State(state): State<SharedState>) -> Json<Vec<TreeNode>> {
    let p = state.project.read().await;
    let roots = p.objects.roots();
    Json(
        roots
            .into_iter()
            .map(|obj| build_tree_node(&p, obj))
            .collect(),
    )
}

fn build_tree_node(project: &Project, obj: &omnim_model::OmniObject) -> TreeNode {
    build_tree_node_visited(project, obj, &mut std::collections::HashSet::new())
}

/// Depth/cycle guard (audit 2026-10-30): a parent loop (`A.parent=B`,
/// `B.parent=A`) in hand-edited data must not loop the JSON tree builder
/// forever; each node renders once.
fn build_tree_node_visited(
    project: &Project,
    obj: &omnim_model::OmniObject,
    visited: &mut std::collections::HashSet<String>,
) -> TreeNode {
    if !visited.insert(obj.id.clone()) {
        return TreeNode {
            id: obj.id.clone(),
            name: obj.name.clone(),
            object_type: obj.object_type_name().to_string(),
            ifc_class: obj.ifc_class.clone(),
            has_geometry: obj.geometry.is_some(),
            children: Vec::new(),
        };
    }
    TreeNode {
        id: obj.id.clone(),
        name: obj.name.clone(),
        object_type: obj.object_type_name().to_string(),
        ifc_class: obj.ifc_class.clone(),
        has_geometry: obj.geometry.is_some(),
        children: project
            .objects
            .children_of(&obj.id)
            .into_iter()
            .map(|child| build_tree_node_visited(project, child, visited))
            .collect(),
    }
}

#[derive(Serialize)]
struct StatsResponse {
    name: String,
    object_count: usize,
    material_count: usize,
    lifecycle_record_count: usize,
    connection_count: usize,
    containment_count: usize,
}

async fn get_stats(State(state): State<SharedState>) -> Json<StatsResponse> {
    let p = state.project.read().await;
    Json(StatsResponse {
        name: p.name.clone(),
        object_count: p.objects.len(),
        material_count: p.materials.len(),
        lifecycle_record_count: p.lifecycle.len(),
        connection_count: p.relations.connections().len(),
        containment_count: p.relations.containments().len(),
    })
}

async fn list_objects(State(state): State<SharedState>) -> Json<Vec<omnim_model::OmniObject>> {
    let p = state.project.read().await;
    Json(p.objects.list().into_iter().cloned().collect())
}

async fn get_object(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<omnim_model::OmniObject>, StatusCode> {
    let p = state.project.read().await;
    p.objects
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// One BOM line: an instance with its source, precise mesh metrics and mass.
#[derive(Serialize)]
struct BomRow {
    object_id: String,
    name: String,
    object_type: String,
    kind: String,
    component_def_id: Option<String>,
    series_id: Option<String>,
    /// Backward-compatible bounding-box estimate (m³).
    bbox_volume_m3: Option<f64>,
    /// Precise mesh volume (m³, P8-4) — null when geometry is absent/degenerate.
    volume_m3: Option<f64>,
    /// Mesh surface area (m²).
    surface_area_m2: Option<f64>,
    material_id: Option<String>,
    material_name: Option<String>,
    /// Effective material density (kg/m³, only when > 0).
    density_kg_m3: Option<f64>,
    /// Precise mass (kg) = volume_m3 × density_kg_m3 when both are available.
    mass_kg: Option<f64>,
}

#[derive(Serialize)]
struct BomTotals {
    row_count: usize,
    /// Sum of precise `volume_m3` values (m³).
    total_volume_m3: f64,
    /// Sum of bounding-box estimates (m³), kept for comparison.
    total_bbox_volume_m3: f64,
    /// Sum of mesh surface areas (m²).
    total_surface_area_m2: f64,
    /// Sum of row masses when at least one row has volume and every row with
    /// volume also has mass; otherwise null (never hides missing density).
    total_mass_kg: Option<f64>,
}

#[derive(Serialize)]
struct BomResponse {
    root_id: String,
    /// Type name of the root, so clients can decide whether the BOM is a
    /// container listing (Assembly) or a single-leaf listing.
    root_object_type: String,
    rows: Vec<BomRow>,
    totals: BomTotals,
}

fn round_decimals(value: f64, decimals: i32) -> f64 {
    let factor = 10_f64.powi(decimals);
    (value * factor).round() / factor
}

/// Effective material for BOM mass (P8-4): object.material_id first, then the
/// catalog default_material (by ID or case-insensitive name) from the project
/// material store. Unknown defaults return None instead of guessing a density.
fn resolve_object_material<'a>(
    obj: &omnim_model::OmniObject,
    project: &'a omnim_model::Project,
) -> Option<&'a omnim_core::Material> {
    if let Some(material_id) = &obj.material_id {
        if let Some(material) = project.materials.get(material_id) {
            return Some(material);
        }
    }
    let catalog_ref = obj.catalog_ref.as_ref()?;
    let default_material = {
        let library = omnim_model::LIBRARY.read().ok()?;
        let library = library.as_ref()?;
        let def = library
            .catalog
            .get(&catalog_ref.component_def_id)
            .or_else(|| library.catalog.find_by_name(&catalog_ref.component_def_id))?;
        def.default_material.clone()
    };
    if default_material.is_empty() {
        return None;
    }
    if let Some(material) = project.materials.get(&default_material) {
        return Some(material);
    }
    project.materials.list().into_iter().find(|material| {
        material.name.eq_ignore_ascii_case(&default_material)
            || material.id.eq_ignore_ascii_case(&default_material)
    })
}

fn bom_row(obj: &omnim_model::OmniObject, project: &omnim_model::Project) -> BomRow {
    let kind = if obj.catalog_ref.is_some() {
        "component"
    } else if obj.object_type == c::ObjectType::Part as i32 {
        "part"
    } else {
        "proxy"
    };
    // Catalog Component geometry is authored in millimetres; convert to metres
    // for both bbox and precise mesh metrics (other object types are metres).
    let is_mm_catalog_component =
        obj.catalog_ref.is_some() && obj.object_type == c::ObjectType::Component as i32;
    let bbox_scale = if is_mm_catalog_component { 0.001 } else { 1.0 };
    let bbox_volume_m3 = obj.bbox().and_then(|bbox| {
        let (min, max) = (bbox.min.as_ref()?, bbox.max.as_ref()?);
        let dx = (max.x - min.x).abs() * bbox_scale;
        let dy = (max.y - min.y).abs() * bbox_scale;
        let dz = (max.z - min.z).abs() * bbox_scale;
        if dx <= 0.0 || dy <= 0.0 || dz <= 0.0 {
            None
        } else {
            Some(round_decimals(dx * dy * dz, 6))
        }
    });

    let metrics = obj
        .geometry
        .as_ref()
        .and_then(omnim_model::geometry::geometry_to_mesh)
        .map(|mut mesh| {
            if is_mm_catalog_component {
                mesh = omnim_model::geometry::scale_mesh(&mesh, 0.001);
            }
            omnim_model::geometry::mesh_metrics(&mesh)
        })
        .flatten();
    // Terrain is a surface; its signed volume is not physically meaningful.
    let is_surface_only = obj.object_type == c::ObjectType::TerrainModel as i32;
    let volume_raw = metrics
        .filter(|m| !is_surface_only && m.volume_m3 > 1e-9)
        .map(|m| m.volume_m3);
    let surface_raw = metrics
        .map(|m| m.surface_area_m2)
        .filter(|area| *area > 1e-12);

    let material = resolve_object_material(obj, project);
    let density_raw = material
        .map(|m| m.density)
        .filter(|density| density.is_finite() && *density > 0.0);
    let mass_raw = match (volume_raw, density_raw) {
        (Some(volume), Some(density)) => Some(volume * density),
        _ => None,
    };

    BomRow {
        object_id: obj.id.clone(),
        name: obj.name.clone(),
        object_type: obj.object_type_name().to_string(),
        kind: kind.to_string(),
        component_def_id: obj.catalog_ref.as_ref().map(|r| r.component_def_id.clone()),
        series_id: obj.catalog_ref.as_ref().map(|r| r.series_id.clone()),
        bbox_volume_m3,
        volume_m3: volume_raw.map(|v| round_decimals(v, 6)),
        surface_area_m2: surface_raw.map(|a| round_decimals(a, 6)),
        material_id: material.map(|m| m.id.clone()),
        material_name: material.map(|m| m.name.clone()),
        density_kg_m3: density_raw.map(|d| round_decimals(d, 3)),
        mass_kg: mass_raw.map(|m| round_decimals(m, 3)),
    }
}

/// `GET /api/objects/{id}/bom` — Phase 8-4 (ASSEMBLY §1/§8): BOM/quantity rows
/// for an Assembly subtree with precise mesh volume/area and material mass.
async fn object_bom(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<BomResponse>, ApiError> {
    let p = state.project.read().await;
    let root = p
        .objects
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError::not_found(format!("object '{}' not found", id)))?;
    let mut rows: Vec<BomRow> = Vec::new();
    if !p.objects.children_of(&id).is_empty() {
        let mut stack: Vec<omnim_model::OmniObject> = p
            .objects
            .children_of(&id)
            .iter()
            .map(|o| (*o).clone())
            .collect();
        while let Some(obj) = stack.pop() {
            stack.extend(p.objects.children_of(&obj.id).iter().map(|o| (*o).clone()));
            rows.push(bom_row(&obj, &p));
        }
    } else {
        rows.push(bom_row(&root, &p));
    }
    let total_volume_m3 = round_decimals(rows.iter().filter_map(|r| r.volume_m3).sum::<f64>(), 6);
    let total_bbox_volume_m3 =
        round_decimals(rows.iter().filter_map(|r| r.bbox_volume_m3).sum::<f64>(), 6);
    let total_surface_area_m2 = round_decimals(
        rows.iter().filter_map(|r| r.surface_area_m2).sum::<f64>(),
        6,
    );
    let has_volume = rows.iter().any(|r| r.volume_m3.is_some());
    let all_volume_rows_have_mass = rows
        .iter()
        .all(|r| r.volume_m3.is_none() || r.mass_kg.is_some());
    let total_mass_kg = if has_volume && all_volume_rows_have_mass {
        Some(round_decimals(
            rows.iter().filter_map(|r| r.mass_kg).sum::<f64>(),
            3,
        ))
    } else {
        None
    };
    rows.sort_by(|a, b| a.object_type.cmp(&b.object_type).then(a.name.cmp(&b.name)));
    let row_count = rows.len();
    Ok(Json(BomResponse {
        root_id: root.id.clone(),
        root_object_type: root.object_type_name().to_string(),
        rows,
        totals: BomTotals {
            row_count,
            total_volume_m3,
            total_bbox_volume_m3,
            total_surface_area_m2,
            total_mass_kg,
        },
    }))
}

#[derive(Deserialize)]
struct CreateObjectRequest {
    object_type: String,
    name: String,
    description: Option<String>,
    ifc_class: Option<String>,
    tags: Option<Vec<String>>,
    geometry: Option<omnim_core::ParametricGeometry>,
    parent_id: Option<String>,
    /// Datum elevation in meters (P8-S1); meaningful on `storey`.
    #[serde(default)]
    elevation: Option<f64>,
    /// Attach to a `BuildingStorey` datum (P8-S1).
    #[serde(default)]
    level_id: Option<String>,
    /// Vertical-extent constraints (P8-S2, both-or-neither).
    #[serde(default)]
    bottom_level_id: Option<String>,
    #[serde(default)]
    top_level_id: Option<String>,
}

async fn create_object(
    State(state): State<SharedState>,
    Json(req): Json<CreateObjectRequest>,
) -> Result<Json<omnim_model::OmniObject>, ApiError> {
    let mut p = state.project.write().await;
    let mut exe = state.executor.write().await;

    let object_type = parse_type(&req.object_type);
    // Datum/container types are pure hierarchy nodes: a storey must never
    // carry a primitive box. Clients used to send one because `storey` fell
    // through the primitive branch, which made levels render as 5×0.3×3 slabs.
    let geometry = if matches!(
        object_type,
        c::ObjectType::BuildingStorey | c::ObjectType::Building | c::ObjectType::Site
    ) {
        None
    } else {
        req.geometry.clone()
    };

    let parent_id = req.parent_id.clone().unwrap_or_default();
    let instr = c::OmniCommand {
        version: "1.0".into(),
        id: format!(
            "create-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ),
        action: c::Action::CreateObject as i32,
        actor: None,
        target: None,
        operations: vec![c::Operation {
            op: Some(c::operation::Op::CreateObject(c::CreateObjectOperation {
                r#type: object_type as i32,
                name: req.name.clone(),
                description: req.description.clone().unwrap_or_default(),
                geometry: geometry.clone(),
                properties: vec![],
                parent_id,
                elevation: req.elevation,
                level_id: req.level_id,
                bottom_level_id: req.bottom_level_id,
                top_level_id: req.top_level_id,
            })),
        }],
        validation: None,
        timestamp: None,
        metadata: Default::default(),
    };

    let result = exe.execute(&instr, &mut p);
    if !result.success {
        // Validation failures (unknown level_id, bad type, …) are client
        // errors — return the validator's reason, not a bare 500.
        return Err(ApiError::bad_request(result.message));
    }

    let obj_id = result
        .created_ids
        .first()
        .ok_or_else(|| ApiError::internal("create returned no id"))?
        .clone();

    // If parent_id was specified, set up the containment relationship through
    // the executor (MoveObject) so it lands on the undo stack too.
    if let Some(ref pid) = req.parent_id {
        if !pid.is_empty() {
            let op = c::Operation {
                op: Some(c::operation::Op::MoveObject(c::MoveObjectOperation {
                    object_id: obj_id.clone(),
                    new_parent_id: pid.clone(),
                })),
            };
            exe.execute(&mutation::envelope(c::Action::MoveObject, vec![op]), &mut p);
        }
    }

    let obj = p
        .objects
        .get(&obj_id)
        .ok_or_else(|| ApiError::internal("created object vanished"))?
        .clone();

    // Apply extra fields not supported by Omcom CreateObject protocol.
    // The direct write is still recorded as a ModifyObject command so the
    // create+extras pair is fully undo/redo-able (audit 2026-10-30: no
    // path may bypass the undo stack).
    if req.ifc_class.is_some() || req.tags.is_some() {
        let before = p.objects.get(&obj_id).cloned();
        if before.is_some() {
            if let Some(obj) = p.objects.get_mut(&obj_id) {
                if let Some(ifc_class) = &req.ifc_class {
                    obj.ifc_class = ifc_class.clone();
                }
                if let Some(tags) = req.tags.clone() {
                    obj.add_tags(tags);
                }
            }
            if let Some(after) = p.objects.get(&obj_id).cloned() {
                let before = before.unwrap();
                let object_id = after.id.clone();
                exe.push_modify_command(&object_id, &before, after.clone(), Vec::new());
            }
        }
    }

    let save_path = state.save_path.read().await.clone();
    mutation::persist(&save_path, &p);
    Ok(Json(obj))
}

#[derive(Deserialize)]
struct UpdateObjectRequest {
    name: Option<String>,
    description: Option<String>,
    ifc_class: Option<String>,
    tags: Option<Vec<String>>,
    /// Datum elevation in meters (P8-S1).
    #[serde(default)]
    elevation: Option<f64>,
    /// New level attachment; `""` clears it (P8-S1).
    #[serde(default)]
    level_id: Option<String>,
    /// Vertical-extent constraints; `""` clears (P8-S2).
    #[serde(default)]
    bottom_level_id: Option<String>,
    #[serde(default)]
    top_level_id: Option<String>,
}

async fn update_object(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateObjectRequest>,
) -> Result<(), ApiError> {
    if !state.project.read().await.objects.contains(&id) {
        return Err(ApiError::not_found(format!("object '{}' not found", id)));
    }
    let result = mutation::apply(
        &state,
        c::Action::ModifyObject,
        vec![mutation::op_modify_object(
            &id,
            req.name,
            req.description,
            req.ifc_class,
            req.tags,
            req.elevation,
            req.level_id,
            req.bottom_level_id,
            req.top_level_id,
        )],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

#[derive(Deserialize)]
struct UpdatePropertiesRequest {
    name: Option<String>,
    description: Option<String>,
    ifc_class: Option<String>,
    tags: Option<Vec<String>>,
    properties: Option<HashMap<String, String>>,
}

async fn update_properties(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePropertiesRequest>,
) -> Result<(), ApiError> {
    if !state.project.read().await.objects.contains(&id) {
        return Err(ApiError::not_found(format!("object '{}' not found", id)));
    }
    let mut ops = vec![mutation::op_modify_object(
        &id,
        req.name,
        req.description,
        req.ifc_class,
        req.tags,
        None,
        None,
        None,
        None,
    )];
    if let Some(properties) = req.properties {
        for (name, value) in properties {
            ops.push(mutation::op_set_property(&id, &name, &value));
        }
    }
    let result = mutation::apply(&state, c::Action::SetProperty, ops).await?;
    mutation::require_success(result)?;
    Ok(())
}

#[derive(Deserialize)]
struct DeleteQuery {
    /// Assembly containers: delete the whole subtree (UI sends true). Defaults
    /// to true for containers, false (promote children) otherwise.
    #[serde(default)]
    cascade_children: Option<bool>,
}

async fn delete_object(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<DeleteQuery>,
) -> Result<(), ApiError> {
    let mut p = state.project.write().await;
    if !p.objects.contains(&id) {
        return Err(ApiError::not_found(format!("object '{}' not found", id)));
    }
    let is_container = p
        .objects
        .get(&id)
        .map(|o| o.object_type == c::ObjectType::Assembly as i32)
        .unwrap_or(false);
    let cascade = query.cascade_children.unwrap_or(is_container);
    if !cascade {
        // P8-S2: deleting a storey that still anchors objects would leave
        // dangling datum references — reject and ask the caller to detach them.
        let referenced = p
            .objects
            .list()
            .iter()
            .filter(|o| {
                o.id != id
                    && (o.level_id.as_deref() == Some(id.as_str())
                        || o.bottom_level_id.as_deref() == Some(id.as_str())
                        || o.top_level_id.as_deref() == Some(id.as_str()))
            })
            .count();
        if referenced > 0 {
            return Err(ApiError::bad_request(format!(
                "object '{}' is a level referenced by {} object(s); detach them first",
                id, referenced
            )));
        }
    }
    let mut exe = state.executor.write().await;
    // Assembly containers cascade the whole subtree (ASSEMBLY contract §3);
    // everything else keeps the promote-children cascade.
    let _obj = if cascade {
        exe.record_delete_object_subtree(&mut p, &id)
    } else {
        exe.record_delete_object(&mut p, &id)
    }
    .map_err(ApiError::bad_request)?;
    let save_path = state.save_path.read().await.clone();
    mutation::persist(&save_path, &p);
    Ok(())
}

#[derive(Deserialize)]
struct SetPropertyRequest {
    name: String,
    value: String,
}

async fn set_property(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<SetPropertyRequest>,
) -> Result<(), ApiError> {
    if !state.project.read().await.objects.contains(&id) {
        return Err(ApiError::not_found(format!("object '{}' not found", id)));
    }
    let result = mutation::apply(
        &state,
        c::Action::SetProperty,
        vec![mutation::op_set_property(&id, &req.name, &req.value)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

fn type_name_to_object_type(name: &str) -> Option<i32> {
    use omnim_core::ObjectType::*;
    let t = match name.to_lowercase().as_str() {
        "wall" | "wallstandardcase" => Wall as i32,
        "slab" => Slab as i32,
        "roof" => Roof as i32,
        "floor" => Floor as i32,
        "beam" => Beam as i32,
        "column" => Column as i32,
        "door" => Door as i32,
        "window" => Window as i32,
        "road" => Road as i32,
        "pipe" | "pipeplant" | "pipe_civil" => PipePlant as i32,
        "duct" => Duct as i32,
        "cabletray" | "cable_tray" => CableTray as i32,
        "tank" => Tank as i32,
        "pump" => Pump as i32,
        "valve" => Valve as i32,
        "gear" => Gear as i32,
        "part" => Part as i32,
        "assembly" => Assembly as i32,
        "component" => Component as i32,
        _ => return None,
    };
    Some(t)
}

async fn get_object_type_properties(
    Path(type_name): Path<String>,
) -> Json<Vec<omnim_model::ObjectPropertyDef>> {
    let defs = match type_name_to_object_type(&type_name) {
        Some(ty) => omnim_model::property_defs_for_type(ty),
        None => Vec::new(),
    };
    Json(defs)
}

#[derive(Deserialize)]
struct TransformObjectRequest {
    origin: Option<omnim_core::Point3D>,
    translation: Option<omnim_core::Point3D>,
    rotation: Option<omnim_core::Rotation>,
    scale: Option<omnim_core::Vector3D>,
}

async fn transform_object(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<TransformObjectRequest>,
) -> Result<(), ApiError> {
    if !state.project.read().await.objects.contains(&id) {
        return Err(ApiError::not_found(format!("object '{}' not found", id)));
    }
    let op = c::Operation {
        op: Some(c::operation::Op::TransformGeometry(
            c::TransformGeometryOperation {
                object_id: id.clone(),
                translation: req.translation,
                rotation: req.rotation,
                scale: req.scale,
                pivot: req.origin,
            },
        )),
    };
    let result = mutation::apply(&state, c::Action::TransformGeometry, vec![op]).await?;
    mutation::require_success(result)?;
    Ok(())
}

#[derive(Deserialize)]
struct SetParentRequest {
    parent_id: String,
}

async fn set_parent(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<SetParentRequest>,
) -> Result<(), ApiError> {
    // Same semantics as Project::set_parent: reparent + spatial containment,
    // now as two undoable ops.
    if !state.project.read().await.objects.contains(&id) {
        return Err(ApiError::not_found(format!("object '{}' not found", id)));
    }
    let ops = vec![
        mutation::op_relationship(c::operation::Op::MoveObject(c::MoveObjectOperation {
            object_id: id.clone(),
            new_parent_id: req.parent_id.clone(),
        })),
        mutation::op_relationship(c::operation::Op::AddContainment(c::Containment {
            parent_id: req.parent_id,
            child_id: id,
            r#type: c::ContainmentType::Spatial as i32,
        })),
    ];
    let result = mutation::apply(&state, c::Action::MoveObject, ops).await?;
    mutation::require_success(result)?;
    Ok(())
}

#[derive(Deserialize)]
struct ConnectQuery {
    /// Connection type name (structural | mechanical | electrical | hydraulic |
    /// spatial_adjacent). Defaults to structural — the historical behavior.
    #[serde(default)]
    connection_type: Option<String>,
}

/// Connection-type codes advertised by an object's ComponentDef connectors
/// (empty when the object is not a catalog instance or has no typed
/// connectors). Used by the connector-compatibility check.
fn connector_type_codes(project: &Project, object_id: &str) -> Option<Vec<String>> {
    let obj = project.objects.get(object_id)?;
    let def_id = obj.catalog_ref.as_ref()?.component_def_id.clone();
    let library = LIBRARY.read().unwrap();
    let library = library.as_ref()?;
    let def = library
        .catalog
        .get(&def_id)
        .or_else(|| library.catalog.find_by_name(&def_id))?;
    let codes: Vec<String> = def
        .connectors
        .iter()
        .map(|c| c.connection_type_code.trim().to_lowercase())
        .filter(|c| !c.is_empty())
        .collect();
    if codes.is_empty() {
        None
    } else {
        Some(codes)
    }
}

fn parse_connection_type(name: &str) -> Result<omnim_core::ConnectionType, String> {
    match name.trim().to_lowercase().as_str() {
        "" | "structural" => Ok(omnim_core::ConnectionType::Structural),
        "mechanical" => Ok(omnim_core::ConnectionType::Mechanical),
        "electrical" => Ok(omnim_core::ConnectionType::Electrical),
        "hydraulic" => Ok(omnim_core::ConnectionType::Hydraulic),
        "spatial" | "spatial_adjacent" => Ok(omnim_core::ConnectionType::SpatialAdjacent),
        other => Err(format!(
            "unknown connection type '{}' (structural | mechanical | electrical | hydraulic | spatial_adjacent)",
            other
        )),
    }
}

async fn connect(
    State(state): State<SharedState>,
    Path((from, to)): Path<(String, String)>,
    Query(query): Query<ConnectQuery>,
) -> Result<(), ApiError> {
    // Enforcement added in Wave 4 (audit P0-5: "connect() validates nothing"):
    // no self-connection, no duplicate pair, known connection type, and
    // connector type-code compatibility for catalog instances.
    if from == to {
        return Err(ApiError::bad_request("cannot connect an object to itself"));
    }
    if !state.project.read().await.objects.contains(&from) {
        return Err(ApiError::not_found(format!("object '{}' not found", from)));
    }
    if !state.project.read().await.objects.contains(&to) {
        return Err(ApiError::not_found(format!("object '{}' not found", to)));
    }
    let conn_type = match &query.connection_type {
        Some(name) => parse_connection_type(name).map_err(ApiError::bad_request)?,
        None => omnim_core::ConnectionType::Structural,
    };
    // P8-S4: bind the nearest instance connectors (routed pipes and other
    // objects that carry physical attach points) and record the points.
    let mut from_point = None;
    let mut to_point = None;
    let mut connection_detail = String::new();
    {
        let p = state.project.read().await;
        let duplicate = p.relations.connections().iter().any(|c| {
            (c.from_object_id == from && c.to_object_id == to)
                || (c.from_object_id == to && c.to_object_id == from)
        });
        if duplicate {
            return Err(ApiError::bad_request(format!(
                "objects '{}' and '{}' are already connected",
                from, to
            )));
        }
        let codes_from = connector_type_codes(&p, &from);
        let codes_to = connector_type_codes(&p, &to);
        if let (Some(cf), Some(ct)) = (&codes_from, &codes_to) {
            if cf.iter().all(|c| !ct.contains(c)) {
                return Err(ApiError::bad_request(format!(
                    "connector type codes are incompatible: {} advertises {:?}, {} advertises {:?}",
                    from, cf, to, ct
                )));
            }
        }
        let connectors_from = p
            .objects
            .get(&from)
            .map(|o| o.instance_connectors.clone())
            .unwrap_or_default();
        let connectors_to = p
            .objects
            .get(&to)
            .map(|o| o.instance_connectors.clone())
            .unwrap_or_default();
        if !connectors_from.is_empty() && !connectors_to.is_empty() {
            // Nearest pair wins (distinct endpoints meet at the same point).
            let mut best: Option<(usize, usize, f64)> = None;
            for (ia, a) in connectors_from.iter().enumerate() {
                for (ib, b) in connectors_to.iter().enumerate() {
                    let d2: f64 = (0..3)
                        .map(|k| (a.position[k] - b.position[k]).powi(2))
                        .sum();
                    if best.is_none_or(|(_, _, bd)| d2 < bd) {
                        best = Some((ia, ib, d2));
                    }
                }
            }
            if let Some((ia, ib, _)) = best {
                let a = &connectors_from[ia];
                let b = &connectors_to[ib];
                // Bore compatibility (1.5 mm tolerance) — only when both known.
                if a.bore > 0.0 && b.bore > 0.0 && (a.bore - b.bore).abs() > 0.0015 {
                    return Err(ApiError::bad_request(format!(
                        "connector bore mismatch: '{}' {:.3} m vs '{}' {:.3} m",
                        from, a.bore, to, b.bore
                    )));
                }
                if !a.connection_type_code.is_empty()
                    && !b.connection_type_code.is_empty()
                    && a.connection_type_code != b.connection_type_code
                {
                    return Err(ApiError::bad_request(format!(
                        "connector type mismatch: '{}' vs '{}'",
                        a.connection_type_code, b.connection_type_code
                    )));
                }
                from_point = Some(omnim_core::Point3D {
                    x: a.position[0],
                    y: a.position[1],
                    z: a.position[2],
                });
                to_point = Some(omnim_core::Point3D {
                    x: b.position[0],
                    y: b.position[1],
                    z: b.position[2],
                });
                connection_detail = format!("from:{};to:{}", a.id, b.id);
            }
        }
    }
    let ops = vec![mutation::op_relationship(c::operation::Op::AddConnection(
        c::Connection {
            from_object_id: from.clone(),
            to_object_id: to.clone(),
            r#type: conn_type as i32,
            from_point,
            to_point,
            connection_detail,
        },
    ))];
    let result = mutation::apply(&state, c::Action::AddConnection, ops).await?;
    mutation::require_success(result)?;
    Ok(())
}

#[derive(Deserialize)]
struct CreateMaterialRequest {
    id: String,
    name: String,
    category: String,
    density: Option<f64>,
}

async fn list_materials(State(state): State<SharedState>) -> Json<Vec<omnim_core::Material>> {
    let p = state.project.read().await;
    Json(p.materials.list().into_iter().cloned().collect())
}

async fn create_material(
    State(state): State<SharedState>,
    Json(req): Json<CreateMaterialRequest>,
) -> Result<(), ApiError> {
    let material = omnim_core::Material {
        id: req.id.clone(),
        name: req.name,
        category: parse_category(&req.category) as i32,
        density: req.density.unwrap_or(0.0),
        ..Default::default()
    };
    let result = mutation::apply(
        &state,
        c::Action::CreateMaterial,
        vec![mutation::op_create_material(material)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

#[derive(Deserialize)]
struct AssignMaterialRequest {
    material_id: String,
}

async fn assign_material(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AssignMaterialRequest>,
) -> Result<(), ApiError> {
    if !state.project.read().await.objects.contains(&id) {
        return Err(ApiError::not_found(format!("object '{}' not found", id)));
    }
    let ops = vec![mutation::op_relationship(c::operation::Op::SetMaterial(
        c::SetMaterialOperation {
            object_id: id,
            material_id: req.material_id,
        },
    ))];
    let result = mutation::apply(&state, c::Action::SetMaterial, ops).await?;
    mutation::require_success(result)?;
    Ok(())
}

// ── Measurement endpoints ──

async fn list_measurements(
    State(state): State<SharedState>,
) -> Json<Vec<omnim_model::Measurement>> {
    let p = state.project.read().await;
    Json(p.measurements.all().to_vec())
}

#[derive(Deserialize)]
struct CreateMeasurementRequest {
    r#type: String,
    points: Vec<omnim_model::Point3D>,
    value: f64,
    label: Option<String>,
    color: Option<String>,
}

async fn create_measurement(
    State(state): State<SharedState>,
    Json(req): Json<CreateMeasurementRequest>,
) -> Result<Json<omnim_model::Measurement>, ApiError> {
    let op = c::operation::Op::CreateMeasurement(c::CreateMeasurementOperation {
        measurement_type: req.r#type,
        points: req
            .points
            .iter()
            .map(|p| c::Point3D {
                x: p.x,
                y: p.y,
                z: p.z,
            })
            .collect(),
        value: req.value,
        label: req.label,
        color: req.color,
    });
    let result =
        mutation::apply(&state, c::Action::CreateMeasurement, vec![mutation::op(op)]).await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("measurement creation returned no id"))?;
    let p = state.project.read().await;
    let measurement = p
        .measurements
        .all()
        .iter()
        .find(|m| m.id == id)
        .cloned()
        .ok_or_else(|| ApiError::internal("created measurement vanished"))?;
    Ok(Json(measurement))
}

async fn delete_measurement(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<(), ApiError> {
    if !state
        .project
        .read()
        .await
        .measurements
        .all()
        .iter()
        .any(|m| m.id == id)
    {
        return Err(ApiError::not_found(format!(
            "measurement '{}' not found",
            id
        )));
    }
    let op =
        c::operation::Op::DeleteMeasurement(c::DeleteMeasurementOperation { measurement_id: id });
    let result =
        mutation::apply(&state, c::Action::DeleteMeasurement, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(())
}

// ── Grid datum (P8-S1): grid lines are datum annotations, not objects ──────

fn parse_grid_axis(s: &str) -> Result<c::GridAxis, String> {
    match s.trim().to_lowercase().as_str() {
        "along_x" | "alongx" | "x" => Ok(c::GridAxis::AlongX),
        "along_y" | "alongy" | "y" => Ok(c::GridAxis::AlongY),
        other => Err(format!("unknown grid axis '{}' (along_x | along_y)", other)),
    }
}

#[derive(Deserialize)]
struct GridLineRequest {
    label: String,
    axis: String,
    coordinate: f64,
    #[serde(default)]
    extent_min: f64,
    #[serde(default)]
    extent_max: f64,
}

async fn list_grids(State(state): State<SharedState>) -> Json<Vec<omnim_model::grid::GridLine>> {
    let p = state.project.read().await;
    Json(p.grids.sorted().into_iter().cloned().collect())
}

async fn create_grid(
    State(state): State<SharedState>,
    Json(req): Json<GridLineRequest>,
) -> Result<impl axum::response::IntoResponse, ApiError> {
    let axis = parse_grid_axis(&req.axis).map_err(ApiError::bad_request)?;
    let op = c::operation::Op::CreateGridLine(c::CreateGridLineOperation {
        label: req.label,
        axis: axis as i32,
        coordinate: req.coordinate,
        extent_min: req.extent_min,
        extent_max: req.extent_max,
    });
    let result = mutation::apply(&state, c::Action::CreateGridLine, vec![mutation::op(op)]).await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("grid creation returned no id"))?;
    let p = state.project.read().await;
    let line = p
        .grids
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError::internal("created grid line vanished"))?;
    Ok((StatusCode::CREATED, Json(line)))
}

async fn update_grid(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<GridLineRequest>,
) -> Result<Json<omnim_model::grid::GridLine>, ApiError> {
    let axis = parse_grid_axis(&req.axis).map_err(ApiError::bad_request)?;
    if state.project.read().await.grids.get(&id).is_none() {
        return Err(ApiError::not_found(format!("grid line '{}' not found", id)));
    }
    let op = c::operation::Op::UpdateGridLine(c::UpdateGridLineOperation {
        grid_line_id: id.clone(),
        label: req.label,
        axis: axis as i32,
        coordinate: req.coordinate,
        extent_min: req.extent_min,
        extent_max: req.extent_max,
    });
    let result = mutation::apply(&state, c::Action::UpdateGridLine, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    let p = state.project.read().await;
    let line = p
        .grids
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError::internal("updated grid line vanished"))?;
    Ok(Json(line))
}

async fn delete_grid(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<(), ApiError> {
    if state.project.read().await.grids.get(&id).is_none() {
        return Err(ApiError::not_found(format!("grid line '{}' not found", id)));
    }
    let op = c::operation::Op::DeleteGridLine(c::DeleteGridLineOperation { grid_line_id: id });
    let result = mutation::apply(&state, c::Action::DeleteGridLine, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(())
}

// ── Motion joints (Phase 8-4, ASSEMBLY §9): mechanism constraints ──────────

fn parse_joint_kind(s: &str) -> Result<i32, String> {
    match s {
        "revolute" => Ok(c::JointKind::JointRevolute as i32),
        "prismatic" => Ok(c::JointKind::JointPrismatic as i32),
        "fixed" => Ok(c::JointKind::JointFixed as i32),
        "spherical" => Ok(c::JointKind::JointSpherical as i32),
        other => Err(format!(
            "unknown joint kind '{}' (revolute | prismatic | fixed | spherical)",
            other
        )),
    }
}

#[derive(Serialize)]
struct JointResponse {
    id: String,
    name: String,
    kind: String,
    from_object_id: String,
    to_object_id: String,
    origin: Option<c::Point3D>,
    axis: Option<c::Vector3D>,
    limit_min: Option<f64>,
    limit_max: Option<f64>,
}

fn joint_response(j: &omnim_model::joint::MotionJoint) -> JointResponse {
    use omnim_model::joint::JointKind::*;
    let kind = match j.kind {
        Revolute => "revolute",
        Prismatic => "prismatic",
        Fixed => "fixed",
        Spherical => "spherical",
    };
    JointResponse {
        id: j.id.clone(),
        name: j.name.clone(),
        kind: kind.to_string(),
        from_object_id: j.from_object_id.clone(),
        to_object_id: j.to_object_id.clone(),
        origin: Some(j.origin.clone()),
        axis: j.axis.clone(),
        limit_min: j.limit_min,
        limit_max: j.limit_max,
    }
}

#[derive(Deserialize)]
struct JointRequest {
    name: String,
    /// "revolute" | "prismatic" | "fixed" | "spherical" (ASSEMBLY §9).
    kind: String,
    from_object_id: String,
    to_object_id: String,
    /// Metres; rotation centre / slide datum.
    origin: Option<c::Point3D>,
    /// Unit-able axis of motion (required for revolute/prismatic).
    axis: Option<c::Vector3D>,
    /// Revolute: radians; prismatic: metres. Both or neither.
    has_limits: Option<bool>,
    limit_min: Option<f64>,
    limit_max: Option<f64>,
}

impl JointRequest {
    fn into_proto(&self, kind: i32, joint_id: Option<&str>) -> Result<c::operation::Op, String> {
        let has_limits = self.has_limits.unwrap_or(false);
        let limit_min = self.limit_min.unwrap_or(0.0);
        let limit_max = self.limit_max.unwrap_or(0.0);
        let base = c::CreateJointOperation {
            name: self.name.clone(),
            kind,
            from_object_id: self.from_object_id.clone(),
            to_object_id: self.to_object_id.clone(),
            origin: self.origin.clone(),
            axis: self.axis.clone(),
            has_limits,
            limit_min,
            limit_max,
        };
        match joint_id {
            None => Ok(c::operation::Op::CreateJoint(base)),
            Some(id) => Ok(c::operation::Op::UpdateJoint(c::UpdateJointOperation {
                joint_id: id.to_string(),
                name: base.name,
                kind: base.kind,
                from_object_id: base.from_object_id,
                to_object_id: base.to_object_id,
                origin: base.origin,
                axis: base.axis,
                has_limits: base.has_limits,
                limit_min: base.limit_min,
                limit_max: base.limit_max,
            })),
        }
    }
}

#[derive(Deserialize)]
struct JointFilter {
    object_id: Option<String>,
}

/// `GET /api/joints` — all motion joints, optionally those touching an object.
async fn list_joints(
    State(state): State<SharedState>,
    Query(filter): Query<JointFilter>,
) -> Json<Vec<JointResponse>> {
    let p = state.project.read().await;
    let joints: Vec<JointResponse> = if let Some(oid) = &filter.object_id {
        p.joints
            .by_object(oid)
            .into_iter()
            .map(|j| joint_response(j))
            .collect()
    } else {
        p.joints.list().iter().map(|j| joint_response(j)).collect()
    };
    Json(joints)
}

async fn create_joint(
    State(state): State<SharedState>,
    Json(req): Json<JointRequest>,
) -> Result<impl axum::response::IntoResponse, ApiError> {
    let kind = parse_joint_kind(&req.kind).map_err(ApiError::bad_request)?;
    let op = req.into_proto(kind, None).map_err(ApiError::bad_request)?;
    let result = mutation::apply(&state, c::Action::CreateJoint, vec![mutation::op(op)]).await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("joint creation returned no id"))?;
    let p = state.project.read().await;
    let joint = p
        .joints
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError::internal("created joint vanished"))?;
    Ok((StatusCode::CREATED, Json(joint_response(&joint))))
}

async fn update_joint(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<JointRequest>,
) -> Result<Json<JointResponse>, ApiError> {
    let kind = parse_joint_kind(&req.kind).map_err(ApiError::bad_request)?;
    if state.project.read().await.joints.get(&id).is_none() {
        return Err(ApiError::not_found(format!("joint '{}' not found", id)));
    }
    let op = req
        .into_proto(kind, Some(&id))
        .map_err(ApiError::bad_request)?;
    let result = mutation::apply(&state, c::Action::UpdateJoint, vec![mutation::op(op)]).await?;
    let _ = mutation::require_success(result)?;
    let p = state.project.read().await;
    let joint = p
        .joints
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError::internal("updated joint vanished"))?;
    Ok(Json(joint_response(&joint)))
}

async fn delete_joint(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    if state.project.read().await.joints.get(&id).is_none() {
        return Err(ApiError::not_found(format!("joint '{}' not found", id)));
    }
    let op = c::operation::Op::DeleteJoint(c::DeleteJointOperation { joint_id: id });
    let result = mutation::apply(&state, c::Action::DeleteJoint, vec![mutation::op(op)]).await?;
    let _ = mutation::require_success(result)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct CreateLifecycleRequest {
    phase: String,
    record_type: String,
    name: String,
    description: Option<String>,
}

async fn list_lifecycle(
    State(state): State<SharedState>,
) -> Json<Vec<omnim_core::ProjectLifecycleRecord>> {
    let p = state.project.read().await;
    Json(p.lifecycle.list().into_iter().cloned().collect())
}

async fn create_lifecycle(
    State(state): State<SharedState>,
    Json(req): Json<CreateLifecycleRequest>,
) -> Result<(), ApiError> {
    let op = c::operation::Op::CreateLifecycleRecord(c::CreateLifecycleRecordOperation {
        phase: parse_phase(&req.phase) as i32,
        name: req.name,
        description: req.description.unwrap_or_default(),
        record_type: req.record_type,
        related_object_ids: Vec::new(),
        properties: Vec::new(),
    });
    let result = mutation::apply(
        &state,
        c::Action::CreateLifecycleRecord,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

async fn link_record(
    State(state): State<SharedState>,
    Path((record_id, obj_id)): Path<(String, String)>,
) -> Result<(), ApiError> {
    if state
        .project
        .read()
        .await
        .lifecycle
        .get(&record_id)
        .is_none()
    {
        return Err(ApiError::bad_request(format!(
            "record '{}' not found",
            record_id
        )));
    }
    let op = c::operation::Op::LinkRecordToObject(c::LinkRecordToObjectOperation {
        record_id,
        object_id: obj_id,
        link_role: String::new(),
    });
    let result = mutation::apply(
        &state,
        c::Action::LinkRecordToObject,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

// ============================================================
// Administrative Division endpoints
// ============================================================

#[derive(Serialize)]
struct AdminDivResponse {
    id: String,
    level: String,
    name: String,
    native_name: String,
    code: String,
    parent_id: Option<String>,
}

fn admin_to_response(d: &omnim_model::AdministrativeDivision) -> AdminDivResponse {
    AdminDivResponse {
        id: d.id.clone(),
        level: d.level_name().to_string(),
        name: d.name.clone(),
        native_name: d.native_name.clone(),
        code: d.code.clone(),
        parent_id: d.parent_id.clone(),
    }
}

async fn list_administrative(State(state): State<SharedState>) -> Json<Vec<AdminDivResponse>> {
    let p = state.project.read().await;
    Json(
        p.administrative
            .list()
            .into_iter()
            .map(admin_to_response)
            .collect(),
    )
}

#[derive(Deserialize)]
struct CreateAdminRequest {
    level: String,
    name: String,
    code: String,
    native_name: Option<String>,
    parent_id: Option<String>,
}

async fn create_administrative(
    State(state): State<SharedState>,
    Json(req): Json<CreateAdminRequest>,
) -> Result<Json<AdminDivResponse>, ApiError> {
    let op =
        c::operation::Op::CreateAdministrativeDivision(c::CreateAdministrativeDivisionOperation {
            level: parse_admin_level(&req.level) as i32,
            name: req.name,
            code: req.code,
            native_name: req.native_name,
            parent_id: req.parent_id,
        });
    let result = mutation::apply(
        &state,
        c::Action::CreateAdministrativeDivision,
        vec![mutation::op(op)],
    )
    .await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("administrative division creation returned no id"))?;
    let p = state.project.read().await;
    let division = p
        .administrative
        .get(&id)
        .ok_or_else(|| ApiError::internal("created administrative division vanished"))?;
    Ok(Json(admin_to_response(division)))
}

async fn get_administrative(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<AdminDivResponse>, StatusCode> {
    let p = state.project.read().await;
    p.administrative
        .get(&id)
        .map(admin_to_response)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn delete_administrative(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<(), ApiError> {
    if state.project.read().await.administrative.get(&id).is_none() {
        return Err(ApiError::not_found(format!(
            "administrative division '{}' not found",
            id
        )));
    }
    let op =
        c::operation::Op::DeleteAdministrativeDivision(c::DeleteAdministrativeDivisionOperation {
            division_id: id,
        });
    let result = mutation::apply(
        &state,
        c::Action::DeleteAdministrativeDivision,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

async fn get_admin_children(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Json<Vec<AdminDivResponse>> {
    let p = state.project.read().await;
    Json(
        p.administrative
            .children_of(&id)
            .into_iter()
            .map(admin_to_response)
            .collect(),
    )
}

async fn get_admin_ancestors(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Json<Vec<AdminDivResponse>> {
    let p = state.project.read().await;
    Json(
        p.administrative
            .ancestors_of(&id)
            .into_iter()
            .map(admin_to_response)
            .collect(),
    )
}

async fn get_admin_by_code(
    State(state): State<SharedState>,
    Path(code): Path<String>,
) -> Result<Json<AdminDivResponse>, StatusCode> {
    let p = state.project.read().await;
    p.administrative
        .find_by_code(&code)
        .map(admin_to_response)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

// ============================================================
// Breakdown Structure endpoints
// ============================================================

#[derive(Serialize)]
struct BreakdownResponse {
    id: String,
    level: String,
    name: String,
    code: String,
    convention: String,
    parent_id: Option<String>,
    related_object_ids: Vec<String>,
    administrative_division_ids: Vec<String>,
}

fn breakdown_to_response(n: &omnim_model::BreakdownNode) -> BreakdownResponse {
    BreakdownResponse {
        id: n.id.clone(),
        level: n.level_name().to_string(),
        name: n.name.clone(),
        code: n.code.clone(),
        convention: n.convention_name().to_string(),
        parent_id: n.parent_id.clone(),
        related_object_ids: n.related_object_ids.clone(),
        administrative_division_ids: n.administrative_division_ids.clone(),
    }
}

async fn list_breakdown(State(state): State<SharedState>) -> Json<Vec<BreakdownResponse>> {
    let p = state.project.read().await;
    Json(
        p.breakdown
            .list()
            .into_iter()
            .map(breakdown_to_response)
            .collect(),
    )
}

#[derive(Deserialize)]
struct CreateBreakdownRequest {
    level: String,
    name: String,
    convention: String,
    code: Option<String>,
    parent_id: Option<String>,
}

async fn create_breakdown(
    State(state): State<SharedState>,
    Json(req): Json<CreateBreakdownRequest>,
) -> Result<Json<BreakdownResponse>, ApiError> {
    let op = c::operation::Op::CreateBreakdownNode(c::CreateBreakdownNodeOperation {
        level: parse_breakdown_level(&req.level) as i32,
        name: req.name,
        convention: parse_breakdown_convention(&req.convention) as i32,
        code: req.code,
        parent_id: req.parent_id,
    });
    let result = mutation::apply(
        &state,
        c::Action::CreateBreakdownNode,
        vec![mutation::op(op)],
    )
    .await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("breakdown node creation returned no id"))?;
    let p = state.project.read().await;
    let node = p
        .breakdown
        .get(&id)
        .ok_or_else(|| ApiError::internal("created breakdown node vanished"))?;
    Ok(Json(breakdown_to_response(node)))
}

async fn get_breakdown(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<BreakdownResponse>, StatusCode> {
    let p = state.project.read().await;
    p.breakdown
        .get(&id)
        .map(breakdown_to_response)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn delete_breakdown(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<(), ApiError> {
    if state.project.read().await.breakdown.get(&id).is_none() {
        return Err(ApiError::not_found(format!(
            "breakdown node '{}' not found",
            id
        )));
    }
    let op = c::operation::Op::DeleteBreakdownNode(c::DeleteBreakdownNodeOperation { node_id: id });
    let result = mutation::apply(
        &state,
        c::Action::DeleteBreakdownNode,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

async fn get_breakdown_children(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Json<Vec<BreakdownResponse>> {
    let p = state.project.read().await;
    Json(
        p.breakdown
            .children_of(&id)
            .into_iter()
            .map(breakdown_to_response)
            .collect(),
    )
}

async fn get_breakdown_descendants(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Json<Vec<BreakdownResponse>> {
    let p = state.project.read().await;
    Json(
        p.breakdown
            .descendants_of(&id)
            .into_iter()
            .map(breakdown_to_response)
            .collect(),
    )
}

async fn get_breakdown_ancestors(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Json<Vec<BreakdownResponse>> {
    let p = state.project.read().await;
    Json(
        p.breakdown
            .ancestors_of(&id)
            .into_iter()
            .map(breakdown_to_response)
            .collect(),
    )
}

#[derive(Deserialize)]
struct LinkObjectRequest {
    object_id: String,
}

async fn link_breakdown_object(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<LinkObjectRequest>,
) -> Result<(), ApiError> {
    if state.project.read().await.breakdown.get(&id).is_none() {
        return Err(ApiError::not_found(format!(
            "breakdown node '{}' not found",
            id
        )));
    }
    let op = c::operation::Op::LinkBreakdownObject(c::LinkBreakdownObjectOperation {
        node_id: id,
        object_id: req.object_id,
    });
    let result = mutation::apply(
        &state,
        c::Action::LinkBreakdownObject,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

#[derive(Deserialize)]
struct LinkAdminRequest {
    division_id: String,
}

async fn link_breakdown_admin(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<LinkAdminRequest>,
) -> Result<(), ApiError> {
    if state.project.read().await.breakdown.get(&id).is_none() {
        return Err(ApiError::not_found(format!(
            "breakdown node '{}' not found",
            id
        )));
    }
    let op =
        c::operation::Op::LinkBreakdownAdministrative(c::LinkBreakdownAdministrativeOperation {
            node_id: id,
            division_id: req.division_id,
        });
    let result = mutation::apply(
        &state,
        c::Action::LinkBreakdownAdministrative,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(())
}

async fn execute_omcom(
    State(state): State<SharedState>,
    Json(instr): Json<omnim_core::OmniCommand>,
) -> Result<Json<omnim_omcom::ExecutionResult>, StatusCode> {
    // AMIR undo/redo: the AI layer emits sentinel commands ("amir-undo" /
    // "amir-redo", Validate placeholder, no operations). They used to fall
    // through as no-ops that even cleared the redo stack (`fake-success`).
    // Route them to the executor's real undo/redo instead.
    if instr.id == "amir-undo" || instr.id == "amir-redo" {
        let mut p = state.project.write().await;
        let mut exe = state.executor.write().await;
        let outcome = if instr.id == "amir-undo" {
            exe.undo(&mut p)
        } else {
            exe.redo(&mut p)
        };
        let ok = outcome.is_ok();
        let mut outcome_message = outcome.unwrap_or_else(|e| e);
        let save_path = state.save_path.read().await.clone();
        if ok && !mutation::persist(&save_path, &p) {
            outcome_message.push_str(
                "; persist_failed: auto-save could not write the project file (see server log) ",
            );
        }
        return Ok(Json(omnim_omcom::ExecutionResult {
            success: ok,
            message: outcome_message,
            created_ids: Vec::new(),
            warnings: Vec::new(),
        }));
    }
    // File-reading operations must obey the import roots just like the
    // dedicated REST handlers, otherwise /api/omcom would remain the
    // arbitrary-read primitive the path-constrained handlers just lost.
    for op_op in instr.operations.iter().filter_map(|op| op.op.as_ref()) {
        if let c::operation::Op::LoadSeries(ls) = op_op {
            if let Err(e) = resolve_import_path(&state, &ls.path, ".omnimseries") {
                eprintln!("omcom load_series: {}", e);
                return Err(StatusCode::BAD_REQUEST);
            }
        }
    }
    let mut p = state.project.write().await;
    let mut exe = state.executor.write().await;
    let mut result = exe.execute(&instr, &mut p);
    let save_path = state.save_path.read().await.clone();
    if result.success && !mutation::persist(&save_path, &p) {
        result.message.push_str(
            "; persist_failed: auto-save could not write the project file (see server log) ",
        );
    }
    Ok(Json(result))
}

// ============================================================
// AMIR AI Translation endpoints
// ============================================================

/// Build a short project context string from the current project state
fn build_project_context(project: &omnim_model::Project) -> String {
    let obj_count = project.objects.len();
    let mat_count = project.materials.len();
    let lifecycle_count = project.lifecycle.len();
    let conn_count = project.relations.connections().len();
    let containment_count = project.relations.containments().len();

    format!(
        "Project '{}' has {} objects, {} materials, {} lifecycle records, {} connections, {} containments.",
        project.name, obj_count, mat_count, lifecycle_count, conn_count, containment_count,
    )
}

fn is_reference_key(key: &str) -> bool {
    matches!(
        key,
        "object_id"
            | "parent_id"
            | "source_object_id"
            | "new_parent_id"
            | "target_object_id"
            | "from_id"
            | "to_id"
            | "child_id"
    )
}

/// Resolve a simple object reference (AMIR_SPEC §3.5 P9-S5): a single
/// selection resolves `selected`; a unique case-insensitive name matches an
/// object ID. Existing IDs, empty values, ambiguous names and multi-selection
/// `selected` are left untouched.
fn resolve_object_reference(
    value: &str,
    project: &omnim_model::Project,
    selected_ids: &[String],
) -> Option<(String, &'static str)> {
    if value.is_empty() {
        return None;
    }
    if value == "selected" {
        return if selected_ids.len() == 1 {
            Some((selected_ids[0].clone(), "selected_ref"))
        } else {
            None
        };
    }
    if project.objects.get(value).is_some() {
        return None;
    }
    let matches: Vec<&omnim_model::OmniObject> = project
        .objects
        .list()
        .into_iter()
        .filter(|obj| obj.name.eq_ignore_ascii_case(value))
        .collect();
    if matches.len() == 1 {
        Some((matches[0].id.clone(), "name_match"))
    } else {
        None
    }
}

fn repair_command_references(
    value: &mut serde_json::Value,
    path: &str,
    step_index: usize,
    project: &omnim_model::Project,
    selected_ids: &[String],
    repairs: &mut Vec<omnim_amir::AmirRepair>,
) {
    match value {
        serde_json::Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            for key in keys {
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", path, key)
                };
                if is_reference_key(&key) {
                    let current = match map.get(&key) {
                        Some(serde_json::Value::String(s)) => Some(s.clone()),
                        _ => None,
                    };
                    if let Some(current) = current {
                        if let Some((resolved, reason)) =
                            resolve_object_reference(&current, project, selected_ids)
                        {
                            map.insert(key.clone(), serde_json::Value::String(resolved.clone()));
                            repairs.push(omnim_amir::AmirRepair {
                                step: step_index,
                                field: child_path.clone(),
                                from: current,
                                to: resolved,
                                reason: reason.to_string(),
                            });
                        }
                    }
                }
                if let Some(child) = map.get_mut(&key) {
                    repair_command_references(
                        child,
                        &child_path,
                        step_index,
                        project,
                        selected_ids,
                        repairs,
                    );
                }
            }
        }
        serde_json::Value::Array(items) => {
            for (i, item) in items.iter_mut().enumerate() {
                let item_path = format!("{}[{}]", path, i);
                repair_command_references(
                    item,
                    &item_path,
                    step_index,
                    project,
                    selected_ids,
                    repairs,
                );
            }
        }
        _ => {}
    }
}

/// Repair simple references, then validate every generated command in an AMIR
/// plan against the current project (AMIR_SPEC §3.5/§3.6). Preview never
/// mutates the model.
fn repair_and_validate_amir_plan(
    plan: &mut omnim_amir::AmirPlan,
    project: &omnim_model::Project,
    selected_ids: &[String],
) {
    let mut repairs = Vec::new();
    for step in &mut plan.steps {
        let mut issues = Vec::new();
        for (ci, command_json) in step.commands.iter_mut().enumerate() {
            let root = format!("commands[{}]", ci);
            repair_command_references(
                command_json,
                &root,
                step.index,
                project,
                selected_ids,
                &mut repairs,
            );
            match serde_json::from_value::<omnim_core::OmniCommand>(command_json.clone()) {
                Ok(command) => {
                    for error in omnim_omcom::Validator::validate(&command, project) {
                        issues.push(omnim_amir::AmirPlanIssue {
                            code: omnim_amir::feedback::classify_error(&error).to_string(),
                            message: error,
                        });
                    }
                }
                Err(e) => issues.push(omnim_amir::AmirPlanIssue {
                    code: "malformed_command".into(),
                    message: e.to_string(),
                }),
            }
        }
        step.issues.extend(issues);
    }
    plan.repairs = repairs;
    plan.can_apply = !plan.steps.is_empty()
        && plan
            .steps
            .iter()
            .all(|step| !step.commands.is_empty() && step.issues.is_empty());
    plan.requires_confirmation = !plan.steps.is_empty();
}

/// POST /api/amir/translate — natural language → Omcom commands
async fn amir_translate(
    State(state): State<SharedState>,
    Json(req): Json<omnim_amir::AmirTranslateRequest>,
) -> Result<Json<omnim_amir::AmirTranslateResponse>, (StatusCode, String)> {
    let engine = state.amir.as_ref().ok_or((
        StatusCode::NOT_IMPLEMENTED,
        "AMIR not configured. Set AMIR_PROVIDER and AMIR_API_KEY env vars.".into(),
    ))?;

    let context = {
        let p = state.project.read().await;
        build_project_context(&p)
    };

    let selected = req.selected_ids.as_deref().unwrap_or(&[]);
    let mut response = engine
        .translate_with_context(&req.text, selected, Some(&context))
        .await
        .map_err(|e| map_amir_error(e))?;
    {
        let p = state.project.read().await;
        repair_and_validate_amir_plan(&mut response.plan, &p, selected);
    }
    response.commands = response
        .plan
        .steps
        .iter()
        .flat_map(|step| step.commands.iter().cloned())
        .collect();
    response.errors = response.plan.warnings.clone();
    for step in &response.plan.steps {
        for issue in &step.issues {
            response.errors.push(issue.message.clone());
        }
    }
    response.success = response.plan.can_apply && response.errors.is_empty();
    Ok(Json(response))
}

/// POST /api/amir/chat — multi-turn conversation
async fn amir_chat(
    State(state): State<SharedState>,
    Json(req): Json<omnim_amir::AmirChatRequest>,
) -> Result<Json<omnim_amir::AmirChatResponse>, (StatusCode, String)> {
    let engine = state.amir.as_ref().ok_or((
        StatusCode::NOT_IMPLEMENTED,
        "AMIR not configured. Set AMIR_PROVIDER and AMIR_API_KEY env vars.".into(),
    ))?;

    let context = {
        let p = state.project.read().await;
        build_project_context(&p)
    };

    let selected = req.selected_ids.as_deref().unwrap_or(&[]);
    let mut response = engine
        .chat_with_context(req.session_id, &req.text, selected, Some(&context))
        .await
        .map_err(|e| map_amir_error(e))?;
    {
        let p = state.project.read().await;
        repair_and_validate_amir_plan(&mut response.plan, &p, selected);
    }
    response.commands = response
        .plan
        .steps
        .iter()
        .flat_map(|step| step.commands.iter().cloned())
        .collect();
    Ok(Json(response))
}

/// POST /api/amir/describe — model objects → natural language description
async fn amir_describe(
    State(state): State<SharedState>,
    Json(req): Json<omnim_amir::DescribeRequest>,
) -> Result<Json<omnim_amir::DescribeResponse>, (StatusCode, String)> {
    let engine = state.amir.as_ref().ok_or((
        StatusCode::NOT_IMPLEMENTED,
        "AMIR not configured. Set AMIR_PROVIDER and AMIR_API_KEY env vars.".into(),
    ))?;

    let ids = req.object_ids.as_deref();
    engine
        .describe(ids, &req.format.unwrap_or_else(|| "text".into()))
        .await
        .map(Json)
        .map_err(|e| map_amir_error(e))
}

/// POST /api/amir/explain — validation errors → natural language explanations
async fn amir_explain(
    State(state): State<SharedState>,
    Json(req): Json<omnim_amir::ExplainRequest>,
) -> Json<omnim_amir::ExplainResponse> {
    let engine = match state.amir.as_ref() {
        Some(e) => e,
        None => {
            return Json(omnim_amir::ExplainResponse {
                explanations: vec!["AMIR not configured".into()],
            })
        }
    };
    Json(engine.explain_errors(&req.errors, req.context.as_deref()))
}

fn map_amir_error(err: AmirError) -> (StatusCode, String) {
    let code = match &err {
        AmirError::LlmError(_) | AmirError::ProviderNotConfigured(_) => StatusCode::BAD_GATEWAY,
        AmirError::ParseError(_) => StatusCode::UNPROCESSABLE_ENTITY,
        AmirError::UnsupportedIntent(_) => StatusCode::BAD_REQUEST,
        AmirError::MissingParameter(_) => StatusCode::BAD_REQUEST,
        AmirError::ReferenceNotFound(_) => StatusCode::NOT_FOUND,
        AmirError::ConfigError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        AmirError::SerdeError(_) => StatusCode::UNPROCESSABLE_ENTITY,
        AmirError::PlanningError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        AmirError::ConflictError(_) => StatusCode::CONFLICT,
    };
    (code, err.to_string())
}

// ============================================================
// GenRule endpoint — smart object creation via GenRule engines
// ============================================================

#[derive(Deserialize)]
#[serde(tag = "genrule")]
enum GenRuleRequest {
    #[serde(rename = "wall")]
    Wall {
        name: String,
        length: f64,
        height: f64,
        core_thickness: f64,
        finish_thickness: f64,
        #[serde(default)]
        parent_id: Option<String>,
        #[serde(default)]
        series_id: Option<String>,
        #[serde(default)]
        start_x: f64,
        #[serde(default)]
        start_y: f64,
        #[serde(default)]
        start_z: f64,
        #[serde(default)]
        end_x: f64,
        #[serde(default)]
        end_y: f64,
        #[serde(default)]
        end_z: f64,
    },
    #[serde(rename = "slab")]
    Slab {
        name: String,
        length: f64,
        width: f64,
        structural_thickness: f64,
        finish_thickness: f64,
        #[serde(default)]
        parent_id: Option<String>,
        #[serde(default)]
        series_id: Option<String>,
    },
    #[serde(rename = "road")]
    /// Road (Road): when only `length` is given a straight road is generated;
    /// when the picked `alignment` ([x,y,z] N-point broken polyline, serde default empty,
    /// swept one by one per segment with length ≥ 2) is present, a segmented road mesh is generated along the broken
    /// polyline. The frontend convention: `path` is only used by the wall category (layered wall), the road uses `alignment`.
    Road {
        name: String,
        length: f64,
        width: f64,
        thickness: f64,
        /// Contract form `path { points, closed: false }` — the canonical alignment input.
        #[serde(default)]
        path: Option<PathInput>,
        /// Legacy alias for `path` (N-point broken polyline).
        #[serde(default)]
        alignment: Option<PathInput>,
        #[serde(default)]
        parent_id: Option<String>,
        #[serde(default)]
        series_id: Option<String>,
    },
    #[serde(rename = "bridge")]
    /// Bridge deck (Phase 8-2): with a picked alignment the deck follows the
    /// **full** polyline (previously bridges only used first → last); without
    /// one a straight deck strip is generated.
    Bridge {
        name: String,
        #[serde(default)]
        length: f64,
        #[serde(default)]
        width: f64,
        /// Deck thickness (metres).
        #[serde(default)]
        thickness: f64,
        #[serde(default)]
        path: Option<PathInput>,
        #[serde(default)]
        alignment: Option<PathInput>,
        #[serde(default)]
        parent_id: Option<String>,
    },
    #[serde(rename = "tunnel")]
    /// Tunnel lining tube (Phase 8-2): a circular section swept along the
    /// **full** picked alignment; without one a straight tube is generated.
    Tunnel {
        name: String,
        #[serde(default)]
        length: f64,
        #[serde(default)]
        radius: f64,
        #[serde(default)]
        path: Option<PathInput>,
        #[serde(default)]
        alignment: Option<PathInput>,
        #[serde(default)]
        parent_id: Option<String>,
    },
    #[serde(rename = "terrain")]
    Terrain {
        name: String,
        /// ≥ 3 survey points `[x, y, z]` (metres). Duplicate XY replays are
        /// dropped (first elevation wins); collinear surveys are rejected.
        points: Vec<[f64; 3]>,
        #[serde(default)]
        parent_id: Option<String>,
    },
    #[serde(rename = "pipe")]
    Pipe {
        name: String,
        /// Legacy straight-pipe length (metres) — required only when neither
        /// `path` nor `branch_of` is present.
        #[serde(default)]
        length: f64,
        #[serde(default)]
        radius: f64,
        /// P8 pipe routing: N-point route (contract `{ points, closed:false }`).
        /// When absent the legacy straight pipe (`length` + `radius`) is built.
        #[serde(default)]
        path: Option<PathInput>,
        #[serde(default)]
        parent_id: Option<String>,
        #[serde(default)]
        series_id: Option<String>,
        /// Phase 8-3: attach a branch to an existing routed pipe instead of
        /// creating a new one. `branch_of` is the host pipe id, `branch_point`
        /// snaps to the host route (tolerance 0.1 m), `target` is the branch
        /// far end, `branch_radius` defaults to the host radius.
        #[serde(default)]
        branch_of: Option<String>,
        #[serde(default)]
        branch_point: Option<[f64; 3]>,
        #[serde(default)]
        target: Option<[f64; 3]>,
        #[serde(default)]
        branch_radius: Option<f64>,
    },
    #[serde(rename = "door")]
    Door {
        name: String,
        wall_id: String,
        opening_width: f64,
        opening_height: f64,
        position_x: f64,
        position_z: f64,
        #[serde(default)]
        parent_id: Option<String>,
        /// Phase 8-1: 1 = single leaf, 2 = double leaf (clamped 1..=2).
        #[serde(default)]
        leaf_count: usize,
        /// Phase 8-1: lintel beam above the opening head.
        #[serde(default)]
        with_lintel: bool,
    },
    #[serde(rename = "window")]
    Window {
        name: String,
        wall_id: String,
        opening_width: f64,
        opening_height: f64,
        position_x: f64,
        position_z: f64,
        #[serde(default)]
        parent_id: Option<String>,
        /// Phase 8-1: casement count (clamped 1..=4; mullions between leaves).
        #[serde(default)]
        leaf_count: usize,
        /// Phase 8-1: outward sill slab at the opening base.
        #[serde(default)]
        with_sill: bool,
        #[serde(default)]
        with_lintel: bool,
    },
    /// Standalone opening volume (P8): a host-relative void box
    /// (IfcOpeningElement). The host wall is **not** re-cut — feature-tree
    /// geometry stays authoritative; doors/windows carry the cut patch.
    #[serde(rename = "opening")]
    Opening {
        name: String,
        wall_id: String,
        opening_width: f64,
        opening_height: f64,
        position_x: f64,
        position_z: f64,
        #[serde(default)]
        parent_id: Option<String>,
    },
    #[serde(rename = "assembly")]
    Assembly {
        name: String,
        components: Vec<AssemblyComponentDef>,
        #[serde(default)]
        parent_id: Option<String>,
    },
    /// Layered surface component (wall/slab/roof/floor) driven by an arbitrary
    /// layer stack, generated via the LayerExtrusion engine. This is the product
    /// path for the LayerEditor UI.
    #[serde(rename = "layered")]
    Layered {
        name: String,
        #[serde(default)]
        mode: String, // "wall" | "slab" | "roof" | "floor"
        #[serde(default)]
        length: f64,
        #[serde(default)]
        width: f64, // slab footprint width
        #[serde(default)]
        height: f64, // wall/roof height
        layers: Vec<LayerDefRequest>,
        /// Center-line path (wall / roof-profile): contract `{ points, closed }`
        /// or legacy bare array. Closed form for walls = region pieces.
        #[serde(default)]
        path: Option<PathInput>,
        /// Closed boundary footprint (slab/roof/floor): contract or legacy array.
        #[serde(default)]
        boundary: Option<PathInput>,
        #[serde(default)]
        parent_id: Option<String>,
        #[serde(default)]
        series_id: Option<String>,
        #[serde(default)]
        start_x: f64,
        #[serde(default)]
        start_y: f64,
        #[serde(default)]
        start_z: f64,
        #[serde(default)]
        end_x: f64,
        #[serde(default)]
        end_y: f64,
        #[serde(default)]
        end_z: f64,
        /// P8-S2: level-driven vertical extent (both-or-neither). The object's
        /// base resolves to the bottom storey, its sweep height to top − bottom.
        #[serde(default)]
        bottom_level_id: Option<String>,
        #[serde(default)]
        top_level_id: Option<String>,
    },
    /// Feature line (feature_line) / contour line (contour_line): a thin guide
    /// tube along an N-point alignment. Uses the LinearComponent engine.
    #[serde(rename = "line")]
    Line {
        name: String,
        /// Contract form `path { points, closed: false }`.
        #[serde(default)]
        path: Option<PathInput>,
        /// Legacy alias for `path`.
        #[serde(default)]
        alignment: Option<PathInput>,
        #[serde(default)]
        diameter: f64,
        #[serde(default)]
        parent_id: Option<String>,
    },
}

#[derive(Deserialize, Clone)]
struct LayerDefRequest {
    name: String,
    #[serde(default)]
    thickness: f64,
    #[serde(default)]
    material_id: Option<String>,
    #[serde(default)]
    function: String,
}

impl LayerDefRequest {
    fn to_layer_def(&self) -> omnim_model::gen_rule::layer_extrusion::LayerDef {
        omnim_model::gen_rule::layer_extrusion::LayerDef {
            name: self.name.clone(),
            thickness: self.thickness,
            material_id: self.material_id.clone(),
            function: self.function.clone(),
        }
    }
}

/// `path` accepts the contract form `{ "points": [[x,y,z]...], "closed": bool }`
/// or a legacy bare array (`path[]` / `boundary[]` / `alignment[]`).
/// Contract: DATA_MODEL §1 dual-axis model; both spellings normalize to `PathSpec`.
#[derive(Deserialize, Clone)]
#[serde(untagged)]
enum PathInput {
    Contract {
        points: Vec<[f64; 3]>,
        #[serde(default)]
        closed: bool,
    },
    Legacy(Vec<[f64; 3]>),
}

#[derive(Debug, Clone)]
struct PathSpec {
    points: Vec<[f64; 3]>,
    closed: bool,
}

impl PathInput {
    fn normalize(self, legacy_closed: bool) -> PathSpec {
        match self {
            PathInput::Contract { points, closed } => PathSpec { points, closed },
            PathInput::Legacy(points) => PathSpec {
                points,
                closed: legacy_closed,
            },
        }
    }
}

/// Validate a normalized spec through the shared pure-geometry layer
/// (`gen_rule::path_geom`): open ≥ min points / closed polygon checks.
fn validate_spec(spec: &PathSpec, min: usize) -> Result<(), String> {
    use omnim_model::gen_rule::path_geom;
    let pts: Vec<omnim_core::Point2D> = spec
        .points
        .iter()
        .map(|c| omnim_core::Point2D { x: c[0], y: c[1] })
        .collect();
    path_geom::validate_path(&pts, spec.closed, min)
}

/// String-typed property value for metadata properties (genesis recording).
fn str_prop(v: &str) -> c::PropertyValue {
    c::PropertyValue {
        value_type: Some(c::property_value::ValueType::StringValue(v.to_string())),
    }
}

fn prop_string(obj: &omnim_model::OmniObject, name: &str) -> Option<String> {
    match obj
        .get_property(name)?
        .value
        .as_ref()?
        .value_type
        .as_ref()?
    {
        c::property_value::ValueType::StringValue(value) => Some(value.clone()),
        _ => None,
    }
}

fn prop_f64(obj: &omnim_model::OmniObject, name: &str) -> Option<f64> {
    match obj
        .get_property(name)?
        .value
        .as_ref()?
        .value_type
        .as_ref()?
    {
        c::property_value::ValueType::DoubleValue(value) => Some(*value),
        c::property_value::ValueType::IntValue(value) => Some(*value as f64),
        c::property_value::ValueType::StringValue(value) => value.parse().ok(),
        _ => None,
    }
}

/// Build a hosted door/window leaf in the wall's own frame.
///
/// New walls record `path_points` (world metres) when they are created, so the
/// panel is placed at the exact distance along the wall and rotated with it.
/// Legacy walls created before that metadata existed fall back to their
/// bounding box: longest horizontal axis as the wall run, shortest as the
/// thickness. That fallback is approximate by construction.
fn build_hosted_fill(
    wall: &omnim_model::OmniObject,
    opening_width: f64,
    opening_height: f64,
    position_x: f64,
    position_z: f64,
    options: omnim_model::gen_rule::door::PanelOptions,
) -> c::MeshGeometry {
    use omnim_model::gen_rule::door;

    let path = prop_string(wall, "path_points")
        .and_then(|raw| serde_json::from_str::<Vec<[f64; 3]>>(&raw).ok());

    let bbox = wall.geometry.as_ref().and_then(|g| g.bbox.as_ref());
    let min = bbox.and_then(|b| b.min.as_ref()).map(|p| [p.x, p.y, p.z]);
    let max = bbox.and_then(|b| b.max.as_ref()).map(|p| [p.x, p.y, p.z]);

    let bbox_size = match (min, max) {
        (Some(a), Some(b)) => Some([
            (b[0] - a[0]).abs(),
            (b[1] - a[1]).abs(),
            (b[2] - a[2]).abs(),
        ]),
        _ => None,
    };

    let thickness = prop_f64(wall, "wall_thickness")
        .or_else(|| {
            prop_f64(wall, "core_thickness")
                .map(|core| core + 2.0 * prop_f64(wall, "finish_thickness").unwrap_or(0.0))
        })
        .or_else(|| bbox_size.map(|s| s[0].min(s[1])))
        .unwrap_or(0.2)
        .clamp(0.06, 0.6);

    let (base, direction) = path
        .as_deref()
        .and_then(|points| door::frame_at_path(points, position_x))
        .or_else(|| {
            // Legacy fallback: assume the wall runs along the longer horizontal
            // bbox axis and is centred on the shorter one.
            let (a, b) = (min?, max?);
            let size = bbox_size?;
            let along_x = size[0] >= size[1];
            let run = if along_x { size[0] } else { size[1] }.max(1e-6);
            let t = (position_x / run).clamp(0.0, 1.0);
            let point = if along_x {
                [a[0] + (b[0] - a[0]) * t, (a[1] + b[1]) / 2.0, a[2]]
            } else {
                [(a[0] + b[0]) / 2.0, a[1] + (b[1] - a[1]) * t, a[2]]
            };
            let direction = if along_x { [1.0, 0.0] } else { [0.0, 1.0] };
            Some((point, direction))
        })
        .unwrap_or(([0.0, 0.0, 0.0], [1.0, 0.0]));

    let panel = door::build_opening_panel(opening_width, opening_height, thickness, options);
    door::place_panel(&panel, [base[0], base[1], base[2] + position_z], direction)
}

#[derive(Deserialize)]
struct AssemblyComponentDef {
    name: String,
    shape: String,
    p1: f64,
    p2: f64,
    p3: f64,
    tx: f64,
    ty: f64,
    tz: f64,
}

async fn genrule_create(
    State(state): State<SharedState>,
    Json(req): Json<GenRuleRequest>,
) -> Result<Json<omnim_model::OmniObject>, (StatusCode, String)> {
    let mut p = state.project.write().await;
    let mut exe = state.executor.write().await;

    // Helper: extract parent_id from any variant
    let parent_id: Option<&str> = match &req {
        GenRuleRequest::Wall { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Slab { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Road { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Bridge { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Tunnel { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Terrain { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Pipe { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Door { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Window { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Opening { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Assembly { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Layered { parent_id, .. } => parent_id.as_deref(),
        GenRuleRequest::Line { parent_id, .. } => parent_id.as_deref(),
    };

    // Helper: extract series_id from any variant (wall/slab/road/pipe/layered only)
    let series_id: Option<&str> = match &req {
        GenRuleRequest::Wall { series_id, .. } => series_id.as_deref(),
        GenRuleRequest::Slab { series_id, .. } => series_id.as_deref(),
        GenRuleRequest::Road { series_id, .. } => series_id.as_deref(),
        GenRuleRequest::Pipe { series_id, .. } => series_id.as_deref(),
        GenRuleRequest::Layered { series_id, .. } => series_id.as_deref(),
        _ => None,
    };
    // If a series is explicitly selected, use the catalog/series path. The
    // layered family is excluded: it has no series-catalog route (it always
    // instantiates the path-driven feature-tree templates) and carries the
    // series id as metadata only.
    // The routed-pipe form is also excluded: the series-catalog path builds a
    // straight catalog component and would silently discard the route.
    let has_pipe_route = matches!(req, GenRuleRequest::Pipe { path: Some(_), .. });
    if !matches!(req, GenRuleRequest::Layered { .. }) && !has_pipe_route {
        if let Some(sid) = series_id {
            if !sid.is_empty() {
                let obj = genrule_create_catalog(&mut p, &req, sid, parent_id)?;
                exe.record_create(&obj);
                return Ok(Json(obj));
            }
        }
    }

    // No series selected: use the old mesh generation path (creates correct geometry)
    // Objects created alongside the main one (P8-S4: pipe elbow fittings) so
    // the whole user action is recorded as a single undo step.
    let mut extra_created: Vec<omnim_model::OmniObject> = Vec::new();

    let obj = match &req {
        GenRuleRequest::Wall {
            name,
            length,
            height,
            core_thickness,
            finish_thickness,
            start_x,
            start_y,
            start_z,
            end_x,
            end_y,
            end_z,
            ..
        } => {
            let miter_ext = 3.0 * (*core_thickness + 2.0 * *finish_thickness);
            let mut mesh = omnim_model::gen_rule::layer_extrusion::build_wall(
                *length + miter_ext,
                *height,
                *core_thickness,
                *finish_thickness,
            );
            // Transform wall to align with start->end direction
            if *end_x != *start_x || *end_y != *start_y || *end_z != *start_z {
                let dx = *end_x - *start_x;
                let dy = *end_y - *start_y;
                let angle = dy.atan2(dx);
                let (half_cos, half_sin) = ((angle * 0.5).cos(), (angle * 0.5).sin());
                let t = omnim_core::Transform {
                    matrix: Vec::new(),
                    translation: Some(omnim_core::Point3D {
                        x: (*start_x + *end_x) / 2.0,
                        y: (*start_y + *end_y) / 2.0,
                        z: (*start_z + *end_z) / 2.0,
                    }),
                    rotation: Some(omnim_core::Rotation {
                        x: 0.0,
                        y: 0.0,
                        z: half_sin,
                        w: half_cos,
                    }),
                    scale: None,
                };
                mesh = omnim_model::geometry::transform_mesh(&mesh, &t);
            }
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Wall, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
        GenRuleRequest::Slab {
            name,
            length,
            width,
            structural_thickness,
            finish_thickness,
            ..
        } => {
            let mesh = omnim_model::gen_rule::layer_extrusion::build_slab(
                *length,
                *width,
                *structural_thickness,
                *finish_thickness,
            );
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Slab, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
        GenRuleRequest::Road {
            name,
            length,
            width,
            thickness,
            path,
            alignment,
            ..
        } => {
            // 路径契约：path { points, closed:false } 为规范输入，alignment[] 为遗留别名；
            // 两者同时出现视为歧义。授权矩阵：road × linear。
            let road_spec: Option<PathSpec> = match (path, alignment) {
                (Some(_), Some(_)) => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "provide either `path` or legacy `alignment`, not both".into(),
                    ));
                }
                (Some(p), None) => Some(p.clone().normalize(false)),
                (None, Some(a)) => Some(a.clone().normalize(false)),
                (None, None) => None,
            };
            if let Some(ref spec) = road_spec {
                if spec.closed {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "road path must be open (a road is a linear component, not a region)"
                            .into(),
                    ));
                }
                omnim_model::gen_rule::matrix::authorize("road", "linear")
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                validate_spec(spec, 2).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            }
            // B3：拾取折线（≥ 2 点）→ 逐段道路网格（绕段角旋转、平移到段起点）；
            // 否则退化为旧的单段直路
            let mesh = match &road_spec {
                Some(spec) if spec.points.len() >= 2 => {
                    omnim_model::gen_rule::linear_component::build_road_alignment(
                        &spec.points,
                        *width,
                        *thickness,
                        30,
                    )
                }
                _ => omnim_model::gen_rule::linear_component::build_road(
                    *length,
                    *width,
                    *thickness * 0.7,
                    *thickness * 0.3,
                    30,
                ),
            };
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Road, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            if road_spec.is_some() {
                obj.set_property("genesis_class", str_prop("Linear"));
                obj.set_property("genesis_form", str_prop("linear"));
            }
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
        GenRuleRequest::Bridge {
            name,
            length,
            width,
            thickness,
            path,
            alignment,
            ..
        } => {
            // Same alignment contract as the road: path wins, alignment is the
            // legacy alias, both at once is ambiguous (DATA_MODEL §1).
            let deck_spec: Option<PathSpec> = match (path, alignment) {
                (Some(_), Some(_)) => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "provide either `path` or legacy `alignment`, not both".into(),
                    ));
                }
                (Some(p), None) => Some(p.clone().normalize(false)),
                (None, Some(a)) => Some(a.clone().normalize(false)),
                (None, None) => None,
            };
            if deck_spec.is_some() {
                omnim_model::gen_rule::matrix::authorize("bridge", "linear")
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            }
            if let Some(ref spec) = deck_spec {
                if spec.closed {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "bridge alignment must be open".into(),
                    ));
                }
                validate_spec(spec, 2).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            }
            // Phase 8-2: the deck follows the full polyline; the legacy form
            // keeps the layered straight strip.
            let mesh = match &deck_spec {
                Some(spec) => omnim_model::gen_rule::linear_component::build_road_alignment(
                    &spec.points,
                    width.max(0.5),
                    thickness.max(0.1),
                    30,
                ),
                None => omnim_model::gen_rule::linear_component::build_road(
                    length.max(1.0),
                    width.max(0.5),
                    thickness.max(0.1) * 0.7,
                    thickness.max(0.1) * 0.3,
                    30,
                ),
            };
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Bridge, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            if let Some(spec) = deck_spec {
                obj.set_property(
                    "route_points",
                    str_prop(&serde_json::to_string(&spec.points).unwrap_or_default()),
                );
                obj.set_property("deck_width", str_prop(&format!("{}", width)));
            }
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
        GenRuleRequest::Tunnel {
            name,
            length,
            radius,
            path,
            alignment,
            ..
        } => {
            let tube_spec: Option<PathSpec> = match (path, alignment) {
                (Some(_), Some(_)) => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "provide either `path` or legacy `alignment`, not both".into(),
                    ));
                }
                (Some(p), None) => Some(p.clone().normalize(false)),
                (None, Some(a)) => Some(a.clone().normalize(false)),
                (None, None) => None,
            };
            if !(*radius > 0.0) {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "tunnel radius must be positive".into(),
                ));
            }
            if let Some(ref spec) = tube_spec {
                omnim_model::gen_rule::matrix::authorize("tunnel", "linear")
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                if spec.closed {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "tunnel alignment must be open".into(),
                    ));
                }
                validate_spec(spec, 2).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            }
            // Phase 8-2: the lining tube is swept along the full polyline
            // (same LinearComponent kernel as routed pipes).
            let mesh = match &tube_spec {
                Some(spec) => {
                    omnim_model::gen_rule::pipe_route::build_pipe_route(&spec.points, *radius, 16)
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?
                }
                None => omnim_model::gen_rule::linear_component::build_pipe(*length, *radius, 20),
            };
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Tunnel, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            if let Some(spec) = tube_spec {
                obj.set_property(
                    "route_points",
                    str_prop(&serde_json::to_string(&spec.points).unwrap_or_default()),
                );
                obj.set_property("lining_radius", str_prop(&format!("{}", radius)));
            }
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
        GenRuleRequest::Terrain { name, points, .. } => {
            // Phase 8-2: terrain TIN fitting (Bowyer–Watson) in the same
            // sanctioned genrule write path; errors map to 400.
            let tin = omnim_model::civil::TinModel::from_survey_points(points)
                .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            let stats = tin.stats();
            let geom = omnim_model::geometry::mesh_to_geometry(&tin.to_mesh());
            let id = p
                .create_object(omnim_core::ObjectType::TerrainModel, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            obj.set_property(
                "survey_points",
                str_prop(&serde_json::to_string(&tin.points).unwrap_or_default()),
            );
            obj.set_property("vertex_count", str_prop(&format!("{}", stats.vertex_count)));
            obj.set_property(
                "triangle_count",
                str_prop(&format!("{}", stats.triangle_count)),
            );
            obj.set_property("extent", str_prop(&format!("{:?}", [stats.min, stats.max])));
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
        GenRuleRequest::Pipe {
            name,
            length,
            radius,
            path,
            branch_of,
            branch_point,
            target,
            branch_radius,
            ..
        } => {
            if branch_of.is_none() && !(*radius > 0.0) {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "pipe radius must be positive".into(),
                ));
            }

            // Phase 8-3: branch on an existing routed pipe — a tee fitting at
            // the junction plus a second routed pipe. Recorded with the tail
            // undo step (single `record_create_batch`).
            if let Some(host_id) = branch_of.as_deref() {
                let bp = branch_point.ok_or_else(|| {
                    (
                        StatusCode::BAD_REQUEST,
                        "branch_point is required with branch_of".to_string(),
                    )
                })?;
                let tg = target.ok_or_else(|| {
                    (
                        StatusCode::BAD_REQUEST,
                        "target is required with branch_of".to_string(),
                    )
                })?;
                let br = branch_radius.or(Some(*radius));
                let branch = genrule_pipe_branch(
                    &mut p,
                    &mut exe,
                    host_id,
                    bp,
                    tg,
                    br,
                    name,
                    series_id,
                    &mut extra_created,
                )?;
                return Ok(Json(branch));
            }
            // P8-S4: routed pipes now go through the formal feature-tree path
            // (`Pipe-Path` template → PathSweep with a circular section), while
            // the straight form keeps the legacy mesh builder.
            match path.as_ref().map(|p| p.clone().normalize(false)) {
                Some(spec) => {
                    if spec.closed {
                        return Err((
                            StatusCode::BAD_REQUEST,
                            "pipe path must be open (a pipe is a linear component)".into(),
                        ));
                    }
                    validate_spec(&spec, 2).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                    let route_len = omnim_model::gen_rule::pipe_route::route_length(&spec.points);
                    let params: std::collections::HashMap<String, f64> = [
                        ("length".to_string(), route_len * 1000.0),
                        ("radius".to_string(), *radius * 1000.0),
                    ]
                    .into_iter()
                    .collect();
                    let component_id = p
                        .instantiate_domain_object(
                            omnim_core::ObjectType::PipePlant,
                            "Pipe-Path",
                            name,
                            &params,
                            spec.points.clone(),
                            false,
                            Vec::new(),
                            0.0,
                            series_id,
                        )
                        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
                    let pipe_obj = {
                        let obj = p
                            .objects
                            .get_mut(&component_id)
                            .expect("pipe object was just created");
                        obj.set_property(
                            "route_points",
                            str_prop(&serde_json::to_string(&spec.points).unwrap_or_default()),
                        );
                        obj.set_property("pipe_radius", str_prop(&format!("{}", radius)));
                        obj.set_property("route_length", str_prop(&format!("{}", route_len)));
                        if let Some(pid) = parent_id {
                            if !pid.is_empty() {
                                obj.parent_id = Some(pid.to_string());
                            }
                        }
                        // P8-S4: instance connectors at the two ends. The
                        // direction points **away** from the pipe so that two
                        // joined ends face each other.
                        let unit = |a: &[f64; 3], b: &[f64; 3]| -> [f64; 3] {
                            let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
                            let len = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-12);
                            [dx / len, dy / len, dz / len]
                        };
                        let first = spec.points[0];
                        let last = *spec.points.last().expect("validated >= 2 points");
                        let second = spec.points[1];
                        let prev = spec.points[spec.points.len() - 2];
                        obj.instance_connectors = vec![
                            omnim_model::InstanceConnector {
                                id: "start".into(),
                                name: "Start".into(),
                                position: first,
                                direction: unit(&second, &first),
                                bore: radius * 2.0,
                                connection_type_code: "pipe".into(),
                            },
                            omnim_model::InstanceConnector {
                                id: "end".into(),
                                name: "End".into(),
                                position: last,
                                direction: unit(&prev, &last),
                                bore: radius * 2.0,
                                connection_type_code: "pipe".into(),
                            },
                        ];
                        obj.clone()
                    };

                    // Elbow fitting placeholders at every internal bend.
                    for (i, point) in spec
                        .points
                        .iter()
                        .enumerate()
                        .take(spec.points.len() - 1)
                        .skip(1)
                    {
                        let fid = p
                            .create_object(
                                omnim_core::ObjectType::Fitting,
                                &format!("{}-elbow-{}", name, i),
                            )
                            .id
                            .clone();
                        let fitting = p
                            .objects
                            .get_mut(&fid)
                            .expect("fitting object was just created");
                        fitting.geometry = Some(omnim_model::geometry::mesh_to_geometry(
                            &omnim_model::gen_rule::fitting::build_elbow_fitting(
                                *point,
                                radius * 1.15,
                            ),
                        ));
                        fitting.parent_id = Some(component_id.clone());
                        fitting.set_property("host_pipe_id", str_prop(&component_id));
                        fitting.set_property("fitting_type", str_prop("elbow"));
                        fitting.set_property("bore", str_prop(&format!("{}", radius * 2.0)));
                        extra_created.push(fitting.clone());
                    }
                    pipe_obj
                }
                None => {
                    let mesh =
                        omnim_model::gen_rule::linear_component::build_pipe(*length, *radius, 20);
                    let id = p
                        .create_object(omnim_core::ObjectType::PipePlant, name)
                        .id
                        .clone();
                    let obj = p
                        .objects
                        .get_mut(&id)
                        .expect("genrule object was just created");
                    obj.geometry = Some(omnim_model::geometry::mesh_to_geometry(&mesh));
                    if let Some(pid) = parent_id {
                        if !pid.is_empty() {
                            obj.parent_id = Some(pid.to_string());
                        }
                    }
                    obj.clone()
                }
            }
        }
        GenRuleRequest::Door {
            name,
            wall_id,
            opening_width,
            opening_height,
            position_x,
            position_z,
            leaf_count,
            with_lintel,
            ..
        } => {
            let wall = p
                .objects
                .get(wall_id)
                .ok_or((StatusCode::NOT_FOUND, format!("Wall {} not found", wall_id)))?;
            let options = omnim_model::gen_rule::door::PanelOptions {
                leaf_count: (*leaf_count).clamp(1, 2),
                with_sill: false,
                with_lintel: *with_lintel,
            };
            let mesh = build_hosted_fill(
                wall,
                *opening_width,
                *opening_height,
                *position_x,
                *position_z,
                options,
            );
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Door, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            obj.parent_id = Some(wall_id.clone());
            obj.set_property("host_wall_id", str_prop(wall_id));
            obj.set_property("opening_width", str_prop(&format!("{}", opening_width)));
            obj.set_property("opening_height", str_prop(&format!("{}", opening_height)));
            obj.set_property("position_x", str_prop(&format!("{}", position_x)));
            obj.set_property("position_z", str_prop(&format!("{}", position_z)));
            obj.set_property("leaf_count", str_prop(&format!("{}", options.leaf_count)));
            obj.set_property("with_lintel", str_prop(&format!("{}", options.with_lintel)));
            obj.set_property("frame_type", str_prop("panel_with_frame"));
            obj.clone()
        }
        GenRuleRequest::Window {
            name,
            wall_id,
            opening_width,
            opening_height,
            position_x,
            position_z,
            leaf_count,
            with_sill,
            with_lintel,
            ..
        } => {
            let wall = p
                .objects
                .get(wall_id)
                .ok_or((StatusCode::NOT_FOUND, format!("Wall {} not found", wall_id)))?;
            let options = omnim_model::gen_rule::door::PanelOptions {
                leaf_count: (*leaf_count).clamp(1, 4),
                with_sill: *with_sill,
                with_lintel: *with_lintel,
            };
            let mesh = build_hosted_fill(
                wall,
                *opening_width,
                *opening_height,
                *position_x,
                *position_z,
                options,
            );
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Window, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            obj.parent_id = Some(wall_id.clone());
            obj.set_property("host_wall_id", str_prop(wall_id));
            obj.set_property("opening_width", str_prop(&format!("{}", opening_width)));
            obj.set_property("opening_height", str_prop(&format!("{}", opening_height)));
            obj.set_property("position_x", str_prop(&format!("{}", position_x)));
            obj.set_property("position_z", str_prop(&format!("{}", position_z)));
            obj.set_property("leaf_count", str_prop(&format!("{}", options.leaf_count)));
            obj.set_property("with_sill", str_prop(&format!("{}", options.with_sill)));
            obj.set_property("with_lintel", str_prop(&format!("{}", options.with_lintel)));
            obj.set_property("frame_type", str_prop("panel_with_frame"));
            obj.clone()
        }
        GenRuleRequest::Opening {
            name,
            wall_id,
            opening_width,
            opening_height,
            position_x,
            position_z,
            ..
        } => {
            let wall = p
                .objects
                .get(wall_id)
                .ok_or((StatusCode::NOT_FOUND, format!("Wall {} not found", wall_id)))?;
            if wall.object_type != omnim_core::ObjectType::Wall as i32 {
                return Err((
                    StatusCode::BAD_REQUEST,
                    format!(
                        "opening host '{}' is not a Wall (type {})",
                        wall_id, wall.object_type
                    ),
                ));
            }
            let bb = wall
                .geometry
                .as_ref()
                .and_then(|g| g.bbox.as_ref())
                .map(|b| {
                    let mn = b.min.as_ref().expect("bbox min must exist");
                    let mx = b.max.as_ref().expect("bbox max must exist");
                    (mx.x - mn.x, mx.z - mn.z, (mx.y - mn.y).abs())
                })
                .unwrap_or((5.0, 3.0, 0.3));
            let _ = wall;

            let mesh = omnim_model::gen_rule::opening::build_opening_volume(
                bb.0,
                bb.1,
                bb.2,
                *opening_width,
                *opening_height,
                *position_x,
                *position_z,
            );
            let id = p
                .create_object(omnim_core::ObjectType::Opening, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(omnim_model::geometry::mesh_to_geometry(&mesh));
            obj.parent_id = Some(wall_id.clone());
            obj.set_property(
                "host_wall_id",
                omnim_core::PropertyValue {
                    value_type: Some(omnim_core::property_value::ValueType::StringValue(
                        wall_id.clone(),
                    )),
                },
            );
            obj.clone()
        }
        GenRuleRequest::Layered {
            name,
            mode,
            length,
            width,
            height,
            layers,
            path,
            boundary,
            start_x,
            start_y,
            start_z,
            end_x,
            end_y,
            end_z,
            bottom_level_id,
            top_level_id,
            ..
        } => {
            use omnim_model::gen_rule::layer_extrusion::{
                build_layered_roof_profile, build_layered_slab, build_layered_wall,
                LayerDef as MLayerDef,
            };
            if layers.is_empty() {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "layered genrule requires at least one layer".into(),
                ));
            }
            let layer_defs: Vec<MLayerDef> = layers.iter().map(|l| l.to_layer_def()).collect();
            let object_type = match mode.as_str() {
                "slab" => omnim_core::ObjectType::Slab,
                "roof" => omnim_core::ObjectType::Roof,
                "floor" => omnim_core::ObjectType::Floor,
                _ => omnim_core::ObjectType::Wall,
            };
            let kind = match mode.as_str() {
                "slab" => "slab",
                "roof" => "roof",
                "floor" => "floor",
                _ => "wall",
            };

            // ── Path contract + (objectType, form) authorization (DATA_MODEL §1) ──
            let open = path.clone().map(|p| p.normalize(false));
            let closed = boundary.clone().map(|b| b.normalize(true));
            if open.is_some() && closed.is_some() {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "provide either `path` or `boundary`, not both".into(),
                ));
            }
            let is_roof_profile = open.as_ref().is_some_and(|spec| {
                spec.points.len() == 2
                    && (spec.points[0][0], spec.points[0][1])
                        != (spec.points[1][0], spec.points[1][1])
            });
            let form: Option<&'static str> = if open.is_some() {
                if kind == "roof" {
                    if !is_roof_profile {
                        return Err((StatusCode::BAD_REQUEST,
                            "roof 'panel' form requires exactly 2 distinct points; use `boundary` for a footprint roof".into()));
                    }
                    Some("panel")
                } else {
                    Some("panel")
                }
            } else if closed.is_some() {
                Some("region")
            } else {
                None // parameter quick-form (rect), no path input — outside the matrix
            };
            if let Some(f) = form {
                omnim_model::gen_rule::matrix::authorize(kind, f)
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            }

            // ── Wave 3 geometry convergence ──
            // Path-driven layered objects instantiate through the catalog
            // feature tree (`PathSweep` step → gen_rule::path_sweep kernel),
            // producing the **domain object type** (Wall/Slab/Roof/Floor) with
            // `catalog_ref`/`param_values` — the same object a catalog
            // placement produces, so all three entry points converge.
            let def_id = match kind {
                "wall" => "Wall-Path",
                "slab" => "Slab-Path",
                "floor" => "Floor-Path",
                _ => "Roof-Path",
            };
            // Rect parameter quick-forms (no picked path) keep the legacy
            // in-handler builders — documented transitional (CODE_DEVIATIONS §6.3).
            let has_path_input = open.is_some() || closed.is_some();
            if !has_path_input {
                let mut mesh = if kind == "wall" {
                    build_layered_wall(*length, *height, &layer_defs)
                } else {
                    build_layered_slab(*length, *width, &layer_defs)
                };
                if *end_x != *start_x || *end_y != *start_y || *end_z != *start_z {
                    let dx = *end_x - *start_x;
                    let dy = *end_y - *start_y;
                    let angle = dy.atan2(dx);
                    let (half_cos, half_sin) = ((angle * 0.5).cos(), (angle * 0.5).sin());
                    let t = omnim_core::Transform {
                        matrix: Vec::new(),
                        translation: Some(omnim_core::Point3D {
                            x: (*start_x + *end_x) / 2.0,
                            y: (*start_y + *end_y) / 2.0,
                            z: (*start_z + *end_z) / 2.0,
                        }),
                        rotation: Some(omnim_core::Rotation {
                            x: 0.0,
                            y: 0.0,
                            z: half_sin,
                            w: half_cos,
                        }),
                        scale: None,
                    };
                    mesh = omnim_model::geometry::transform_mesh(&mesh, &t);
                }
                let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
                let id = p.create_object(object_type, name).id.clone();
                let obj = p
                    .objects
                    .get_mut(&id)
                    .expect("genrule object was just created");
                obj.geometry = Some(geom);
                if let Some(pid) = parent_id {
                    if !pid.is_empty() {
                        obj.parent_id = Some(pid.to_string());
                    }
                }
                return Ok(Json(obj.clone()));
            }

            // Roof profile (2-point) has no PathSweep template yet — keep the
            // legacy profile builder (transitional, CODE_DEVIATIONS §6.3).
            if kind == "roof" && is_roof_profile {
                let spec = open.as_ref().expect("roof profile implies open path");
                let w = if *width <= 0.0 { 1.0 } else { *width };
                let mesh = build_layered_roof_profile(
                    [spec.points[0][0], spec.points[0][1]],
                    [spec.points[1][0], spec.points[1][1]],
                    w,
                    &layer_defs,
                    spec.points[0][2],
                );
                let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
                let id = p.create_object(object_type, name).id.clone();
                let obj = p
                    .objects
                    .get_mut(&id)
                    .expect("genrule object was just created");
                obj.geometry = Some(geom);
                if let Some(f) = form {
                    let cf = omnim_model::gen_rule::matrix::authorize(kind, f)
                        .expect("authorized above");
                    obj.set_property("genesis_class", str_prop(cf.class.as_str()));
                    obj.set_property("genesis_form", str_prop(cf.form));
                }
                if let Some(pid) = parent_id {
                    if !pid.is_empty() {
                        obj.parent_id = Some(pid.to_string());
                    }
                }
                return Ok(Json(obj.clone()));
            }

            // P8-S2: validate the extent pair *before* instantiating so a bad
            // reference cannot leave an orphan object behind.
            p.validate_level_extent_refs(bottom_level_id.as_deref(), top_level_id.as_deref())
                .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

            // Path points (world metres, z preserved — B1 convention).
            let spec = open
                .clone()
                .or_else(|| closed.clone())
                .expect("has_path_input guarantees one of path/boundary");
            let param_values: std::collections::HashMap<String, f64> = [
                ("length".to_string(), *length * 1000.0),
                ("width".to_string(), *width * 1000.0),
                ("height".to_string(), *height * 1000.0),
            ]
            .into_iter()
            .filter(|(_, v)| *v > 0.0)
            .collect();
            let height_m = if kind == "wall" { *height } else { 0.0 };
            let component_id = p
                .instantiate_domain_object(
                    object_type,
                    def_id,
                    name,
                    &param_values,
                    spec.points.clone(),
                    spec.closed,
                    layer_defs.clone(),
                    height_m,
                    series_id,
                )
                .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            {
                let obj = p
                    .objects
                    .get_mut(&component_id)
                    .expect("domain object was just created");
                if let Some(f) = form {
                    let cf = omnim_model::gen_rule::matrix::authorize(kind, f)
                        .expect("authorized above");
                    obj.set_property("genesis_class", str_prop(cf.class.as_str()));
                    obj.set_property("genesis_form", str_prop(cf.form));
                }
                // Hosted fills (door/window) need the wall's real centreline and
                // thickness; a world AABB is not a wall frame. Record both so
                // doors can be placed along the path instead of by bbox.
                let total_thickness: f64 = layer_defs.iter().map(|l| l.thickness).sum();
                obj.set_property(
                    "path_points",
                    str_prop(&serde_json::to_string(&spec.points).unwrap_or_default()),
                );
                obj.set_property(
                    "path_closed",
                    str_prop(if spec.closed { "true" } else { "false" }),
                );
                obj.set_property("wall_thickness", str_prop(&format!("{}", total_thickness)));
                if let Some(pid) = parent_id {
                    if !pid.is_empty() {
                        obj.parent_id = Some(pid.to_string());
                    }
                }
                // P8-S2: datum attachment + vertical-extent constraints
                if let Some(b) = bottom_level_id {
                    if !b.is_empty() {
                        obj.bottom_level_id = Some(b.clone());
                    }
                }
                if let Some(t) = top_level_id {
                    if !t.is_empty() {
                        obj.top_level_id = Some(t.clone());
                    }
                }
            }
            if p.has_level_extent(&component_id) {
                p.resolve_level_extent(&component_id)
                    .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            }
            p.objects
                .get(&component_id)
                .expect("domain object was just created")
                .clone()
        }
        GenRuleRequest::Line {
            name,
            path,
            alignment,
            diameter,
            ..
        } => {
            use omnim_core::Point3D;
            // 路径契约同 Road：path 为规范输入，alignment[] 为遗留别名。授权矩阵：line × point。
            let line_spec: PathSpec = match (path, alignment) {
                (Some(_), Some(_)) => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "provide either `path` or legacy `alignment`, not both".into(),
                    ));
                }
                (Some(p), None) => p.clone().normalize(false),
                (None, Some(a)) => a.clone().normalize(false),
                (None, None) => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        "line genrule requires at least 2 points".into(),
                    ));
                }
            };
            if line_spec.closed {
                return Err((StatusCode::BAD_REQUEST, "line path must be open".into()));
            }
            omnim_model::gen_rule::matrix::authorize("line", "point")
                .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            validate_spec(&line_spec, 2).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
            let pts: Vec<Point3D> = line_spec
                .points
                .iter()
                .map(|c| Point3D {
                    x: c[0],
                    y: c[1],
                    z: c[2],
                })
                .collect();
            let mesh = omnim_model::gen_rule::linear_component::build_guide_line(
                &pts,
                if *diameter > 0.0 { *diameter } else { 0.05 },
                16,
            );
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            // FeatureLine/ContourLine map to the proto ObjectType when available.
            let object_type = omnim_core::ObjectType::FeatureLine;
            let id = p.create_object(object_type, name).id.clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            obj.set_property("genesis_class", str_prop("Point"));
            obj.set_property("genesis_form", str_prop("point"));
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
        GenRuleRequest::Assembly {
            name, components, ..
        } => {
            use omnim_core::parametric_operation::Operation;
            use omnim_core::{ParametricGeometry, ParametricOperation, Point3D, Transform};
            use omnim_model::gen_rule::assembly::{build_assembly, AssemblyComponent as Ac};
            let assy_components: Vec<Ac> = components
                .iter()
                .map(|c| {
                    let op = match c.shape.as_str() {
                        "cylinder" => Operation::Cylinder(omnim_core::Cylinder {
                            radius: c.p1,
                            height: c.p2,
                            segments: c.p3.max(3.0) as i32,
                        }),
                        "sphere" => Operation::Sphere(omnim_core::Sphere {
                            radius: c.p1,
                            segments: c.p2.max(3.0) as i32,
                        }),
                        "cone" => Operation::Cone(omnim_core::Cone {
                            radius_bottom: c.p1,
                            radius_top: c.p2,
                            height: c.p3,
                            segments: 16,
                        }),
                        _ => Operation::Box(omnim_core::Box {
                            length: c.p1,
                            width: c.p2,
                            height: c.p3,
                        }),
                    };
                    Ac {
                        name: c.name.clone(),
                        geometry: ParametricGeometry {
                            operations: vec![ParametricOperation {
                                operation: Some(op),
                            }],
                        },
                        transform: Transform {
                            translation: Some(Point3D {
                                x: c.tx,
                                y: c.ty,
                                z: c.tz,
                            }),
                            rotation: None,
                            scale: None,
                            matrix: Vec::new(),
                        },
                    }
                })
                .collect();

            let mesh = build_assembly(assy_components);
            let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
            let id = p
                .create_object(omnim_core::ObjectType::Assembly, name)
                .id
                .clone();
            let obj = p
                .objects
                .get_mut(&id)
                .expect("genrule object was just created");
            obj.geometry = Some(geom);
            if let Some(pid) = parent_id {
                if !pid.is_empty() {
                    obj.parent_id = Some(pid.to_string());
                }
            }
            obj.clone()
        }
    };

    // Ensure children index is in sync after setting parent_ids
    p.objects.rebuild_children();

    // Record undo command — one step for the whole action (P8-S4: a routed
    // pipe and its elbow fittings are created together).
    if extra_created.is_empty() {
        exe.record_create(&obj);
    } else {
        let mut all = vec![obj.clone()];
        all.extend(extra_created);
        exe.record_create_batch(&all);
    }

    Ok(Json(obj))
}

// ── Opening schedule (Phase 8-1/8-4): door/window table over a subtree ──────

#[derive(Deserialize)]
struct ScheduleQuery {
    /// Container root (Building/Storey/Assembly/…): schedule covers the whole
    /// subtree. Absent → the whole project.
    #[serde(default)]
    root_id: Option<String>,
}

/// One grouped schedule row (DOMIANS civil/quantity concept; BUILDING §8-1).
#[derive(Serialize)]
struct ScheduleRow {
    object_type: String,
    /// Frame variant properties carried on the family (sizes round to mm).
    frame_type: Option<String>,
    leaf_count: Option<u32>,
    with_sill: Option<bool>,
    with_lintel: Option<bool>,
    /// Rounded [mm] instance size.
    width_mm: u32,
    height_mm: u32,
    count: u32,
}

/// `GET /api/schedules/openings?root_id=` — grouped door/window schedule.
async fn openings_schedule(
    State(state): State<SharedState>,
    Query(q): Query<ScheduleQuery>,
) -> Result<Json<Vec<ScheduleRow>>, ApiError> {
    let p = state.project.read().await;
    // Candidate set: the whole project or the root's subtree.
    let ids: Vec<String> = if let Some(root) = q.root_id.as_deref() {
        if p.objects.get(root).is_none() {
            return Err(ApiError::not_found(format!("object '{}' not found", root)));
        }
        let mut stack = vec![root.to_string()];
        let mut ids = Vec::new();
        while let Some(id) = stack.pop() {
            ids.push(id.clone());
            for child in p.objects.children_of(&id) {
                stack.push(child.id.clone());
            }
        }
        ids
    } else {
        p.objects.list().iter().map(|o| o.id.clone()).collect()
    };

    // Group by (type, size-mm, frame props).
    let mut groups: std::collections::HashMap<GroupKey, u32> = Default::default();
    for id in ids {
        let Some(obj) = p.objects.get(&id) else {
            continue;
        };
        let kind = match obj.object_type {
            t if t == omnim_core::ObjectType::Door as i32 => "door",
            t if t == omnim_core::ObjectType::Window as i32 => "window",
            _ => continue,
        };
        let w = prop_f64(obj, "opening_width").unwrap_or(0.0);
        let h = prop_f64(obj, "opening_height").unwrap_or(0.0);
        let key = GroupKey {
            kind: kind.to_string(),
            width_mm: (w * 1000.0).round() as u32,
            height_mm: (h * 1000.0).round() as u32,
            frame_type: prop_string(obj, "frame_type"),
            leaf_count: prop_string(obj, "leaf_count").and_then(|v| v.parse::<u32>().ok()),
            with_sill: prop_string(obj, "with_sill").map(|v| v == "true"),
            with_lintel: prop_string(obj, "with_lintel").map(|v| v == "true"),
        };
        *groups.entry(key).or_insert(0) += 1;
    }

    let mut rows: Vec<ScheduleRow> = groups
        .into_iter()
        .map(|(k, count): (GroupKey, u32)| ScheduleRow {
            object_type: k.kind.clone(),
            frame_type: k.frame_type,
            leaf_count: k.leaf_count,
            with_sill: k.with_sill,
            with_lintel: k.with_lintel,
            width_mm: k.width_mm,
            height_mm: k.height_mm,
            count,
        })
        .collect();
    rows.sort_by(|a, b| {
        a.object_type
            .cmp(&b.object_type)
            .then(a.width_mm.cmp(&b.width_mm))
            .then(a.height_mm.cmp(&b.height_mm))
    });
    Ok(Json(rows))
}

/// Grouping key (type + instance size + frame variants).
#[derive(Hash, PartialEq, Eq, Clone)]
struct GroupKey {
    kind: String,
    width_mm: u32,
    height_mm: u32,
    frame_type: Option<String>,
    leaf_count: Option<u32>,
    with_sill: Option<bool>,
    with_lintel: Option<bool>,
}

// ── Terrain (Phase 8-2): read-only elevation query + earthwork balance ─────

#[derive(Deserialize)]
struct ElevationQuery {
    x: f64,
    y: f64,
}

/// `GET /api/terrain/{id}/elevation?x=&y=` — barycentric TIN elevation;
/// 404 when the query point is outside the hull.
async fn terrain_elevation(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(q): Query<ElevationQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let p = state.project.read().await;
    let obj = p
        .objects
        .get(&id)
        .filter(|o| o.object_type == omnim_core::ObjectType::TerrainModel as i32)
        .ok_or_else(|| ApiError::not_found(format!("terrain model '{}' not found", id)))?;
    let points = survey_points_of(obj)?;
    let tin =
        omnim_model::civil::TinModel::from_survey_points(&points).map_err(ApiError::internal)?;
    let Some(z) = tin.elevation_at(q.x, q.y) else {
        return Err(ApiError::not_found(format!(
            "point ({}, {}) is outside terrain '{}'",
            q.x, q.y, obj.name
        )));
    };
    Ok(Json(serde_json::json!({
        "elevation": (z * 1000.0).round() / 1000.0,
        "terrain_id": obj.id,
        "vertex_count": tin.stats().vertex_count,
        "triangle_count": tin.triangle_count(),
    })))
}

#[derive(Deserialize)]
struct ContoursRequest {
    /// Vertical spacing between contour levels (metres, > 0).
    interval: f64,
    /// Reference elevation for level indices (metres, default 0).
    #[serde(default)]
    base_z: f64,
}

/// `POST /api/terrain/{id}/contours` — extract TIN contours and persist them
/// as `ContourLine` objects (8-2-S1, DATA_MODEL §6.8).
///
/// The whole extraction is one undoable batch and persisted by default.
async fn terrain_contours(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<ContoursRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !req.interval.is_finite() || req.interval <= 0.0 {
        return Err(ApiError::bad_request(
            "interval must be finite and positive",
        ));
    }
    if !req.base_z.is_finite() {
        return Err(ApiError::bad_request("base_z must be finite"));
    }
    // Same lock order as mutation::apply: project -> save_path -> executor.
    let mut p = state.project.write().await;
    let save_path = state.save_path.read().await.clone();
    let mut exe = state.executor.write().await;

    let terrain = p
        .objects
        .get(&id)
        .filter(|o| o.object_type == c::ObjectType::TerrainModel as i32)
        .cloned()
        .ok_or_else(|| ApiError::not_found(format!("terrain model '{}' not found", id)))?;
    let points = survey_points_of(&terrain)?;
    let tin =
        omnim_model::civil::TinModel::from_survey_points(&points).map_err(ApiError::internal)?;
    let polylines = tin
        .contours(req.interval, req.base_z)
        .map_err(ApiError::bad_request)?;

    if polylines.is_empty() {
        return Ok(Json(serde_json::json!({
            "terrain_id": id,
            "interval": req.interval,
            "base_z": req.base_z,
            "elevations": [],
            "contour_count": 0,
            "point_count": 0,
            "created": [],
        })));
    }

    // Count components per level so multi-component names get stable suffixes.
    let mut components_per_level: std::collections::BTreeMap<i64, usize> =
        std::collections::BTreeMap::new();
    for line in &polylines {
        *components_per_level.entry(line.contour_index).or_insert(0) += 1;
    }
    let mut seen_per_level: std::collections::BTreeMap<i64, usize> =
        std::collections::BTreeMap::new();

    let mut created: Vec<omnim_model::OmniObject> = Vec::with_capacity(polylines.len());
    let mut elevations: Vec<f64> = Vec::new();
    let mut total_points = 0usize;

    for line in &polylines {
        let part = {
            let n = seen_per_level.entry(line.contour_index).or_insert(0);
            *n += 1;
            *n
        };
        let base_name = format!("Contour {} {:.3}m", terrain.name, line.elevation);
        let name = if components_per_level[&line.contour_index] > 1 {
            format!("{} #{}", base_name, part)
        } else {
            base_name
        };
        let mut alignment: Vec<c::Point3D> = line
            .points
            .iter()
            .map(|pt| c::Point3D {
                x: pt[0],
                y: pt[1],
                z: pt[2],
            })
            .collect();
        if line.closed {
            alignment.push(alignment[0].clone());
        }
        let mesh = omnim_model::gen_rule::linear_component::build_guide_line(&alignment, 0.05, 16);
        let geom = omnim_model::geometry::mesh_to_geometry(&mesh);
        let oid = p
            .create_object(c::ObjectType::ContourLine, &name)
            .id
            .clone();
        let obj = p
            .objects
            .get_mut(&oid)
            .expect("contour object was just created");
        obj.geometry = Some(geom);
        obj.set_property("terrain_id", str_prop(&terrain.id));
        obj.set_property("elevation", str_prop(&format!("{:.3}", line.elevation)));
        obj.set_property("interval", str_prop(&format!("{}", req.interval)));
        obj.set_property(
            "contour_index",
            str_prop(&format!("{}", line.contour_index)),
        );
        obj.set_property(
            "closed",
            str_prop(if line.closed { "true" } else { "false" }),
        );
        obj.set_property(
            "points",
            str_prop(&serde_json::to_string(&line.points).unwrap_or_default()),
        );
        obj.set_property("point_count", str_prop(&format!("{}", line.points.len())));
        total_points += line.points.len();
        if elevations.last().copied() != Some(line.elevation) {
            elevations.push(line.elevation);
        }
        created.push(obj.clone());
    }

    p.objects.rebuild_children();
    exe.record_create_batch(&created);
    let _ = mutation::persist(&save_path, &p);

    Ok(Json(serde_json::json!({
        "terrain_id": id,
        "interval": req.interval,
        "base_z": req.base_z,
        "elevations": elevations,
        "contour_count": created.len(),
        "point_count": total_points,
        "created": created,
    })))
}

#[derive(Deserialize)]
struct EarthworkRequest {
    /// Interior point grid cell size (metres).
    cell: f64,
    /// Design level (metres).
    design_z: f64,
    /// Survey points directly (creates no object).
    #[serde(default)]
    points: Vec<[f64; 3]>,
    /// ...or an existing TerrainModel's id.
    #[serde(default)]
    terrain_object_id: Option<String>,
}

/// `POST /api/earthwork` — grid cut/fill balance (DOMIANS earthwork):
/// reads the TIN (either an existing terrain object or inline survey points)
/// and integrates cut/fill per cell centre. No mutation.
async fn earthwork_balance(
    State(state): State<SharedState>,
    Json(req): Json<EarthworkRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !(req.cell > 0.0) {
        return Err(ApiError::bad_request("cell must be positive"));
    }
    let points: Vec<[f64; 3]> = if let Some(tid) = req.terrain_object_id.as_deref() {
        let p = state.project.read().await;
        let obj = p
            .objects
            .get(tid)
            .filter(|o| o.object_type == omnim_core::ObjectType::TerrainModel as i32)
            .ok_or_else(|| ApiError::not_found(format!("terrain model '{}' not found", tid)))?;
        survey_points_of(obj)?
    } else if !req.points.is_empty() {
        req.points.clone()
    } else {
        return Err(ApiError::bad_request(
            "provide either `points` or `terrain_object_id`",
        ));
    };
    let tin =
        omnim_model::civil::TinModel::from_survey_points(&points).map_err(ApiError::bad_request)?;
    let balance = tin.earthwork(req.design_z, req.cell);
    let stats = tin.stats();
    Ok(Json(serde_json::json!({
        "cut_volume_m3": balance.cut_volume_m3,
        "fill_volume_m3": balance.fill_volume_m3,
        "net_volume_m3": balance.net_volume_m3,
        "design_z": balance.design_z,
        "cell_size": balance.cell_size,
        "grid_cols": balance.grid_cols,
        "grid_rows": balance.grid_rows,
        "sampled_cells": balance.sampled_cells,
        "outside_cells": balance.outside_cells,
        "vertex_count": stats.vertex_count,
        "triangle_count": stats.triangle_count,
    })))
}

/// Read the survey points stored on a TerrainModel object.
fn survey_points_of(obj: &omnim_model::OmniObject) -> Result<Vec<[f64; 3]>, ApiError> {
    let json = prop_string(obj, "survey_points")
        .ok_or_else(|| ApiError::internal("terrain object has no survey_points"))?;
    serde_json::from_str(&json)
        .map_err(|e| ApiError::internal(format!("survey_points are corrupt: {}", e)))
}

/// Phase 8-3 (ROADMAP): branch a routed pipe.
///
/// `branch_point` snaps onto the host's `route_points` polyline (tolerance
/// 0.1 m); the branch is a second routed pipe from the snapped point to
/// `target`, plus a tee fitting at the junction parented to the host. The
/// whole action is one undo step at the caller (`record_create_batch`).
#[allow(clippy::too_many_arguments)]
fn genrule_pipe_branch(
    p: &mut omnim_model::Project,
    exe: &mut omnim_omcom::Executor,
    host_id: &str,
    branch_point: [f64; 3],
    target: [f64; 3],
    // `None` or non-positive → fall back to the host pipe's `pipe_radius`.
    branch_radius: Option<f64>,
    name: &str,
    series_id: Option<&str>,
    extra_created: &mut Vec<omnim_model::OmniObject>,
) -> Result<omnim_model::OmniObject, (StatusCode, String)> {
    use omnim_model::gen_rule::pipe_route;

    let (dx, dy, dz) = (
        target[0] - branch_point[0],
        target[1] - branch_point[1],
        target[2] - branch_point[2],
    );
    if (dx * dx + dy * dy + dz * dz).sqrt() < 1e-9 {
        return Err((
            StatusCode::BAD_REQUEST,
            "target must differ from branch_point".into(),
        ));
    }
    let host = p.objects.get(host_id).cloned().ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            format!("host pipe '{}' not found", host_id),
        )
    })?;
    if host.object_type != omnim_core::ObjectType::PipePlant as i32 {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("object '{}' is not a pipe", host.name),
        ));
    }
    let branch_radius = branch_radius.filter(|r| *r > 0.0).or_else(|| {
        host.get_property("pipe_radius")
            .and_then(|_| prop_string(&host, "pipe_radius"))
            .and_then(|v| v.parse::<f64>().ok())
    });
    let Some(branch_radius) = branch_radius else {
        return Err((
            StatusCode::BAD_REQUEST,
            "pipe radius must be positive".into(),
        ));
    };
    let route_points: Vec<[f64; 3]> = host
        .get_property("route_points")
        .and_then(|_| prop_string(&host, "route_points"))
        .and_then(|json| serde_json::from_str::<Vec<[f64; 3]>>(&json).ok())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                format!("pipe '{}' has no route", host.name),
            )
        })?;
    let Some((snapped, dist)) = nearest_on_route(&route_points, branch_point) else {
        return Err((StatusCode::BAD_REQUEST, "host route is empty".into()));
    };
    if dist > 0.1 {
        return Err((
            StatusCode::BAD_REQUEST,
            format!(
                "branch_point is {:.3} m off the host route (tolerance 0.1 m)",
                dist
            ),
        ));
    }

    // Branch pipe: two routed points, feature-tree Pipe-Path template.
    let branch_points = vec![snapped, target];
    let branch_len = pipe_route::route_length(&branch_points);
    let params: std::collections::HashMap<String, f64> = [
        ("length".to_string(), branch_len * 1000.0),
        ("radius".to_string(), branch_radius * 1000.0),
    ]
    .into_iter()
    .collect();
    let branch_id = p
        .instantiate_domain_object(
            omnim_core::ObjectType::PipePlant,
            "Pipe-Path",
            name,
            &params,
            branch_points.clone(),
            false,
            Vec::new(),
            0.0,
            series_id,
        )
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let branch_obj = {
        let unit = |a: &[f64; 3], b: &[f64; 3]| -> [f64; 3] {
            let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
            let len = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-12);
            [dx / len, dy / len, dz / len]
        };
        let obj = p
            .objects
            .get_mut(&branch_id)
            .expect("branch pipe was just created");
        obj.set_property(
            "route_points",
            str_prop(&serde_json::to_string(&branch_points).unwrap_or_default()),
        );
        obj.set_property("pipe_radius", str_prop(&format!("{}", branch_radius)));
        obj.set_property("route_length", str_prop(&format!("{}", branch_len)));
        obj.set_property("host_pipe_id", str_prop(host_id));
        obj.parent_id = Some(host_id.to_string());
        // Connectors: start faces the tee, end is the free branch end.
        obj.instance_connectors = vec![
            omnim_model::InstanceConnector {
                id: "branch-in".into(),
                name: "Branch start".into(),
                position: snapped,
                direction: unit(&target, &snapped),
                bore: branch_radius * 2.0,
                connection_type_code: "pipe".into(),
            },
            omnim_model::InstanceConnector {
                id: "end".into(),
                name: "End".into(),
                position: target,
                direction: unit(&snapped, &target),
                bore: branch_radius * 2.0,
                connection_type_code: "pipe".into(),
            },
        ];
        obj.clone()
    };

    // Tee fitting at the junction (parented to the host, like elbows).
    let fid = p
        .create_object(
            omnim_core::ObjectType::Fitting,
            &format!("{}-tee", host.name),
        )
        .id
        .clone();
    {
        let fitting = p
            .objects
            .get_mut(&fid)
            .expect("fitting object was just created");
        fitting.geometry = Some(omnim_model::geometry::mesh_to_geometry(
            &omnim_model::gen_rule::fitting::build_tee_fitting(snapped, branch_radius * 1.15),
        ));
        fitting.parent_id = Some(host_id.to_string());
        fitting.set_property("host_pipe_id", str_prop(host_id));
        fitting.set_property("branch_pipe_id", str_prop(&branch_id));
        fitting.set_property("fitting_type", str_prop("tee"));
        fitting.set_property("bore", str_prop(&format!("{}", branch_radius * 2.0)));
        extra_created.push(fitting.clone());
    }

    // One undo step: branch pipe first, tee pushes after (caller batches).
    let _ = exe; // undo recorded by caller via record_create_batch
    Ok(branch_obj)
}

/// Nearest point on a polyline and its distance (branch snapping).
fn nearest_on_route(points: &[[f64; 3]], query: [f64; 3]) -> Option<([f64; 3], f64)> {
    if points.len() < 2 {
        return None;
    }
    let mut best: Option<([f64; 3], f64)> = None;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let len2 = dx * dx + dy * dy + dz * dz;
        if len2 < 1e-18 {
            continue;
        }
        let t = (((query[0] - a[0]) * dx + (query[1] - a[1]) * dy + (query[2] - a[2]) * dz) / len2)
            .clamp(0.0, 1.0);
        let pt = [a[0] + t * dx, a[1] + t * dy, a[2] + t * dz];
        let (ex, ey, ez) = (query[0] - pt[0], query[1] - pt[1], query[2] - pt[2]);
        let d = (ex * ex + ey * ey + ez * ez).sqrt();
        if best.map(|(_, bd)| d < bd).unwrap_or(true) {
            best = Some((pt, d));
        }
    }
    best
}

/// Helper: create an object via the catalog/series system.
/// Only used when the user explicitly selects a series.
///
/// Creates a plain object (not a Component) with correct geometry from
/// the old mesh generation code, and sets catalog_ref for traceability.
fn genrule_create_catalog(
    p: &mut omnim_model::Project,
    req: &GenRuleRequest,
    series_id: &str,
    parent_id: Option<&str>,
) -> Result<omnim_model::OmniObject, (StatusCode, String)> {
    use omnim_model::catalog::CatalogRef;
    use omnim_model::series_store::SelectionEngine;

    let (name, object_type) = match req {
        GenRuleRequest::Wall { name, .. } => (name.as_str(), omnim_core::ObjectType::Wall),
        GenRuleRequest::Slab { name, .. } => (name.as_str(), omnim_core::ObjectType::Slab),
        GenRuleRequest::Road { name, .. } => (name.as_str(), omnim_core::ObjectType::Road),
        GenRuleRequest::Pipe { name, .. } => (name.as_str(), omnim_core::ObjectType::PipePlant),
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "series not supported for this type".into(),
            ))
        }
    };

    let answer =
        omnim_model::Project::object_type_to_series_answer_pub(object_type).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                format!("no series answer for type {:?}", object_type),
            )
        })?;

    // Domain check
    let (_series_domain, _series_name_clone, series_id_clone) = {
        let s = p.series.find_by_name(series_id).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                format!("series '{}' not found", series_id),
            )
        })?;
        let expected_domain = object_type_to_domain(object_type);
        if s.domain != expected_domain {
            return Err((
                StatusCode::BAD_REQUEST,
                format!(
                    "series '{}' has domain '{}', but '{}' requires domain '{}'. \
                     Select a series from the '{}' domain (e.g., Concrete-C30 for building walls).",
                    s.name,
                    s.domain,
                    object_type_name(object_type),
                    expected_domain,
                    expected_domain,
                ),
            ));
        }
        (s.domain.clone(), s.name.clone(), s.id.clone())
    };

    // Select the component def from the series
    let comp_def_id = {
        let s = p.series.find_by_name(series_id).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                format!("series '{}' not found", series_id),
            )
        })?;
        let result = SelectionEngine::select(s, &[answer]).map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                format!("series selection failed: {}", e),
            )
        })?;
        let library = LIBRARY.read().unwrap();
        let library = library.as_ref().unwrap();
        let comp_def = library
            .catalog
            .get(&result.component_def_id)
            .or_else(|| library.catalog.find_by_name(&result.component_def_id))
            .ok_or_else(|| {
                (
                    StatusCode::BAD_REQUEST,
                    format!("component def '{}' not found", result.component_def_id),
                )
            })?;
        (comp_def.id.clone(), result.selector_path)
    };

    // Create a plain object (not a Component) with correct geometry
    let mesh = match req {
        GenRuleRequest::Wall {
            length,
            height,
            core_thickness,
            finish_thickness,
            start_x,
            start_y,
            start_z,
            end_x,
            end_y,
            end_z,
            ..
        } => {
            let miter_ext = 3.0 * (*core_thickness + 2.0 * *finish_thickness);
            let mut m = omnim_model::gen_rule::layer_extrusion::build_wall(
                *length + miter_ext,
                *height,
                *core_thickness,
                *finish_thickness,
            );
            // Transform wall to align with start->end direction
            if *end_x != *start_x || *end_y != *start_y || *end_z != *start_z {
                let dx = *end_x - *start_x;
                let dy = *end_y - *start_y;
                let angle = dy.atan2(dx);
                let (half_cos, half_sin) = ((angle * 0.5).cos(), (angle * 0.5).sin());
                let t = omnim_core::Transform {
                    matrix: Vec::new(),
                    translation: Some(omnim_core::Point3D {
                        x: (*start_x + *end_x) / 2.0,
                        y: (*start_y + *end_y) / 2.0,
                        z: (*start_z + *end_z) / 2.0,
                    }),
                    rotation: Some(omnim_core::Rotation {
                        x: 0.0,
                        y: 0.0,
                        z: half_sin,
                        w: half_cos,
                    }),
                    scale: None,
                };
                m = omnim_model::geometry::transform_mesh(&m, &t);
            }
            m
        }
        GenRuleRequest::Slab {
            length,
            width,
            structural_thickness,
            finish_thickness,
            ..
        } => omnim_model::gen_rule::layer_extrusion::build_slab(
            *length,
            *width,
            *structural_thickness,
            *finish_thickness,
        ),
        GenRuleRequest::Road {
            length,
            width,
            thickness,
            ..
        } => omnim_model::gen_rule::linear_component::build_road(
            *length,
            *width,
            *thickness * 0.7,
            *thickness * 0.3,
            30,
        ),
        GenRuleRequest::Pipe { length, radius, .. } => {
            omnim_model::gen_rule::linear_component::build_pipe(*length, *radius, 20)
        }
        _ => unreachable!(),
    };
    let geom = omnim_model::geometry::mesh_to_geometry(&mesh);

    let id = p.create_object(object_type, name).id.clone();
    {
        let obj = p.objects.get_mut(&id).expect("object was just created");
        obj.geometry = Some(geom);
        obj.catalog_ref = Some(CatalogRef {
            component_def_id: comp_def_id.0,
            series_id: series_id_clone,
            selector_path: comp_def_id.1,
            param_values: std::collections::HashMap::new(),
        });

        if let Some(pid) = parent_id {
            if !pid.is_empty() {
                obj.parent_id = Some(pid.to_string());
            }
        }
    }

    p.objects.rebuild_children();

    Ok(p.objects.get(&id).unwrap().clone())
}

/// Map an ObjectType to its expected domain string.
fn object_type_to_domain(ot: omnim_core::ObjectType) -> &'static str {
    use omnim_core::ObjectType::*;
    match ot {
        Wall | Slab | Floor | Door | Window | Beam | Column | Stair | Roof | Building
        | BuildingStorey | Space | Site => "building",
        Road | Bridge | Tunnel | Dam | Culvert | RetainingWall | PipeCivil | Pier | Manhole
        | Abutment => "civil",
        PipePlant | Duct | CableTray | AirTerminal | Tank | Pump | Valve | HeatExchanger
        | Reactor | StructuralSteel | Fitting | Luminaire | Ahu | Chiller | Transformer => "piping",
        FeatureLine | ContourLine => "general",
        _ => "general",
    }
}

/// Map an ObjectType to a human-readable name.
fn object_type_name(ot: omnim_core::ObjectType) -> &'static str {
    use omnim_core::ObjectType::*;
    match ot {
        Wall => "wall",
        Slab => "slab",
        Floor => "floor",
        Door => "door",
        Window => "window",
        Opening => "opening",
        Beam => "beam",
        Column => "column",
        Stair => "stair",
        Roof => "roof",
        Building => "building",
        BuildingStorey => "storey",
        Space => "space",
        Site => "site",
        Road => "road",
        Bridge => "bridge",
        Tunnel => "tunnel",
        Dam => "dam",
        Culvert => "culvert",
        RetainingWall => "retaining wall",
        PipeCivil => "civil pipe",
        Pier => "pier",
        Manhole => "manhole",
        Abutment => "abutment",
        PipePlant => "pipe",
        Duct => "duct",
        CableTray => "cable tray",
        AirTerminal => "air terminal",
        Tank => "tank",
        Pump => "pump",
        Valve => "valve",
        HeatExchanger => "heat exchanger",
        Reactor => "reactor",
        StructuralSteel => "structural steel",
        Fitting => "fitting",
        Luminaire => "luminaire",
        Ahu => "AHU",
        Chiller => "chiller",
        Transformer => "transformer",
        FeatureLine => "feature line",
        ContourLine => "contour line",
        _ => "unknown",
    }
}

// ============================================================
// Sketch endpoints
// ============================================================

#[derive(Serialize)]
struct SketchResponse {
    id: String,
    name: String,
    origin: Point3DJson,
    normal: Vector3DJson,
    entity_count: usize,
    constraint_count: usize,
    solved: bool,
    component_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Point3DJson {
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Serialize, Deserialize)]
struct Vector3DJson {
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Deserialize)]
struct CreateSketchRequest {
    name: String,
    origin: Option<Point3DJson>,
    normal: Option<Vector3DJson>,
    component_id: Option<String>,
}

#[derive(Deserialize)]
struct AddEntityRequest {
    entity_type: String,
    points: Vec<Point3DJson>,
    radius: Option<f64>,
    sides: Option<i32>,
    #[serde(default)]
    construction: bool,
}

#[derive(Deserialize)]
struct UpdateEntityRequest {
    points: Option<Vec<Point3DJson>>,
    radius: Option<f64>,
    sides: Option<i32>,
    construction: Option<bool>,
}

#[derive(Deserialize)]
struct AddConstraintRequest {
    constraint_type: String,
    entity_refs: Vec<(usize, usize)>,
    value: Option<f64>,
}

fn sketch_to_response(s: &omnim_sketch::Sketch) -> SketchResponse {
    SketchResponse {
        id: s.id.clone(),
        name: s.name.clone(),
        origin: Point3DJson {
            x: s.origin.x,
            y: s.origin.y,
            z: s.origin.z,
        },
        normal: Vector3DJson {
            x: s.normal.x,
            y: s.normal.y,
            z: s.normal.z,
        },
        entity_count: s.entities.len(),
        constraint_count: s.constraints.len(),
        solved: s.solved,
        component_id: s.component_id.clone(),
    }
}

async fn list_sketches(
    State(state): State<SharedState>,
    Query(params): Query<HashMap<String, String>>,
) -> Json<Vec<SketchResponse>> {
    let p = state.project.read().await;
    if let Some(comp_id) = params.get("component_id") {
        Json(
            p.sketches
                .find_by_component(comp_id)
                .iter()
                .map(|s| sketch_to_response(s))
                .collect(),
        )
    } else {
        Json(
            p.sketches
                .list()
                .iter()
                .map(|s| sketch_to_response(s))
                .collect(),
        )
    }
}

async fn create_sketch(
    State(state): State<SharedState>,
    Json(req): Json<CreateSketchRequest>,
) -> Result<Json<SketchResponse>, ApiError> {
    let origin = req
        .origin
        .map(|o| c::Point3D {
            x: o.x,
            y: o.y,
            z: o.z,
        })
        .unwrap_or(c::Point3D {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
    let normal = req
        .normal
        .map(|n| c::Vector3D {
            x: n.x,
            y: n.y,
            z: n.z,
        })
        .unwrap_or(c::Vector3D {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
    let component_id = req.component_id.clone().unwrap_or_default();
    if !component_id.is_empty() {
        let bad = state
            .project
            .read()
            .await
            .objects
            .get(&component_id)
            .map(|o| o.object_type != c::ObjectType::Component as i32)
            .unwrap_or(true);
        if bad {
            return Err(ApiError::bad_request(format!(
                "Component '{}' not found",
                component_id
            )));
        }
    }
    let op = c::operation::Op::CreateSketch(c::CreateSketchOperation {
        name: req.name,
        origin: Some(origin),
        normal: Some(normal),
        component_id,
    });
    let result = mutation::apply(&state, c::Action::CreateSketch, vec![mutation::op(op)]).await?;
    let result = mutation::require_success(result)?;
    let sketch_id = result.created_ids.first().cloned().ok_or_else(|| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "sketch creation returned no id",
        )
    })?;
    let p = state.project.read().await;
    let sketch = p.sketches.get(&sketch_id).ok_or_else(|| {
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "created sketch vanished")
    })?;
    Ok(Json(sketch_to_response(sketch)))
}

async fn get_sketch(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<omnim_sketch::Sketch>, (StatusCode, String)> {
    let p = state.project.read().await;
    p.sketches
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("Sketch {} not found", id)))
}

async fn delete_sketch(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    if state.project.read().await.sketches.get(&id).is_none() {
        return Err(ApiError::not_found(format!("Sketch {} not found", id)));
    }
    let op = c::operation::Op::DeleteSketch(c::DeleteSketchOperation { sketch_id: id });
    let result = mutation::apply(&state, c::Action::DeleteSketch, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct UpdateSketchRequest {
    origin: Option<Point3DJson>,
    name: Option<String>,
}

async fn update_sketch(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateSketchRequest>,
) -> Result<Json<omnim_sketch::Sketch>, ApiError> {
    if state.project.read().await.sketches.get(&id).is_none() {
        return Err(ApiError::not_found(format!("Sketch {} not found", id)));
    }
    let op = c::operation::Op::UpdateSketch(c::UpdateSketchOperation {
        sketch_id: id.clone(),
        origin: req.origin.map(|o| c::Point3D {
            x: o.x,
            y: o.y,
            z: o.z,
        }),
        name: req.name,
    });
    let result = mutation::apply(&state, c::Action::UpdateSketch, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    let p = state.project.read().await;
    let sketch = p
        .sketches
        .get(&id)
        .ok_or_else(|| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "sketch vanished"))?;
    Ok(Json(sketch.clone()))
}

async fn add_sketch_entity(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddEntityRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if state.project.read().await.sketches.get(&id).is_none() {
        return Err(ApiError::not_found(format!("Sketch {} not found", id)));
    }

    let entity_type = match req.entity_type.as_str() {
        "point" => c::SketchEntityType::SketchPoint,
        "line" => c::SketchEntityType::SketchLine,
        "circle" => c::SketchEntityType::SketchCircle,
        "arc" => c::SketchEntityType::SketchArc,
        "rectangle" => c::SketchEntityType::SketchRectangle,
        "polygon" => c::SketchEntityType::SketchPolygon,
        "ellipse" => c::SketchEntityType::SketchEllipse,
        "spline" => c::SketchEntityType::SketchSpline,
        "polyline" => c::SketchEntityType::SketchPolyline,
        _ => {
            return Err(ApiError::bad_request(format!(
                "Unknown entity type: {}",
                req.entity_type
            )))
        }
    };

    let op = c::operation::Op::AddSketchEntity(c::AddSketchEntityOperation {
        sketch_id: id.clone(),
        entity: Some(c::SketchEntityData {
            id: String::new(),
            entity_type: entity_type as i32,
            points: req
                .points
                .iter()
                .map(|p| c::Point3D {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                })
                .collect(),
            radius: req.radius.unwrap_or(0.0),
            sides: req.sides.unwrap_or(0),
            construction: req.construction,
        }),
    });
    let result =
        mutation::apply(&state, c::Action::AddSketchEntity, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    let p = state.project.read().await;
    let idx = p
        .sketches
        .get(&id)
        .and_then(|s| s.entities.len().checked_sub(1))
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "sketch entity creation returned no index",
            )
        })?;
    Ok(Json(serde_json::json!({ "index": idx })))
}

async fn add_sketch_constraint(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddConstraintRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if state.project.read().await.sketches.get(&id).is_none() {
        return Err(ApiError::not_found(format!("Sketch {} not found", id)));
    }

    let constraint_type = match req.constraint_type.as_str() {
        "horizontal" => c::SketchConstraintType::SketchHorizontal,
        "vertical" => c::SketchConstraintType::SketchVertical,
        "coincident" => c::SketchConstraintType::SketchCoincident,
        "parallel" => c::SketchConstraintType::SketchParallel,
        "perpendicular" => c::SketchConstraintType::SketchPerpendicular,
        "length" => c::SketchConstraintType::SketchLength,
        "distance" => c::SketchConstraintType::SketchDistance,
        "angle" => c::SketchConstraintType::SketchAngle,
        "radius" => c::SketchConstraintType::SketchRadius,
        "diameter" => c::SketchConstraintType::SketchDiameter,
        "tangent" => c::SketchConstraintType::SketchTangent,
        "symmetric" => c::SketchConstraintType::SketchSymmetric,
        "fixed" => c::SketchConstraintType::SketchFixed,
        "at_midpoint" => c::SketchConstraintType::SketchAtMidpoint,
        "equal_length" => c::SketchConstraintType::SketchEqualLength,
        "equal_radius" => c::SketchConstraintType::SketchEqualRadius,
        "pt_on_line" => c::SketchConstraintType::SketchPtOnLine,
        "pt_on_circle" => c::SketchConstraintType::SketchPtOnCircle,
        "same_orientation" => c::SketchConstraintType::SketchSameOrientation,
        _ => {
            return Err(ApiError::bad_request(format!(
                "Unknown constraint type: {}",
                req.constraint_type
            )))
        }
    };

    // SketchPointRef indices are 1-based on the wire; the REST contract is 0-based.
    let entity_refs: Vec<c::SketchPointRef> = req
        .entity_refs
        .iter()
        .map(|(ei, pi)| c::SketchPointRef {
            entity_index: (ei + 1) as i32,
            point_index: (pi + 1) as i32,
        })
        .collect();

    let op = c::operation::Op::AddSketchConstraint(c::AddSketchConstraintOperation {
        sketch_id: id.clone(),
        constraint: Some(c::SketchConstraintData {
            id: String::new(),
            constraint_type: constraint_type as i32,
            entity_refs,
            value: req.value.unwrap_or(0.0),
        }),
    });
    let result = mutation::apply(
        &state,
        c::Action::AddSketchConstraint,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    let p = state.project.read().await;
    let idx = p
        .sketches
        .get(&id)
        .and_then(|s| s.constraints.len().checked_sub(1))
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "sketch constraint creation returned no index",
            )
        })?;
    Ok(Json(serde_json::json!({ "index": idx })))
}

#[derive(Serialize)]
struct SolveResponse {
    success: bool,
    dof: i32,
    message: String,
}

async fn solve_sketch(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<SolveResponse>, ApiError> {
    // Solve runs through the Executor (undoable, matches post-image), but the
    // response body needs the SolveResult details that the command protocol
    // does not carry — derive them deterministically from a probe copy.
    let probe = {
        let p = state.project.read().await;
        let sketch = p
            .sketches
            .get(&id)
            .ok_or_else(|| ApiError::not_found(format!("Sketch {} not found", id)))?;
        sketch.clone()
    };
    let mut probe = probe;
    let result = omnim_sketch::solver::solve(&mut probe);
    let response = SolveResponse {
        success: result.success,
        dof: result.dof,
        message: result.message,
    };

    let op = c::operation::Op::SolveSketch(c::SolveSketchOperation { sketch_id: id });
    let result = mutation::apply(&state, c::Action::SolveSketch, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(Json(response))
}

async fn delete_sketch_entity(
    State(state): State<SharedState>,
    Path((id, idx)): Path<(String, usize)>,
) -> Result<StatusCode, ApiError> {
    {
        let p = state.project.read().await;
        let sketch = p
            .sketches
            .get(&id)
            .ok_or_else(|| ApiError::not_found(format!("Sketch {} not found", id)))?;
        if idx >= sketch.entities.len() {
            return Err(ApiError::not_found(format!(
                "Entity index {} out of range",
                idx
            )));
        }
    }
    let op = c::operation::Op::DeleteSketchEntity(c::DeleteSketchEntityOperation {
        sketch_id: id,
        entity_index: (idx + 1) as i32,
    });
    let result = mutation::apply(
        &state,
        c::Action::DeleteSketchEntity,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn update_sketch_entity(
    State(state): State<SharedState>,
    Path((id, idx)): Path<(String, usize)>,
    Json(req): Json<UpdateEntityRequest>,
) -> Result<StatusCode, ApiError> {
    let p = state.project.read().await;
    if p.sketches.get(&id).is_none() {
        return Err(ApiError::not_found(format!("Sketch {} not found", id)));
    }
    if p.sketches
        .get(&id)
        .map(|s| idx >= s.entities.len())
        .unwrap_or(true)
    {
        return Err(ApiError::not_found(format!(
            "Entity index {} out of range",
            idx
        )));
    }
    drop(p);
    let op = c::operation::Op::UpdateSketchEntity(c::UpdateSketchEntityOperation {
        sketch_id: id,
        entity_index: (idx + 1) as i32,
        points: req.points.map(|points| c::PointList {
            values: points
                .iter()
                .map(|p| c::Point3D {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                })
                .collect(),
        }),
        radius: req.radius,
        sides: req.sides,
        construction: req.construction,
    });
    let result = mutation::apply(
        &state,
        c::Action::UpdateSketchEntity,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_sketch_constraint(
    State(state): State<SharedState>,
    Path((id, idx)): Path<(String, usize)>,
) -> Result<StatusCode, ApiError> {
    {
        let p = state.project.read().await;
        let sketch = p
            .sketches
            .get(&id)
            .ok_or_else(|| ApiError::not_found(format!("Sketch {} not found", id)))?;
        if idx >= sketch.constraints.len() {
            return Err(ApiError::not_found(format!(
                "Constraint index {} out of range",
                idx
            )));
        }
    }
    let op = c::operation::Op::RemoveSketchConstraint(c::RemoveSketchConstraintOperation {
        sketch_id: id,
        constraint_index: (idx + 1) as i32,
    });
    let result = mutation::apply(
        &state,
        c::Action::RemoveSketchConstraint,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================
// Undo / Redo endpoints
// ============================================================

#[derive(Serialize)]
struct UndoRedoResponse {
    success: bool,
    message: String,
}

async fn undo(
    State(state): State<SharedState>,
) -> Result<Json<UndoRedoResponse>, (StatusCode, String)> {
    let mut p = state.project.write().await;
    let mut exe = state.executor.write().await;
    match exe.undo(&mut p) {
        Ok(msg) => {
            let save_path = state.save_path.read().await.clone();
            mutation::persist(&save_path, &p);
            Ok(Json(UndoRedoResponse {
                success: true,
                message: msg,
            }))
        }
        Err(e) => Ok(Json(UndoRedoResponse {
            success: false,
            message: e,
        })),
    }
}

async fn redo(
    State(state): State<SharedState>,
) -> Result<Json<UndoRedoResponse>, (StatusCode, String)> {
    let mut p = state.project.write().await;
    let mut exe = state.executor.write().await;
    match exe.redo(&mut p) {
        Ok(msg) => {
            let save_path = state.save_path.read().await.clone();
            mutation::persist(&save_path, &p);
            Ok(Json(UndoRedoResponse {
                success: true,
                message: msg,
            }))
        }
        Err(e) => Ok(Json(UndoRedoResponse {
            success: false,
            message: e,
        })),
    }
}

#[derive(Serialize)]
struct UndoStatusResponse {
    can_undo: bool,
    can_redo: bool,
    undo_depth: usize,
}

async fn undo_status(State(state): State<SharedState>) -> Json<UndoStatusResponse> {
    let exe = state.executor.read().await;
    Json(UndoStatusResponse {
        can_undo: exe.can_undo(),
        can_redo: exe.can_redo(),
        undo_depth: exe.undo_depth(),
    })
}

#[derive(Serialize)]
struct MeshResponse {
    objects: Vec<MeshObject>,
}

#[derive(Serialize)]
struct MeshObject {
    id: String,
    name: String,
    object_type: String,
    vertex_count: u32,
    triangle_count: u32,
    positions: Vec<f32>,
    normals: Vec<f32>,
    bbox_min: [f32; 3],
    bbox_max: [f32; 3],
    /// P8-S4: storey association, so the viewport can filter by level.
    level_id: Option<String>,
    bottom_level_id: Option<String>,
    elevation: Option<f64>,
}

async fn get_mesh(State(state): State<SharedState>) -> Json<MeshResponse> {
    let p = state.project.read().await;
    let mut objects = Vec::new();

    for obj in p.objects.list() {
        if let Some(geom) = &obj.geometry {
            if let Some(mut mesh) = omnim_model::geometry::geometry_to_mesh(geom) {
                // Only classic catalog Component instances are authored in
                // millimetres. Domain-typed objects (Wall/Slab/Roof/Floor from
                // the PathSweep/genrule kernels) also carry a `catalog_ref` for
                // traceability but their geometry is already in metres — scaling
                // those by 0.001 made new walls/slabs invisible.
                let is_mm_catalog_component = obj.catalog_ref.is_some()
                    && obj.object_type == omnim_core::ObjectType::Component as i32;
                if is_mm_catalog_component {
                    mesh = omnim_model::geometry::scale_mesh(&mesh, 0.001);
                }
                let mut positions = Vec::new();
                let mut normals = Vec::new();
                let mut triangle_count = 0u32;

                for face in &mesh.faces {
                    let indices = &face.vertex_indices;
                    if indices.len() < 3 {
                        continue;
                    }
                    for i in 1..indices.len() - 1 {
                        for &idx in &[indices[0], indices[i], indices[i + 1]] {
                            let idx = idx as usize;
                            if idx < mesh.vertices.len() {
                                let p = &mesh.vertices[idx];
                                // Rust uses Z-up, Three.js now uses Z-up — no swap needed
                                positions.push(p.x as f32);
                                positions.push(p.y as f32);
                                positions.push(p.z as f32);
                            }
                            if idx < mesh.normals.len() {
                                let n = &mesh.normals[idx];
                                // No swap needed
                                normals.push(n.x as f32);
                                normals.push(n.y as f32);
                                normals.push(n.z as f32);
                            }
                        }
                        triangle_count += 1;
                    }
                }

                let bbox = omnim_model::geometry::compute_bbox(&mesh);
                let bbox_min = bbox
                    .min
                    .as_ref()
                    .map(|m| [m.x as f32, m.y as f32, m.z as f32])
                    .unwrap_or([0.0; 3]);
                let bbox_max = bbox
                    .max
                    .as_ref()
                    .map(|m| [m.x as f32, m.y as f32, m.z as f32])
                    .unwrap_or([0.0; 3]);

                objects.push(MeshObject {
                    id: obj.id.clone(),
                    name: obj.name.clone(),
                    object_type: obj.object_type_name().to_string(),
                    level_id: obj.level_id.clone(),
                    bottom_level_id: obj.bottom_level_id.clone(),
                    elevation: obj.elevation,
                    vertex_count: positions.len() as u32 / 3,
                    triangle_count,
                    positions,
                    normals,
                    bbox_min,
                    bbox_max,
                });
            }
        }
    }

    Json(MeshResponse { objects })
}

fn parse_type(s: &str) -> omnim_core::ObjectType {
    match s.to_lowercase().as_str() {
        "site" => omnim_core::ObjectType::Site,
        "building" => omnim_core::ObjectType::Building,
        "storey" | "floor" => omnim_core::ObjectType::BuildingStorey,
        "space" => omnim_core::ObjectType::Space,
        "wall" => omnim_core::ObjectType::Wall,
        "beam" => omnim_core::ObjectType::Beam,
        "column" => omnim_core::ObjectType::Column,
        "slab" => omnim_core::ObjectType::Slab,
        "door" => omnim_core::ObjectType::Door,
        "window" => omnim_core::ObjectType::Window,
        "opening" => omnim_core::ObjectType::Opening,
        "stair" => omnim_core::ObjectType::Stair,
        "roof" => omnim_core::ObjectType::Roof,
        "duct" => omnim_core::ObjectType::Duct,
        "cable_tray" | "cabletray" => omnim_core::ObjectType::CableTray,
        "air_terminal" | "airterminal" | "diffuser" => omnim_core::ObjectType::AirTerminal,
        "ahu" | "air_handler" => omnim_core::ObjectType::Ahu,
        "chiller" => omnim_core::ObjectType::Chiller,
        "transformer" => omnim_core::ObjectType::Transformer,
        "luminaire" | "light" | "lighting" => omnim_core::ObjectType::Luminaire,
        "road" => omnim_core::ObjectType::Road,
        "bridge" => omnim_core::ObjectType::Bridge,
        "tunnel" => omnim_core::ObjectType::Tunnel,
        "dam" => omnim_core::ObjectType::Dam,
        "tank" => omnim_core::ObjectType::Tank,
        "pump" => omnim_core::ObjectType::Pump,
        "valve" => omnim_core::ObjectType::Valve,
        "pipe" => omnim_core::ObjectType::PipePlant,
        "pier" => omnim_core::ObjectType::Pier,
        "manhole" => omnim_core::ObjectType::Manhole,
        "abutment" => omnim_core::ObjectType::Abutment,
        "part" => omnim_core::ObjectType::Part,
        "assembly" => omnim_core::ObjectType::Assembly,
        "gear" => omnim_core::ObjectType::Gear,
        "shaft" => omnim_core::ObjectType::Shaft,
        "bearing" => omnim_core::ObjectType::Bearing,
        "motor" => omnim_core::ObjectType::Motor,
        "fitting" => omnim_core::ObjectType::Fitting,
        "compressor" => omnim_core::ObjectType::Compressor,
        "instrument" | "sensor" | "transmitter" => omnim_core::ObjectType::Instrument,
        "spring" => omnim_core::ObjectType::Spring,
        "seal" => omnim_core::ObjectType::Seal,
        _ => omnim_core::ObjectType::Generic,
    }
}

fn parse_category(s: &str) -> omnim_core::MaterialCategory {
    match s.to_lowercase().as_str() {
        "metal" => omnim_core::MaterialCategory::Metal,
        "concrete" => omnim_core::MaterialCategory::Concrete,
        "wood" => omnim_core::MaterialCategory::Wood,
        "masonry" => omnim_core::MaterialCategory::Masonry,
        "plastic" => omnim_core::MaterialCategory::Plastic,
        "composite" => omnim_core::MaterialCategory::Composite,
        "glass" => omnim_core::MaterialCategory::Glass,
        "insulation" => omnim_core::MaterialCategory::Insulation,
        "soil" => omnim_core::MaterialCategory::Soil,
        "water" => omnim_core::MaterialCategory::Water,
        _ => omnim_core::MaterialCategory::Other,
    }
}

fn parse_phase(s: &str) -> omnim_core::LifecyclePhase {
    match s.to_lowercase().as_str() {
        "planning" => omnim_core::LifecyclePhase::Planning,
        "design" => omnim_core::LifecyclePhase::Design,
        "procurement" => omnim_core::LifecyclePhase::Procurement,
        "construction" => omnim_core::LifecyclePhase::Construction,
        "commissioning" => omnim_core::LifecyclePhase::CommissioningAcceptance,
        "asset" => omnim_core::LifecyclePhase::Asset,
        "operation" => omnim_core::LifecyclePhase::OperationMaintenance,
        "production" => omnim_core::LifecyclePhase::Production,
        "decommissioning" => omnim_core::LifecyclePhase::Decommissioning,
        _ => omnim_core::LifecyclePhase::Unspecified,
    }
}

fn parse_admin_level(s: &str) -> omnim_core::AdministrativeLevel {
    match s.to_lowercase().as_str() {
        "world" => omnim_core::AdministrativeLevel::World,
        "country" => omnim_core::AdministrativeLevel::Country,
        "province" => omnim_core::AdministrativeLevel::Province,
        "prefecture" => omnim_core::AdministrativeLevel::Prefecture,
        "county" => omnim_core::AdministrativeLevel::County,
        "township" => omnim_core::AdministrativeLevel::Township,
        "community" => omnim_core::AdministrativeLevel::Community,
        "block" => omnim_core::AdministrativeLevel::Block,
        "parcel" => omnim_core::AdministrativeLevel::Parcel,
        _ => omnim_core::AdministrativeLevel::Unspecified,
    }
}

fn parse_breakdown_level(s: &str) -> omnim_core::BreakdownLevel {
    match s.to_lowercase().as_str() {
        "program" => omnim_core::BreakdownLevel::Program,
        "project" => omnim_core::BreakdownLevel::Project,
        "sub_project" | "subproject" => omnim_core::BreakdownLevel::SubProject,
        "unit" => omnim_core::BreakdownLevel::Unit,
        "building" => omnim_core::BreakdownLevel::Building,
        "storey" => omnim_core::BreakdownLevel::Storey,
        "zone" => omnim_core::BreakdownLevel::Zone,
        "system" => omnim_core::BreakdownLevel::System,
        "element" => omnim_core::BreakdownLevel::Element,
        "part" => omnim_core::BreakdownLevel::Part,
        _ => omnim_core::BreakdownLevel::Unspecified,
    }
}

fn parse_breakdown_convention(s: &str) -> omnim_core::BreakdownConvention {
    match s.to_lowercase().as_str() {
        "building" => omnim_core::BreakdownConvention::Building,
        "plant" => omnim_core::BreakdownConvention::Plant,
        "civil" => omnim_core::BreakdownConvention::Civil,
        "mechanical" => omnim_core::BreakdownConvention::Mechanical,
        _ => omnim_core::BreakdownConvention::Unspecified,
    }
}

pub async fn start(server_cfg: ServerConfig) {
    let addr = format!("{}:{}", server_cfg.host, server_cfg.port);
    let sock_addr: std::net::SocketAddr = addr.parse().expect("parse addr");
    let socket = tokio::net::TcpSocket::new_v4().expect("create socket");
    if let Err(e) = socket.set_reuseaddr(true) {
        eprintln!("Warning: could not set SO_REUSEADDR: {}", e);
    }
    if let Err(e) = socket.bind(sock_addr) {
        if e.kind() == std::io::ErrorKind::AddrInUse {
            eprintln!(
                "[omnim] port {} is already in use — another OmniM server is likely running.",
                server_cfg.port
            );
            eprintln!("[omnim] kill it first (scripts/dev-server.sh does this automatically), or set OMNIM_PORT to a different port.");
            std::process::exit(1);
        }
        panic!("bind {addr}: {e}");
    }
    let listener = socket.listen(1024).expect("listen");

    println!(
        "OmniM Server running at http://{}:{}",
        server_cfg.host, server_cfg.port
    );

    let router = create_router_with_role_and_system(
        server_cfg.project,
        server_cfg.save_path,
        SystemInfo {
            host: server_cfg.host.clone(),
            port: server_cfg.port,
        },
        server_cfg.role,
    );
    axum::serve(listener, router).await.expect("server error");
}

pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub project: SharedProject,
    pub save_path: Option<String>,
    /// SECURITY_PRIVACY §3 (UI-SEC-02): local capability role.
    pub role: Role,
}

// IFC Export Handler
async fn export_ifc(State(state): State<SharedState>) -> impl IntoResponse {
    let p = state.project.read().await;
    let ifc_content = omnim_ifc::export_ifc(&p);
    (
        [
            ("Content-Type", "application/ifc"),
            (
                "Content-Disposition",
                "attachment; filename=\"project.ifc\"",
            ),
        ],
        ifc_content,
    )
}

// Import uses raw string body, not this struct

#[derive(Serialize)]
struct ImportIfcResponse {
    success: bool,
    imported: usize,
    objects: usize,
    message: String,
}

#[derive(Deserialize)]
struct ImportIfcQuery {
    normalize: Option<bool>,
    mode: Option<String>,
}

// IFC Import Handler
async fn import_ifc(
    State(state): State<SharedState>,
    Query(query): Query<ImportIfcQuery>,
    body: String,
) -> Result<Json<ImportIfcResponse>, StatusCode> {
    let imported = omnim_ifc::import_ifc_with_options(
        &body,
        omnim_ifc::ImportOptions {
            normalize_to_origin: query.normalize.unwrap_or(true),
        },
    );

    match imported {
        Ok(imported_proj) => {
            let imported_count = imported_proj.objects.len();
            let mode = query.mode.as_deref().unwrap_or("merge");
            let mut p = state.project.write().await;

            // Bulk import is one whole-project transaction: snapshot before the
            // write, then record the before/after pair on the undo stack.
            let before = p.clone();
            if mode == "replace" {
                // UI-DAT-10: replacing the project is destructive — snapshot
                // the pre-import state as a named recovery point.
                write_snapshot(&state, &before, "Replace import", "IFC_REPLACE").await;
                *p = imported_proj;
            } else {
                for obj in imported_proj.objects.list() {
                    p.objects.insert(obj.clone());
                }
                for mat in imported_proj.materials.list() {
                    p.materials.insert(mat.clone());
                }
                for record in imported_proj.lifecycle.list() {
                    p.lifecycle.insert(record.clone());
                }
                p.objects.rebuild_children();
            }
            {
                let mut exe = state.executor.write().await;
                exe.record_project_replace(before, &p);
            }
            let save_path = state.save_path.read().await.clone();
            mutation::persist(&save_path, &p);

            Ok(Json(ImportIfcResponse {
                success: true,
                imported: imported_count,
                objects: p.objects.len(),
                message: format!("Successfully imported {} objects", imported_count),
            }))
        }
        Err(e) => {
            let p = state.project.read().await;
            Ok(Json(ImportIfcResponse {
                success: false,
                imported: 0,
                objects: p.objects.len(),
                message: format!("Import failed: {}", e),
            }))
        }
    }
}

// ============================================================
// Sketch → 3D Feature Endpoints
// ============================================================

#[derive(Deserialize)]
struct ExtrudeSketchRequest {
    depth: f64,
    direction_x: Option<f64>,
    direction_y: Option<f64>,
    direction_z: Option<f64>,
}

#[derive(Serialize)]
struct FeatureResponse {
    success: bool,
    message: String,
    vertices: usize,
    faces: usize,
    object_id: String,
}

async fn extrude_sketch_handler(
    Path(id): Path<String>,
    State(state): State<SharedState>,
    Json(req): Json<ExtrudeSketchRequest>,
) -> Result<Json<FeatureResponse>, ApiError> {
    // Precheck: 404 for unknown sketch; unsolved sketches are test-solved on a
    // probe copy so an unsolvable profile fails with the same 400 as before.
    let must_solve = {
        let p = state.project.read().await;
        let sketch = p
            .sketches
            .get(&id)
            .ok_or_else(|| ApiError::not_found(format!("Sketch {} not found", id)))?;
        if sketch.solved {
            false
        } else {
            let mut probe = sketch.clone();
            let result = omnim_sketch::solver::solve(&mut probe);
            if !result.success {
                return Err(ApiError::bad_request("Sketch is unsolvable"));
            }
            true
        }
    };

    let mut ops = Vec::new();
    if must_solve {
        ops.push(mutation::op(c::operation::Op::SolveSketch(
            c::SolveSketchOperation {
                sketch_id: id.clone(),
            },
        )));
    }
    ops.push(mutation::op(c::operation::Op::ExtrudeSketch(
        c::ExtrudeSketchOperation {
            sketch_id: id,
            depth: req.depth,
            direction: Some(c::Vector3D {
                x: req.direction_x.unwrap_or(0.0),
                y: req.direction_y.unwrap_or(0.0),
                z: req.direction_z.unwrap_or(1.0),
            }),
        },
    )));
    let result = mutation::apply(&state, c::Action::ExtrudeSketch, ops).await?;
    let result = mutation::require_success(result)?;
    let object_id = result
        .created_ids
        .last()
        .cloned()
        .ok_or_else(|| ApiError::internal("extrude created no object"))?;

    let p = state.project.read().await;
    let obj = p
        .objects
        .get(&object_id)
        .ok_or_else(|| ApiError::internal("extruded object vanished"))?;
    let mesh = obj
        .geometry
        .as_ref()
        .and_then(omnim_model::geometry::geometry_to_mesh);
    let (vertices, faces) = mesh
        .map(|m| (m.vertices.len(), m.faces.len()))
        .unwrap_or((0, 0));
    Ok(Json(FeatureResponse {
        success: true,
        message: format!("Extruded sketch with {} depth", req.depth),
        vertices,
        faces,
        object_id,
    }))
}

#[derive(Deserialize)]
struct RevolveSketchRequest {
    angle: f64,
    axis_origin_x: Option<f64>,
    axis_origin_y: Option<f64>,
    axis_origin_z: Option<f64>,
    axis_direction_x: Option<f64>,
    axis_direction_y: Option<f64>,
    axis_direction_z: Option<f64>,
}

async fn revolve_sketch_handler(
    Path(id): Path<String>,
    State(state): State<SharedState>,
    Json(req): Json<RevolveSketchRequest>,
) -> Result<Json<FeatureResponse>, ApiError> {
    // Precheck: 404 for unknown sketch; unsolved sketches are test-solved on a
    // probe copy so an unsolvable profile fails with the same 400 as before.
    let must_solve = {
        let p = state.project.read().await;
        let sketch = p
            .sketches
            .get(&id)
            .ok_or_else(|| ApiError::not_found(format!("Sketch {} not found", id)))?;
        if sketch.solved {
            false
        } else {
            let mut probe = sketch.clone();
            let result = omnim_sketch::solver::solve(&mut probe);
            if !result.success {
                return Err(ApiError::bad_request("Sketch is unsolvable"));
            }
            true
        }
    };

    let mut ops = Vec::new();
    if must_solve {
        ops.push(mutation::op(c::operation::Op::SolveSketch(
            c::SolveSketchOperation {
                sketch_id: id.clone(),
            },
        )));
    }
    ops.push(mutation::op(c::operation::Op::RevolveSketch(
        c::RevolveSketchOperation {
            sketch_id: id,
            angle: req.angle,
            axis_origin: Some(c::Point3D {
                x: req.axis_origin_x.unwrap_or(0.0),
                y: req.axis_origin_y.unwrap_or(0.0),
                z: req.axis_origin_z.unwrap_or(0.0),
            }),
            axis_direction: Some(c::Vector3D {
                x: req.axis_direction_x.unwrap_or(0.0),
                y: req.axis_direction_y.unwrap_or(0.0),
                z: req.axis_direction_z.unwrap_or(1.0),
            }),
        },
    )));
    let result = mutation::apply(&state, c::Action::RevolveSketch, ops).await?;
    let result = mutation::require_success(result)?;
    let object_id = result
        .created_ids
        .last()
        .cloned()
        .ok_or_else(|| ApiError::internal("revolve created no object"))?;

    let p = state.project.read().await;
    let obj = p
        .objects
        .get(&object_id)
        .ok_or_else(|| ApiError::internal("revolved object vanished"))?;
    let mesh = obj
        .geometry
        .as_ref()
        .and_then(omnim_model::geometry::geometry_to_mesh);
    let (vertices, faces) = mesh
        .map(|m| (m.vertices.len(), m.faces.len()))
        .unwrap_or((0, 0));
    Ok(Json(FeatureResponse {
        success: true,
        message: format!("Revolved sketch with angle {}", req.angle),
        vertices,
        faces,
        object_id,
    }))
}

// ============================================================
// Component Endpoints
// ============================================================

#[derive(Serialize, Clone)]
struct ComponentResponse {
    id: String,
    name: String,
    feature_count: usize,
    sketch_ids: Vec<String>,
    parent_id: Option<String>,
}

#[derive(Deserialize)]
struct CreateComponentRequest {
    name: String,
    parent_id: Option<String>,
}

async fn list_components(State(state): State<SharedState>) -> Json<Vec<ComponentResponse>> {
    let p = state.project.read().await;
    let comps = p.component_ids();
    Json(
        comps
            .iter()
            .map(|id| {
                let obj = p.objects.get(id).unwrap();
                ComponentResponse {
                    id: obj.id.clone(),
                    name: obj.name.clone(),
                    feature_count: obj.features.len(),
                    sketch_ids: obj.sketch_ids.clone(),
                    parent_id: obj.parent_id.clone(),
                }
            })
            .collect(),
    )
}

async fn create_component_handler(
    State(state): State<SharedState>,
    Json(req): Json<CreateComponentRequest>,
) -> Result<Json<ComponentResponse>, ApiError> {
    let op = c::operation::Op::CreateComponent(c::CreateComponentOperation {
        name: req.name,
        parent_id: req.parent_id.clone().unwrap_or_default(),
    });
    let result =
        mutation::apply(&state, c::Action::CreateComponent, vec![mutation::op(op)]).await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("component creation returned no id"))?;
    let p = state.project.read().await;
    let obj = p
        .objects
        .get(&id)
        .ok_or_else(|| ApiError::internal("created component vanished"))?;
    Ok(Json(ComponentResponse {
        id: obj.id.clone(),
        name: obj.name.clone(),
        feature_count: 0,
        sketch_ids: obj.sketch_ids.clone(),
        parent_id: obj.parent_id.clone(),
    }))
}

async fn get_component(
    Path(id): Path<String>,
    State(state): State<SharedState>,
) -> Result<Json<ComponentResponse>, (StatusCode, String)> {
    let p = state.project.read().await;
    let obj = p
        .objects
        .get(&id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("Component {} not found", id)))?;
    if obj.object_type != c::ObjectType::Component as i32 {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Object {} is not a Component", id),
        ));
    }
    Ok(Json(ComponentResponse {
        id: obj.id.clone(),
        name: obj.name.clone(),
        feature_count: obj.features.len(),
        sketch_ids: obj.sketch_ids.clone(),
        parent_id: obj.parent_id.clone(),
    }))
}

async fn delete_component(
    Path(id): Path<String>,
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    {
        let p = state.project.read().await;
        let obj = p
            .objects
            .get(&id)
            .ok_or_else(|| ApiError::not_found(format!("Component {} not found", id)))?;
        if obj.object_type != c::ObjectType::Component as i32 {
            return Err(ApiError::bad_request(format!(
                "Object {} is not a Component",
                id
            )));
        }
    }
    let op = c::operation::Op::DeleteComponent(c::DeleteComponentOperation {
        component_id: id.clone(),
    });
    let result =
        mutation::apply(&state, c::Action::DeleteComponent, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(Json(serde_json::json!({"success": true, "id": id})))
}

// ============================================================
// Feature Endpoints (on Components)
// ============================================================

#[derive(Serialize, Clone)]
struct FeatureResponseItem {
    id: String,
    name: String,
    feature_type: String,
    sketch_id: String,
    input_sketch_ids: Vec<String>,
    axis_sketch_id: String,
    depth: f64,
    angle: f64,
    is_cut: bool,
    order: i32,
    suppressed: bool,
    dirty: bool,
}

#[derive(Deserialize)]
struct AddFeatureRequest {
    feature_type: String,
    sketch_id: String,
    input_sketch_ids: Option<Vec<String>>,
    axis_sketch_id: Option<String>,
    depth: Option<f64>,
    direction_x: Option<f64>,
    direction_y: Option<f64>,
    direction_z: Option<f64>,
    angle: Option<f64>,
    is_cut: Option<bool>,
    lod: Option<f64>,
}

async fn list_features(
    Path(id): Path<String>,
    State(state): State<SharedState>,
) -> Result<Json<Vec<FeatureResponseItem>>, (StatusCode, String)> {
    let p = state.project.read().await;
    let features = p
        .get_features(&id)
        .map_err(|e| (StatusCode::NOT_FOUND, e))?;
    Ok(Json(
        features
            .iter()
            .map(|f| FeatureResponseItem {
                id: f.id.clone(),
                name: f.name.clone(),
                feature_type: format!("{:?}", f.feature_type).to_lowercase(),
                sketch_id: f.sketch_id.clone(),
                input_sketch_ids: f.input_sketch_ids.clone(),
                axis_sketch_id: f.axis_sketch_id.clone(),
                depth: f.depth,
                angle: f.angle,
                is_cut: f.is_cut,
                order: f.order,
                suppressed: f.suppressed,
                dirty: f.dirty,
            })
            .collect(),
    ))
}

async fn add_feature_handler(
    Path(component_id): Path<String>,
    State(state): State<SharedState>,
    Json(req): Json<AddFeatureRequest>,
) -> Result<Json<FeatureResponseItem>, ApiError> {
    // Verify sketch exists (same 404 as before; component errors surface as 400)
    if state
        .project
        .read()
        .await
        .sketches
        .get(&req.sketch_id)
        .is_none()
    {
        return Err(ApiError::not_found(format!(
            "Sketch {} not found",
            req.sketch_id
        )));
    }

    let feature_type = match req.feature_type.to_lowercase().as_str() {
        "revolve" => c::FeatureType::FeatureRevolve,
        "sweep" => c::FeatureType::FeatureSweep,
        "loft" => c::FeatureType::FeatureLoft,
        "fusion" => c::FeatureType::FeatureFusion,
        "lofted_fusion" => c::FeatureType::FeatureLoftedFusion,
        "boolean" => c::FeatureType::FeatureBoolean,
        "chamfer" => c::FeatureType::FeatureChamfer,
        "fillet" => c::FeatureType::FeatureFillet,
        "pattern" => c::FeatureType::FeaturePattern,
        "shell" => c::FeatureType::FeatureShell,
        _ => c::FeatureType::FeatureExtrude,
    };

    // Two ops in one command: add the feature, then rebuild the component —
    // an invalid rebuild now rolls the whole command back instead of leaving
    // a newly added feature behind.
    let feature_id = {
        let result = mutation::apply(
            &state,
            c::Action::AddFeature,
            vec![
                mutation::op(c::operation::Op::AddFeature(c::AddFeatureOperation {
                    component_id: component_id.clone(),
                    feature_type: feature_type as i32,
                    sketch_id: req.sketch_id.clone(),
                    depth: req.depth.unwrap_or(0.0),
                    direction: Some(c::Vector3D {
                        x: req.direction_x.unwrap_or(0.0),
                        y: req.direction_y.unwrap_or(0.0),
                        z: req.direction_z.unwrap_or(1.0),
                    }),
                    angle: req.angle.unwrap_or(0.0),
                    axis_origin: Some(c::Point3D {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    }),
                    axis_direction: Some(c::Vector3D {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    }),
                    is_cut: req.is_cut.unwrap_or(false),
                    input_sketch_ids: req.input_sketch_ids.clone().unwrap_or_default(),
                    axis_sketch_id: req.axis_sketch_id.clone().unwrap_or_default(),
                    name: Some(format!("{}-{}", req.feature_type, &req.sketch_id[..8])),
                    lod: Some(req.lod.unwrap_or(omnim_model::brep::DEFAULT_TOLERANCE)),
                })),
                mutation::op(c::operation::Op::RebuildFeatures(
                    c::RebuildFeaturesOperation {
                        component_id: component_id.clone(),
                        feature_id: None,
                    },
                )),
            ],
        )
        .await?;
        let result = mutation::require_success(result)?;
        result
            .created_ids
            .first()
            .cloned()
            .ok_or_else(|| ApiError::internal("add_feature returned no feature id"))?
    };

    let p = state.project.read().await;
    let obj = p
        .objects
        .get(&component_id)
        .ok_or_else(|| ApiError::internal("component vanished"))?;
    let f = obj
        .features
        .iter()
        .find(|f| f.id == feature_id)
        .ok_or_else(|| ApiError::internal("added feature vanished"))?;

    Ok(Json(FeatureResponseItem {
        id: f.id.clone(),
        name: f.name.clone(),
        feature_type: format!("{:?}", f.feature_type).to_lowercase(),
        sketch_id: f.sketch_id.clone(),
        input_sketch_ids: f.input_sketch_ids.clone(),
        axis_sketch_id: f.axis_sketch_id.clone(),
        depth: f.depth,
        angle: f.angle,
        is_cut: f.is_cut,
        order: f.order,
        suppressed: f.suppressed,
        dirty: f.dirty,
    }))
}

#[derive(Deserialize)]
struct UpdateFeatureRequest {
    sketch_id: Option<String>,
    axis_sketch_id: Option<String>,
    depth: Option<f64>,
    angle: Option<f64>,
    is_cut: Option<bool>,
    suppressed: Option<bool>,
    input_sketch_ids: Option<Vec<String>>,
    dependency_ids: Option<Vec<String>>,
    direction: Option<omnim_core::Vector3D>,
    axis_origin: Option<omnim_core::Point3D>,
    axis_direction: Option<omnim_core::Vector3D>,
    lod: Option<f64>,
    boolean_op: Option<i32>,
    pattern_count_x: Option<usize>,
    pattern_count_y: Option<usize>,
    pattern_count_z: Option<usize>,
}

async fn update_feature_handler(
    Path((component_id, feature_id)): Path<(String, String)>,
    State(state): State<SharedState>,
    Json(req): Json<UpdateFeatureRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    // Preserve the old 404s from Project::update_feature before touching state.
    {
        let p = state.project.read().await;
        if let Some(obj) = p.objects.get(&component_id) {
            if !obj.features.iter().any(|f| f.id == feature_id) {
                return Err(ApiError::not_found(format!(
                    "feature '{}' not found",
                    feature_id
                )));
            }
        } else {
            return Err(ApiError::not_found(format!(
                "component '{}' not found",
                component_id
            )));
        }
    }
    // Two ops in one command: edit the feature, then rebuild the component.
    let ops = vec![
        mutation::op(c::operation::Op::UpdateFeature(c::UpdateFeatureOperation {
            component_id: component_id.clone(),
            feature_id: feature_id.clone(),
            sketch_id: req.sketch_id.clone(),
            axis_sketch_id: req.axis_sketch_id.clone(),
            depth: req.depth,
            angle: req.angle,
            is_cut: req.is_cut,
            suppressed: req.suppressed,
            input_sketch_ids: req
                .input_sketch_ids
                .clone()
                .map(|ids| c::TagList { values: ids }),
            dependency_ids: req
                .dependency_ids
                .clone()
                .map(|ids| c::TagList { values: ids }),
            direction: req.direction.clone(),
            axis_origin: req.axis_origin.clone(),
            axis_direction: req.axis_direction.clone(),
            lod: req.lod,
            boolean_op: req.boolean_op,
            pattern_count_x: req.pattern_count_x.map(|c| c as i32),
            pattern_count_y: req.pattern_count_y.map(|c| c as i32),
            pattern_count_z: req.pattern_count_z.map(|c| c as i32),
        })),
        mutation::op(c::operation::Op::RebuildFeatures(
            c::RebuildFeaturesOperation {
                component_id: component_id.clone(),
                feature_id: None,
            },
        )),
    ];
    let result = mutation::apply(&state, c::Action::UpdateFeature, ops).await?;
    mutation::require_success(result)?;
    Ok(Json(serde_json::json!({"success": true})))
}

async fn remove_feature_handler(
    Path((component_id, feature_id)): Path<(String, String)>,
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    // Preserve the old 404s from Project::remove_feature before touching state.
    {
        let p = state.project.read().await;
        if let Some(obj) = p.objects.get(&component_id) {
            if !obj.features.iter().any(|f| f.id == feature_id) {
                return Err(ApiError::not_found(format!(
                    "feature '{}' not found in component '{}'",
                    feature_id, component_id
                )));
            }
        } else {
            return Err(ApiError::not_found(format!(
                "component '{}' not found",
                component_id
            )));
        }
    }
    // Two ops in one command: remove the feature, then rebuild the component.
    let ops = vec![
        mutation::op(c::operation::Op::RemoveFeature(c::RemoveFeatureOperation {
            component_id: component_id.clone(),
            feature_id: feature_id.clone(),
        })),
        mutation::op(c::operation::Op::RebuildFeatures(
            c::RebuildFeaturesOperation {
                component_id: component_id.clone(),
                feature_id: None,
            },
        )),
    ];
    let result = mutation::apply(&state, c::Action::RemoveFeature, ops).await?;
    mutation::require_success(result)?;
    Ok(Json(serde_json::json!({"success": true})))
}

async fn rebuild_component_handler(
    Path(id): Path<String>,
    State(state): State<SharedState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    // UI-DAT-10: a failed rebuild leaves the previous geometry in place; keep
    // the pre-rebuild project as a named snapshot so the recovery point is
    // explicit in project settings.
    let before = state.project.read().await.clone();
    let op = mutation::op(c::operation::Op::RebuildFeatures(
        c::RebuildFeaturesOperation {
            component_id: id.clone(),
            feature_id: None,
        },
    ));
    let result = match mutation::apply(&state, c::Action::RebuildFeatures, vec![op]).await {
        Ok(result) => result,
        Err(e) => {
            write_snapshot(
                &state,
                &before,
                "Feature rebuild failure",
                "REBUILD_FEATURES",
            )
            .await;
            return Err(e);
        }
    };
    if !result.success {
        write_snapshot(
            &state,
            &before,
            "Feature rebuild failure",
            "REBUILD_FEATURES",
        )
        .await;
    }
    mutation::require_success(result)?;
    Ok(Json(serde_json::json!({"success": true})))
}

#[derive(Deserialize)]
struct SectionQuery {
    plane_z: Option<f64>,
}

async fn section_handler(
    Path(id): Path<String>,
    State(state): State<SharedState>,
    Query(query): Query<SectionQuery>,
) -> Result<Json<Vec<omnim_model::geometry::SectionLine>>, (StatusCode, String)> {
    let plane_z = query.plane_z.unwrap_or(0.0);

    // Always rebuild to ensure ALL features have cached_geometry
    {
        let mut p = state.project.write().await;
        let _ = p.rebuild_component(&id);
    }

    let p = state.project.read().await;
    let obj = p.objects.get(&id).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            format!("component '{}' not found", id),
        )
    })?;

    let meshes: Vec<c::MeshGeometry> = obj
        .features
        .iter()
        .filter_map(|f| f.cached_geometry.clone())
        .collect();

    let merged = if meshes.len() > 1 {
        omnim_model::geometry::merge_meshes(&meshes)
    } else if let Some(m) = meshes.into_iter().next() {
        m
    } else {
        return Ok(Json(Vec::new()));
    };

    let lines = omnim_model::geometry::compute_section_lines(&merged, plane_z);
    Ok(Json(lines))
}

// ============================================================
// Catalog REST API
// ============================================================

async fn list_catalog() -> Json<Vec<omnim_model::catalog::ComponentDef>> {
    Json(
        LIBRARY
            .read()
            .unwrap()
            .as_ref()
            .unwrap()
            .catalog
            .list()
            .into_iter()
            .cloned()
            .collect(),
    )
}

#[derive(Deserialize)]
struct CreateComponentDefRequest {
    name: String,
    category: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    ifc_class: String,
    #[serde(default)]
    standard_reference: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    domain: String,
}

async fn create_component_def(
    State(state): State<SharedState>,
    Json(req): Json<CreateComponentDefRequest>,
) -> Result<Json<omnim_model::catalog::ComponentDef>, ApiError> {
    let op = c::operation::Op::DefineComponent(c::DefineComponentOperation {
        name: req.name,
        category: req.category,
        description: req.description,
        ifc_class: req.ifc_class,
        standard_reference: req.standard_reference,
        tags: req.tags,
        domain: req.domain,
    });
    let result =
        mutation::apply(&state, c::Action::DefineComponent, vec![mutation::op(op)]).await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("define_component returned no id"))?;
    let comp = LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError::internal("defined component vanished"))?;
    Ok(Json(comp))
}

async fn get_component_def(
    Path(id): Path<String>,
) -> Result<Json<omnim_model::catalog::ComponentDef>, StatusCode> {
    LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn delete_component_def(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .is_none()
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op =
        c::operation::Op::DeleteComponentDef(c::DeleteComponentDefOperation { component_id: id });
    let result = mutation::apply(
        &state,
        c::Action::DeleteComponentDef,
        vec![mutation::op(op)],
    )
    .await
    .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct AddParamRequest {
    name: String,
    #[serde(default = "default_param_type")]
    param_type: i32,
    #[serde(default)]
    default_value: f64,
    #[serde(default)]
    min_value: f64,
    #[serde(default = "default_max_value")]
    max_value: f64,
    #[serde(default)]
    step: f64,
    #[serde(default)]
    unit: String,
    #[serde(default)]
    formula: String,
    #[serde(default)]
    choices: Vec<String>,
    #[serde(default)]
    description: String,
}

fn default_param_type() -> i32 {
    1
}
fn default_max_value() -> f64 {
    f64::MAX
}

async fn add_component_param(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddParamRequest>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .is_none()
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op = c::operation::Op::AddComponentParam(c::AddComponentParamOperation {
        component_id: id,
        param_name: req.name,
        param_type: req.param_type,
        default_value: req.default_value,
        min_value: req.min_value,
        max_value: req.max_value,
        step: req.step,
        unit: req.unit,
        formula: req.formula,
        choices: req.choices,
        description: req.description,
    });
    let result = mutation::apply(&state, c::Action::AddComponentParam, vec![mutation::op(op)])
        .await
        .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
struct AddConnectorRequest {
    connector_id: String,
    connector_name: String,
    #[serde(default)]
    position_x_expr: String,
    #[serde(default)]
    position_y_expr: String,
    #[serde(default)]
    position_z_expr: String,
    #[serde(default)]
    direction_x_expr: String,
    #[serde(default)]
    direction_y_expr: String,
    #[serde(default = "default_dir_z")]
    direction_z_expr: String,
    #[serde(default)]
    bore_expr: String,
    #[serde(default)]
    connection_type_code: String,
    #[serde(default)]
    role: i32,
    #[serde(default)]
    up_x_expr: String,
    #[serde(default)]
    up_y_expr: String,
    #[serde(default)]
    up_z_expr: String,
}

fn default_dir_z() -> String {
    "1".into()
}

async fn add_connector(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddConnectorRequest>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .is_none()
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op = c::operation::Op::AddConnector(c::AddConnectorOperation {
        component_id: id,
        connector_id: req.connector_id,
        connector_name: req.connector_name,
        position_x_expr: req.position_x_expr,
        position_y_expr: req.position_y_expr,
        position_z_expr: req.position_z_expr,
        direction_x_expr: req.direction_x_expr,
        direction_y_expr: req.direction_y_expr,
        direction_z_expr: req.direction_z_expr,
        bore_expr: req.bore_expr,
        connection_type_code: req.connection_type_code,
        role: req.role,
        up_x_expr: req.up_x_expr,
        up_y_expr: req.up_y_expr,
        up_z_expr: req.up_z_expr,
    });
    let result = mutation::apply(&state, c::Action::AddConnector, vec![mutation::op(op)])
        .await
        .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::CREATED)
}

async fn publish_component(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .is_none()
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op = c::operation::Op::PublishComponent(c::PublishComponentOperation { component_id: id });
    let result = mutation::apply(&state, c::Action::PublishComponent, vec![mutation::op(op)])
        .await
        .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::OK)
}

#[derive(Deserialize)]
struct UpdateComponentDefRequest {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    ifc_class: Option<String>,
    #[serde(default)]
    standard_reference: Option<String>,
    #[serde(default)]
    tags: Option<Vec<String>>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    allowed_materials: Option<Vec<String>>,
    #[serde(default)]
    default_material: Option<String>,
    #[serde(default)]
    properties: Option<HashMap<String, String>>,
}

async fn update_component_def(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateComponentDefRequest>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .is_none()
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op = c::operation::Op::UpdateComponentDef(c::UpdateComponentDefOperation {
        component_id: id,
        name: req.name,
        category: req.category,
        description: req.description,
        ifc_class: req.ifc_class,
        standard_reference: req.standard_reference,
        tags: req.tags.map(|tags| c::TagList { values: tags }),
        domain: req.domain,
        allowed_materials: req.allowed_materials.map(|m| c::TagList { values: m }),
        default_material: req.default_material,
        properties: req.properties.unwrap_or_default(),
    });
    let result = mutation::apply(
        &state,
        c::Action::UpdateComponentDef,
        vec![mutation::op(op)],
    )
    .await
    .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::OK)
}

#[derive(Deserialize)]
struct UpdateParamRequest {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    param_type: Option<i32>,
    #[serde(default)]
    default_value: Option<f64>,
    #[serde(default)]
    min_value: Option<f64>,
    #[serde(default)]
    max_value: Option<f64>,
    #[serde(default)]
    step: Option<f64>,
    #[serde(default)]
    unit: Option<String>,
    #[serde(default)]
    formula: Option<String>,
    #[serde(default)]
    choices: Option<Vec<String>>,
    #[serde(default)]
    description: Option<String>,
}

async fn update_component_param(
    State(state): State<SharedState>,
    Path((id, idx)): Path<(String, usize)>,
    Json(req): Json<UpdateParamRequest>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .map(|comp| idx >= comp.params.len())
        .unwrap_or(true)
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op = c::operation::Op::UpdateComponentParam(c::UpdateComponentParamOperation {
        component_id: id,
        param_index: (idx + 1) as i32,
        name: req.name,
        param_type: req.param_type,
        default_value: req.default_value,
        min_value: req.min_value,
        max_value: req.max_value,
        step: req.step,
        unit: req.unit,
        formula: req.formula,
        choices: req.choices.map(|c| c::TagList { values: c }),
        description: req.description,
    });
    let result = mutation::apply(
        &state,
        c::Action::UpdateComponentParam,
        vec![mutation::op(op)],
    )
    .await
    .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::OK)
}

async fn delete_component_param(
    State(state): State<SharedState>,
    Path((id, idx)): Path<(String, usize)>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .map(|comp| idx >= comp.params.len())
        .unwrap_or(true)
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op = c::operation::Op::DeleteComponentParam(c::DeleteComponentParamOperation {
        component_id: id,
        param_index: (idx + 1) as i32,
    });
    let result = mutation::apply(
        &state,
        c::Action::DeleteComponentParam,
        vec![mutation::op(op)],
    )
    .await
    .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct AssignFeatureTreeRequest {
    feature_tree_id: String,
}

async fn assign_feature_tree(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AssignFeatureTreeRequest>,
) -> Result<StatusCode, StatusCode> {
    if LIBRARY
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .catalog
        .get(&id)
        .is_none()
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let op = c::operation::Op::AssignFeatureTree(c::AssignFeatureTreeOperation {
        component_id: id,
        feature_tree_id: req.feature_tree_id,
    });
    let result = mutation::apply(&state, c::Action::AssignFeatureTree, vec![mutation::op(op)])
        .await
        .map_err(|e| e.status)?;
    if !result.success {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::OK)
}

#[derive(Serialize)]
struct ExportCatalogResponse {
    path: String,
    component_count: usize,
}

/// Directory for server-generated export artifacts. Under the per-user
/// `.omnim` dir rather than `/tmp`, with a nanosecond suffix so concurrent
/// exports cannot collide on or predict a well-known path (symlink swaps).
fn export_artifacts_dir() -> Result<PathBuf, String> {
    let base = dirs::home_dir()
        .map(|p| p.join(".omnim").join("exports"))
        .ok_or_else(|| "cannot resolve home directory".to_string())?;
    std::fs::create_dir_all(&base).map_err(|e| format!("export directory unavailable: {}", e))?;
    Ok(base)
}

async fn export_catalog_handler() -> Result<Json<ExportCatalogResponse>, (StatusCode, String)> {
    let lib = LIBRARY.read().unwrap();
    let lib = lib.as_ref().unwrap();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let path = export_artifacts_dir().map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let path = path.join(format!(
        "omnimlib-{}-{}.omnimlib",
        ts.as_secs(),
        ts.subsec_nanos()
    ));
    lib.save_to_file(&path.to_string_lossy())
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let count = lib.catalog.len();
    Ok(Json(ExportCatalogResponse {
        path: path.to_string_lossy().into_owned(),
        component_count: count,
    }))
}

#[derive(Deserialize)]
struct ImportCatalogRequest {
    path: String,
}

#[derive(Serialize)]
struct ImportCatalogResponse {
    component_count: usize,
    names: Vec<String>,
}

async fn import_catalog_handler(
    State(state): State<SharedState>,
    Json(req): Json<ImportCatalogRequest>,
) -> Result<Json<ImportCatalogResponse>, (StatusCode, String)> {
    // UI-SEC-01: reads are confined to the import roots, so the handler cannot
    // be used as an arbitrary file-read primitive.
    let path = resolve_import_path(&state, &req.path, ".omnimlib")
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let imported = omnim_model::Library::load_from_file(&path.to_string_lossy())
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let mut library = LIBRARY.write().unwrap();
    let library = library.as_mut().unwrap();
    let mut names = Vec::new();
    for comp in imported.catalog.list() {
        names.push(comp.name.clone());
        library.catalog.insert(comp.clone());
    }
    let count = names.len();
    Ok(Json(ImportCatalogResponse {
        component_count: count,
        names,
    }))
}

// ============================================================
// Series REST API
// ============================================================

async fn list_series(
    State(state): State<SharedState>,
) -> Json<Vec<omnim_model::series_store::Series>> {
    let p = state.project.read().await;
    Json(p.series.list().into_iter().cloned().collect())
}

#[derive(Deserialize)]
struct CreateSeriesRequest {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    domain: String,
    #[serde(default)]
    standard_reference: String,
}

// 2026-10-28 Wave 1 Slice 4: read-only tree walks used to preserve the
// handlers' 404 semantics before a command is applied.

fn series_selector<'a>(
    series: &'a omnim_model::series_store::Series,
    selector_id: &str,
) -> Option<&'a omnim_model::series_store::Selector> {
    fn find<'a>(
        selector: &'a omnim_model::series_store::Selector,
        id: &str,
    ) -> Option<&'a omnim_model::series_store::Selector> {
        if selector.id == id {
            return Some(selector);
        }
        for answer in &selector.answers {
            if let omnim_model::series_store::AnswerOutcome::NextSelector(next) = &answer.outcome {
                if let Some(found) = find(next, id) {
                    return Some(found);
                }
            }
        }
        None
    }
    series
        .root_selector
        .as_ref()
        .and_then(|root| find(root, selector_id))
}

fn series_has_spec_component(
    series: &omnim_model::series_store::Series,
    component_def_id: &str,
) -> bool {
    fn walk(selector: &omnim_model::series_store::Selector, component_def_id: &str) -> bool {
        selector.answers.iter().any(|answer| match &answer.outcome {
            omnim_model::series_store::AnswerOutcome::Component(spec) => {
                spec.component_def_id == component_def_id
            }
            omnim_model::series_store::AnswerOutcome::NextSelector(next) => {
                walk(next, component_def_id)
            }
        })
    }
    series
        .root_selector
        .as_ref()
        .map(|root| walk(root, component_def_id))
        .unwrap_or(false)
}

fn series_has_param_constraint(
    series: &omnim_model::series_store::Series,
    component_def_id: &str,
    param_index: usize,
) -> bool {
    fn walk(
        selector: &omnim_model::series_store::Selector,
        component_def_id: &str,
        param_index: usize,
    ) -> Option<bool> {
        for answer in &selector.answers {
            match &answer.outcome {
                omnim_model::series_store::AnswerOutcome::Component(spec) => {
                    if spec.component_def_id == component_def_id {
                        return Some(param_index < spec.param_constraints.len());
                    }
                }
                omnim_model::series_store::AnswerOutcome::NextSelector(next) => {
                    if let Some(found) = walk(next, component_def_id, param_index) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }
    series
        .root_selector
        .as_ref()
        .and_then(|root| walk(root, component_def_id, param_index))
        .unwrap_or(false)
}

async fn create_series_handler(
    State(state): State<SharedState>,
    Json(req): Json<CreateSeriesRequest>,
) -> Result<Json<omnim_model::series_store::Series>, ApiError> {
    let op = c::operation::Op::CreateSeries(c::CreateSeriesOperation {
        name: req.name,
        description: req.description,
        domain: req.domain,
        standard_reference: req.standard_reference,
    });
    let result = mutation::apply(&state, c::Action::CreateSeries, vec![mutation::op(op)]).await?;
    let result = mutation::require_success(result)?;
    let id = result
        .created_ids
        .first()
        .cloned()
        .ok_or_else(|| ApiError::internal("series creation returned no id"))?;
    let p = state.project.read().await;
    let series = p
        .series
        .get(&id)
        .cloned()
        .ok_or_else(|| ApiError::internal("created series vanished"))?;
    Ok(Json(series))
}

async fn get_series(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<Json<omnim_model::series_store::Series>, StatusCode> {
    let p = state.project.read().await;
    p.series
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

#[derive(Deserialize)]
struct UpdateSeriesRequest {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    standard_reference: Option<String>,
    #[serde(default)]
    applicable_phases: Option<Vec<String>>,
    #[serde(default)]
    metadata: Option<HashMap<String, String>>,
}

async fn update_series_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateSeriesRequest>,
) -> Result<StatusCode, ApiError> {
    if state.project.read().await.series.get(&id).is_none() {
        return Err(ApiError::not_found(format!("series '{}' not found", id)));
    }
    let (replace_applicable_phases, applicable_phases) = match req.applicable_phases {
        Some(phases) => (true, phases),
        None => (false, Vec::new()),
    };
    let (replace_metadata, metadata) = match req.metadata {
        Some(metadata) => (true, metadata),
        None => (false, HashMap::new()),
    };
    let op = c::operation::Op::UpdateSeries(c::UpdateSeriesOperation {
        series_id: id,
        name: req.name,
        description: req.description,
        domain: req.domain,
        standard_reference: req.standard_reference,
        replace_applicable_phases,
        applicable_phases,
        replace_metadata,
        metadata,
    });
    let result = mutation::apply(&state, c::Action::UpdateSeries, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(StatusCode::OK)
}

async fn delete_series_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    if state.project.read().await.series.get(&id).is_none() {
        return Err(ApiError::not_found(format!("series '{}' not found", id)));
    }
    let op = c::operation::Op::DeleteSeries(c::DeleteSeriesOperation { series_id: id });
    let result = mutation::apply(&state, c::Action::DeleteSeries, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct AddSelectorRequest {
    selector_id: String,
    question: String,
}

async fn add_selector_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddSelectorRequest>,
) -> Result<StatusCode, ApiError> {
    if state.project.read().await.series.get(&id).is_none() {
        return Err(ApiError::not_found(format!("series '{}' not found", id)));
    }
    let op = c::operation::Op::AddSelector(c::AddSelectorOperation {
        series_id: id,
        selector_id: req.selector_id,
        question: req.question,
    });
    let result = mutation::apply(&state, c::Action::AddSelector, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
struct AddAnswerRequest {
    selector_id: String,
    answer_id: String,
    answer_value: String,
    #[serde(default)]
    is_numeric_range: bool,
    #[serde(default)]
    range_min: f64,
    #[serde(default)]
    range_max: f64,
}

async fn add_answer_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddAnswerRequest>,
) -> Result<StatusCode, ApiError> {
    let series_exists = {
        let p = state.project.read().await;
        match p.series.get(&id) {
            None => false,
            Some(series) => series_selector(series, &req.selector_id).is_some(),
        }
    };
    if !series_exists {
        return Err(ApiError::not_found(format!(
            "series '{}' or selector '{}' not found",
            id, req.selector_id
        )));
    }
    let op = c::operation::Op::AddAnswer(c::AddAnswerOperation {
        series_id: id,
        selector_id: req.selector_id,
        answer_id: req.answer_id,
        answer_value: req.answer_value,
        is_numeric_range: req.is_numeric_range,
        range_min: req.range_min,
        range_max: req.range_max,
    });
    let result = mutation::apply(&state, c::Action::AddAnswer, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
struct AddSpecComponentRequest {
    selector_id: String,
    answer_id: String,
    component_def_id: String,
    #[serde(default)]
    material: String,
    #[serde(default)]
    connection_type_code: String,
}

async fn add_spec_component_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddSpecComponentRequest>,
) -> Result<StatusCode, ApiError> {
    let series_exists = {
        let p = state.project.read().await;
        match p.series.get(&id) {
            None => false,
            Some(series) => series_selector(series, &req.selector_id)
                .map(|selector| selector.answers.iter().any(|a| a.id == req.answer_id))
                .unwrap_or(false),
        }
    };
    if !series_exists {
        return Err(ApiError::not_found(format!(
            "series '{}', selector '{}' or answer '{}' not found",
            id, req.selector_id, req.answer_id
        )));
    }
    let op = c::operation::Op::AddSpecComponent(c::AddSpecComponentOperation {
        series_id: id,
        selector_id: req.selector_id,
        answer_id: req.answer_id,
        component_def_id: req.component_def_id,
        material: req.material,
        connection_type_code: req.connection_type_code,
    });
    let result =
        mutation::apply(&state, c::Action::AddSpecComponent, vec![mutation::op(op)]).await?;
    mutation::require_success(result)?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
struct AddParamConstraintRequest {
    component_def_id: String,
    param_name: String,
    #[serde(default)]
    default_value: f64,
    #[serde(default)]
    min_value: f64,
    #[serde(default = "default_max_value")]
    max_value: f64,
    #[serde(default)]
    step: f64,
    #[serde(default)]
    fixed_value: String,
}

async fn add_param_constraint_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<AddParamConstraintRequest>,
) -> Result<StatusCode, ApiError> {
    let series_exists = {
        let p = state.project.read().await;
        match p.series.get(&id) {
            None => false,
            Some(series) => series_has_spec_component(series, &req.component_def_id),
        }
    };
    if !series_exists {
        return Err(ApiError::not_found(format!(
            "series '{}' or spec component '{}' not found",
            id, req.component_def_id
        )));
    }
    let op = c::operation::Op::AddParamConstraint(c::AddParamConstraintOperation {
        series_id: id,
        component_def_id: req.component_def_id,
        param_name: req.param_name,
        default_value: req.default_value,
        min_value: req.min_value,
        max_value: req.max_value,
        step: req.step,
        fixed_value: req.fixed_value,
    });
    let result = mutation::apply(
        &state,
        c::Action::AddParamConstraint,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
struct UpdateParamConstraintRequest {
    component_def_id: String,
    #[serde(default)]
    param_name: Option<String>,
    #[serde(default)]
    default_value: Option<f64>,
    #[serde(default)]
    min_value: Option<f64>,
    #[serde(default)]
    max_value: Option<f64>,
    #[serde(default)]
    step: Option<f64>,
    #[serde(default)]
    fixed_value: Option<String>,
}

async fn update_param_constraint_handler(
    State(state): State<SharedState>,
    Path((id, idx)): Path<(String, usize)>,
    Json(req): Json<UpdateParamConstraintRequest>,
) -> Result<StatusCode, ApiError> {
    let series_exists = {
        let p = state.project.read().await;
        match p.series.get(&id) {
            None => false,
            Some(series) => series_has_param_constraint(series, &req.component_def_id, idx),
        }
    };
    if !series_exists {
        return Err(ApiError::not_found(format!(
            "series '{}' or param constraint {} for '{}' not found",
            id, idx, req.component_def_id
        )));
    }
    let op = c::operation::Op::UpdateParamConstraint(c::UpdateParamConstraintOperation {
        series_id: id,
        component_def_id: req.component_def_id,
        param_index: idx as u32,
        param_name: req.param_name,
        default_value: req.default_value,
        min_value: req.min_value,
        max_value: req.max_value,
        step: req.step,
        fixed_value: req.fixed_value,
    });
    let result = mutation::apply(
        &state,
        c::Action::UpdateParamConstraint,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(StatusCode::OK)
}

#[derive(Deserialize)]
struct DeleteParamConstraintRequest {
    component_def_id: String,
}

async fn delete_param_constraint_handler(
    State(state): State<SharedState>,
    Path((id, idx)): Path<(String, usize)>,
    Json(req): Json<DeleteParamConstraintRequest>,
) -> Result<StatusCode, ApiError> {
    let series_exists = {
        let p = state.project.read().await;
        match p.series.get(&id) {
            None => false,
            Some(series) => series_has_param_constraint(series, &req.component_def_id, idx),
        }
    };
    if !series_exists {
        return Err(ApiError::not_found(format!(
            "series '{}' or param constraint {} for '{}' not found",
            id, idx, req.component_def_id
        )));
    }
    let op = c::operation::Op::DeleteParamConstraint(c::DeleteParamConstraintOperation {
        series_id: id,
        component_def_id: req.component_def_id,
        param_index: idx as u32,
    });
    let result = mutation::apply(
        &state,
        c::Action::DeleteParamConstraint,
        vec![mutation::op(op)],
    )
    .await?;
    mutation::require_success(result)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SelectRequest {
    answers: Vec<String>,
}

#[derive(Serialize)]
struct SelectResponse {
    component_def_id: String,
    selector_path: Vec<String>,
    spec_component: omnim_model::series_store::SpecComponent,
}

async fn select_from_series(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<SelectRequest>,
) -> Result<Json<SelectResponse>, (StatusCode, String)> {
    let p = state.project.read().await;
    let series = p
        .series
        .get(&id)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("series '{}' not found", id)))?;
    let answer_refs: Vec<&str> = req.answers.iter().map(|s| s.as_str()).collect();
    match omnim_model::series_store::SelectionEngine::select(series, &answer_refs) {
        Ok(result) => Ok(Json(SelectResponse {
            component_def_id: result.component_def_id,
            selector_path: result.selector_path,
            spec_component: result.spec_component,
        })),
        Err(e) => Err((StatusCode::BAD_REQUEST, e)),
    }
}

#[derive(Deserialize)]
pub struct LoadSeriesRequest {
    pub path: String,
    #[serde(default = "default_load_source")]
    pub source: String,
}

fn default_load_source() -> String {
    "standalone".to_string()
}

#[derive(Serialize)]
pub struct LoadSeriesResponse {
    pub loaded_count: usize,
    pub series_names: Vec<String>,
}

#[derive(Serialize)]
struct SaveSeriesResponse {
    path: String,
    saved_count: usize,
}

async fn save_series_handler(
    State(state): State<SharedState>,
) -> Result<Json<SaveSeriesResponse>, (StatusCode, String)> {
    let p = state.project.read().await;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let dir = export_artifacts_dir().map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let path = dir.join(format!(
        "omnimseries-{}-{}.omnimseries",
        ts.as_secs(),
        ts.subsec_nanos()
    ));
    let store = p.series.clone();
    store
        .save_to_file(&path.to_string_lossy())
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let count = store.len();
    Ok(Json(SaveSeriesResponse {
        path: path.to_string_lossy().into_owned(),
        saved_count: count,
    }))
}

/// Load series from an external `.omnimseries` file.
async fn load_series_handler(
    State(state): State<SharedState>,
    Json(req): Json<LoadSeriesRequest>,
) -> Result<Json<LoadSeriesResponse>, (StatusCode, String)> {
    // UI-SEC-02: the same import-root confinement as catalog imports.
    let path = resolve_import_path(&state, &req.path, ".omnimseries")
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let op = mutation::op(c::operation::Op::LoadSeries(c::LoadSeriesOperation {
        path: path.to_string_lossy().into_owned(),
        source: req.source.clone(),
    }));
    let result = mutation::apply(&state, c::Action::LoadSeries, vec![op])
        .await
        .map_err(|e| (e.status, e.message))?;
    if !result.success {
        return Err((StatusCode::BAD_REQUEST, result.message));
    }

    let p = state.project.read().await;
    let names: Vec<String> = result
        .created_ids
        .iter()
        .filter_map(|id| p.series.get(id).map(|s| s.name.clone()))
        .collect();
    Ok(Json(LoadSeriesResponse {
        loaded_count: names.len(),
        series_names: names,
    }))
}

#[derive(Deserialize)]
pub struct InstantiateRequest {
    pub component_def_id: String,
    pub instance_name: String,
    #[serde(default)]
    pub params: HashMap<String, f64>,
    pub position: Option<c::Point3D>,
    /// Rotation around Z axis (radians), applied about the position point.
    #[serde(default)]
    pub rotation_z: f64,
    /// Optional local rotation quaternion applied before the position
    /// translation. Linear components (beam/pipe/duct) extrude along local +Z;
    /// the UI uses this to lay the length axis along the picked segment.
    #[serde(default)]
    pub rotation: Option<c::Rotation>,
    #[serde(default)]
    pub skip_series_gate: bool,
}

#[derive(Serialize)]
pub struct InstantiateResponse {
    pub component_id: String,
    pub object_type: String,
    pub name: String,
}

/// Instantiate a catalog component into the project.
async fn instantiate_from_catalog(
    State(state): State<SharedState>,
    Json(req): Json<InstantiateRequest>,
) -> Result<Json<InstantiateResponse>, (StatusCode, String)> {
    let op = mutation::op(c::operation::Op::InstantiateCatalog(
        c::InstantiateCatalogOperation {
            component_def_id: req.component_def_id.clone(),
            instance_name: req.instance_name.clone(),
            params: req.params.clone(),
            position: req.position.clone(),
            rotation_z: req.rotation_z,
            skip_series_gate: req.skip_series_gate,
            rotation: req.rotation.clone(),
        },
    ));
    let result = mutation::apply(&state, c::Action::InstantiateCatalog, vec![op])
        .await
        .map_err(|e| (e.status, e.message))?;
    if !result.success {
        return Err((StatusCode::BAD_REQUEST, result.message));
    }
    let component_id = result.created_ids.first().cloned().ok_or_else(|| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "instantiate returned no id".into(),
        )
    })?;

    let p = state.project.read().await;
    let obj = p.objects.get(&component_id).ok_or_else(|| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "created component not found".into(),
        )
    })?;

    Ok(Json(InstantiateResponse {
        component_id: obj.id.clone(),
        object_type: format!(
            "{:?}",
            c::ObjectType::try_from(obj.object_type).unwrap_or(c::ObjectType::Unspecified)
        ),
        name: obj.name.clone(),
    }))
}

#[derive(Deserialize)]
pub struct AssemblyPartRequest {
    pub name: String,
    /// Catalog part: id of a ComponentDef. When absent, a primitive part is
    /// created from `shape` + `p1..p3`.
    #[serde(default)]
    pub component_def_id: Option<String>,
    #[serde(default)]
    pub shape: Option<String>,
    #[serde(default)]
    pub params: HashMap<String, f64>,
    /// Metres.
    pub position: Option<c::Point3D>,
    /// Radians about the position point.
    #[serde(default)]
    pub rotation_z: f64,
    #[serde(default)]
    pub p1: f64,
    #[serde(default)]
    pub p2: f64,
    #[serde(default)]
    pub p3: f64,
}

#[derive(Deserialize)]
pub struct CreateAssemblyRequest {
    pub name: String,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub skip_series_gate: bool,
    pub parts: Vec<AssemblyPartRequest>,
}

#[derive(Serialize)]
pub struct AssemblyPartResponse {
    pub id: String,
    pub name: String,
    /// "component" (catalog_ref) or "part" (primitive).
    pub kind: String,
}

#[derive(Serialize)]
pub struct CreateAssemblyResponse {
    pub assembly_id: String,
    pub name: String,
    pub parts: Vec<AssemblyPartResponse>,
    pub part_count: usize,
}

/// POST /api/assemblies — create an Assembly container with Component/Part
/// children in one undoable transaction (docs/specification/ASSEMBLY.md).
async fn create_assembly_handler(
    State(state): State<SharedState>,
    Json(req): Json<CreateAssemblyRequest>,
) -> Result<Json<CreateAssemblyResponse>, (StatusCode, String)> {
    if req.name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "assembly name is required".into()));
    }
    if req.parts.is_empty() || req.parts.len() > 64 {
        return Err((
            StatusCode::BAD_REQUEST,
            "assembly requires 1..=64 parts".into(),
        ));
    }
    let parts: Vec<c::AssemblyPart> = req
        .parts
        .iter()
        .map(|part| {
            let source = match &part.component_def_id {
                Some(def_id) => Some(c::assembly_part::Source::Component(c::ComponentPart {
                    component_def_id: def_id.clone(),
                    params: part.params.clone(),
                    position: part.position.clone(),
                    rotation_z: part.rotation_z,
                })),
                None => Some(c::assembly_part::Source::Primitive(c::PrimitivePart {
                    shape: part.shape.clone().unwrap_or_default(),
                    p1: part.p1,
                    p2: part.p2,
                    p3: part.p3,
                    position: part.position.clone(),
                    rotation_z: part.rotation_z,
                })),
            };
            c::AssemblyPart {
                name: part.name.clone(),
                source,
            }
        })
        .collect();
    let op = mutation::op(c::operation::Op::CreateAssembly(
        c::CreateAssemblyOperation {
            name: req.name.clone(),
            parent_id: req.parent_id.clone().unwrap_or_default(),
            skip_series_gate: req.skip_series_gate,
            parts,
        },
    ));
    let result = mutation::apply(&state, c::Action::AssemblyCreate, vec![op])
        .await
        .map_err(|e| (e.status, e.message))?;
    if !result.success {
        return Err((StatusCode::BAD_REQUEST, result.message));
    }
    let created = result.created_ids;
    let assembly_id = created.first().cloned().ok_or_else(|| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "assembly id missing".into(),
        )
    })?;
    let p = state.project.read().await;
    let parts = p
        .objects
        .children_of(&assembly_id)
        .into_iter()
        .map(|obj| AssemblyPartResponse {
            id: obj.id.clone(),
            name: obj.name.clone(),
            kind: if obj.catalog_ref.is_some() {
                "component".into()
            } else {
                "part".into()
            },
        })
        .collect();
    Ok(Json(CreateAssemblyResponse {
        assembly_id,
        name: req.name,
        parts,
        part_count: created.len().saturating_sub(1),
    }))
}

#[derive(Deserialize)]
pub struct PreviewRequest {
    pub component_def_id: String,
    #[serde(default)]
    pub params: HashMap<String, f64>,
}

/// Preview a catalog component by creating a temporary instance and returning its mesh.
async fn preview_catalog_component(
    State(_state): State<SharedState>,
    Json(req): Json<PreviewRequest>,
) -> Result<Json<c::MeshGeometry>, (StatusCode, String)> {
    // Preview runs on a throwaway project: no write lock, no temporary object in
    // the live project, and no transient state visible to concurrent readers.
    let mut preview_project = Project::new("preview");
    let preview_name = format!("__preview_{}", req.component_def_id);
    let component_id = preview_project
        .instantiate_catalog_component_skip_gate(
            &req.component_def_id,
            &preview_name,
            &req.params,
            None,
            0.0,
        )
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    let obj = preview_project.objects.get(&component_id).ok_or_else(|| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "preview component not found".into(),
        )
    })?;

    let mesh = obj
        .geometry
        .as_ref()
        .and_then(|g| g.representation.as_ref())
        .and_then(|rep| {
            if let c::geometry::Representation::Mesh(m) = rep {
                Some(m.clone())
            } else {
                None
            }
        })
        .unwrap_or(c::MeshGeometry {
            vertices: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            faces: Vec::new(),
        });

    // Catalog geometry is millimetres; scale to metres for the preview scene.
    Ok(Json(omnim_model::geometry::scale_mesh(&mesh, 0.001)))
}

#[cfg(test)]
mod diagnostics_tests {
    /// UI-FBK-10: `ROUTE_TABLE` must mirror `build_router` — scan this file.
    #[test]
    fn route_table_matches_router() {
        let src = include_str!("lib.rs");
        let mut declared: Vec<String> = Vec::new();
        let mut rest = src;
        while let Some(i) = rest.find(".route(") {
            let tail = rest[i + 7..].trim_start();
            if let Some(stripped) = tail.strip_prefix('"') {
                if let Some(end) = stripped.find('"') {
                    let path = &stripped[..end];
                    if path.starts_with("/api/") {
                        declared.push(path.to_string());
                    }
                }
            }
            rest = &rest[i + 7..];
        }
        declared.sort_unstable();
        declared.dedup();
        let mut table: Vec<String> = super::ROUTE_TABLE.iter().map(|s| s.to_string()).collect();
        table.sort_unstable();
        table.dedup();
        assert_eq!(table, declared, "ROUTE_TABLE must mirror build_router");
    }

    #[test]
    fn routes_hash_is_stable() {
        let hash = super::routes_hash();
        assert_eq!(hash.len(), 16);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
