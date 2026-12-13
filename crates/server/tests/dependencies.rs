//! DATA_INTEGRITY §2.4 (UI-DAT-09): the dependency report compares catalog
//! references held by objects against what the server can resolve, and checks
//! that standalone external series files still exist. It must be informational
//! (never block opening) and disappear once the dependencies are restored.

use std::sync::Arc;

use omnim_model::catalog::CatalogRef;
use omnim_model::series_store::Series;
use omnim_model::{Library, OmniObject, Project, LIBRARY};
use omnim_server::{create_router, SharedProject};
use tokio::sync::RwLock;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("omnim-test-deps-{}-{}", tag, std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn ensure_library() {
    let mut lib = LIBRARY.write().unwrap();
    if lib.is_none() {
        *lib = Some(Library::seeded());
    }
}

async fn test_server(dir: &std::path::Path, project: Project) -> u16 {
    let project: SharedProject = Arc::new(RwLock::new(project));
    let save_path = dir.join("project.omnim");
    let router = create_router(project, Some(save_path.to_string_lossy().into_owned()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    port
}

fn url(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{}{}", port, path)
}

async fn get(port: u16, path: &str) -> (u16, serde_json::Value) {
    let resp = reqwest::Client::new()
        .get(url(port, path))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(serde_json::Value::Null),
    )
}

async fn post(port: u16, path: &str, body: serde_json::Value) -> (u16, serde_json::Value) {
    let resp = reqwest::Client::new()
        .post(url(port, path))
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(serde_json::Value::Null),
    )
}

fn project_with_refs(series_id: &str, component_def_id: &str) -> Project {
    let mut project = Project::new("Dependency Fixture");
    let mut obj = OmniObject::new(omnim_core::ObjectType::Beam, "Beam-1");
    // A catalog reference whose series and definition are both absent.
    obj.catalog_ref = Some(CatalogRef {
        component_def_id: component_def_id.to_string(),
        series_id: series_id.to_string(),
        ..CatalogRef::default()
    });
    project.objects.insert(obj);
    project.external_series_refs.push(omnim_model::SeriesRef {
        id: series_id.to_string(),
        name: "Missing Standard".into(),
        source: "standalone".into(),
        path: Some("missing-standard.omnimseries".into()),
    });
    project
}

#[tokio::test]
async fn unresolved_series_and_definitions_are_reported() {
    ensure_library();
    let dir = temp_dir("unresolved");
    let project = project_with_refs("missing-series-id", "missing-definition-id");
    let port = test_server(&dir, project).await;

    let (status, report) = get(port, "/api/project/dependencies").await;
    assert_eq!(status, 200);
    assert_eq!(report["ok"], false);
    assert_eq!(report["missing_series"].as_array().unwrap().len(), 1);
    assert_eq!(report["missing_series"][0]["id"], "missing-series-id");
    assert_eq!(report["missing_series"][0]["name"], "Missing Standard");
    assert_eq!(report["missing_series"][0]["affected_objects"], 1);
    assert_eq!(
        report["missing_component_defs"].as_array().unwrap().len(),
        1
    );
    assert_eq!(
        report["missing_component_defs"][0]["id"],
        "missing-definition-id"
    );
    assert_eq!(
        report["missing_external_files"].as_array().unwrap().len(),
        1
    );
    assert_eq!(
        report["missing_external_files"][0]["series_id"],
        "missing-series-id"
    );
    assert_eq!(report["affected_objects"], 1);
}

#[tokio::test]
async fn locating_the_series_file_clears_the_report_and_retargets_the_ref() {
    ensure_library();
    let dir = temp_dir("relink");
    let project = project_with_refs("missing-series-id", "missing-definition-id");
    let port = test_server(&dir, project).await;

    // Write a standalone series file into the project root and "Locate…" it.
    let series_path = dir.join("standard.omnimseries");
    let mut store = omnim_model::series_store::SeriesStore::new();
    let mut series = Series::new("Recovered Standard");
    series.id = "missing-series-id".into();
    store.insert(series);
    store.save_to_file(series_path.to_str().unwrap()).unwrap();

    let (status, loaded) = post(
        port,
        "/api/series/load",
        serde_json::json!({
            "path": series_path.to_string_lossy(),
            "source": "standalone",
        }),
    )
    .await;
    assert_eq!(status, 200, "series load failed: {loaded}");
    assert_eq!(loaded["loaded_count"], 1);

    let (status, report) = get(port, "/api/project/dependencies").await;
    assert_eq!(status, 200);
    // The series and its external file now resolve; the catalog definition is
    // still missing (and remains a separate warning).
    assert_eq!(report["missing_series"].as_array().unwrap().len(), 0);
    assert_eq!(
        report["missing_external_files"].as_array().unwrap().len(),
        0
    );
    assert_eq!(
        report["missing_component_defs"].as_array().unwrap().len(),
        1
    );
    assert_eq!(report["ok"], false);

    // The ref was retargeted so a reopen reads the new path.
    let project = get(port, "/api/project").await.1;
    let refs = project["external_series_refs"].as_array().unwrap();
    assert_eq!(refs[0]["path"], series_path.to_string_lossy().as_ref());
}

#[tokio::test]
async fn a_fully_resolved_project_is_silent() {
    ensure_library();
    let dir = temp_dir("resolved");
    let mut project = Project::new("Resolved");
    project.objects.insert(OmniObject::new(
        omnim_core::ObjectType::BuildingStorey,
        "Level 1",
    ));
    let port = test_server(&dir, project).await;

    let (status, report) = get(port, "/api/project/dependencies").await;
    assert_eq!(status, 200);
    assert_eq!(report["ok"], true);
    assert_eq!(report["missing_series"].as_array().unwrap().len(), 0);
    assert_eq!(
        report["missing_component_defs"].as_array().unwrap().len(),
        0
    );
    assert_eq!(
        report["missing_external_files"].as_array().unwrap().len(),
        0
    );
    assert_eq!(report["affected_objects"], 0);
}
