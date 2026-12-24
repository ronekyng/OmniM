//! SECURITY_PRIVACY §3 (UI-SEC-02): role capability gate. Viewer can read but
//! not mutate; modeler can model/save but not edit catalog/series, project
//! settings or read diagnostics; admin has every capability. 403 carries
//! OMNI-AUTH-0001.

use std::sync::Arc;

use omnim_model::Project;
use omnim_server::{create_router_with_role, Role, SharedProject};
use tokio::sync::RwLock;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("omnim-test-role-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

async fn test_server(dir: &std::path::Path, role: Role) -> u16 {
    let project: SharedProject = Arc::new(RwLock::new(Project::new("Role Fixture")));
    let save_path = dir.join("project.omnim");
    let router = create_router_with_role(
        project,
        Some(save_path.to_string_lossy().into_owned()),
        role,
    );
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

async fn get(port: u16, path: &str) -> (u16, String) {
    let resp = reqwest::Client::new()
        .get(url(port, path))
        .send()
        .await
        .unwrap();
    (resp.status().as_u16(), resp.text().await.unwrap())
}

async fn request(port: u16, method: &str, path: &str, body: serde_json::Value) -> (u16, String) {
    let client = reqwest::Client::new();
    let req = match method {
        "PUT" => client.put(url(port, path)),
        "POST" => client.post(url(port, path)),
        _ => panic!("unsupported method"),
    };
    let resp = req.json(&body).send().await.unwrap();
    (resp.status().as_u16(), resp.text().await.unwrap())
}

#[tokio::test]
async fn viewer_reads_but_cannot_mutate() {
    let dir = temp_dir("viewer");
    let port = test_server(&dir, Role::Viewer).await;

    let (status, system) = get(port, "/api/system").await;
    assert_eq!(status, 200);
    assert!(system.contains("\"role\":\"viewer\""), "system: {system}");
    assert_eq!(get(port, "/api/objects").await.0, 200);

    for (method, path, body) in [
        (
            "POST",
            "/api/project/new",
            serde_json::json!({ "name": "Blocked" }),
        ),
        (
            "POST",
            "/api/objects",
            serde_json::json!({ "object_type": "storey", "name": "Blocked" }),
        ),
        ("POST", "/api/project/save", serde_json::json!({})),
        ("POST", "/api/undo", serde_json::json!({})),
    ] {
        let (status, text) = request(port, method, path, body).await;
        assert_eq!(
            status, 403,
            "{method} {path} should be forbidden for viewer: {text}"
        );
        assert!(text.contains("OMNI-AUTH-0001"), "body: {text}");
    }
    // Read-only POST analysis endpoints stay available to viewers.
    let (status, _) = request(port, "POST", "/api/earthwork", serde_json::json!({})).await;
    assert_ne!(status, 403, "earthwork is a read/analysis query");
}

#[tokio::test]
async fn modeler_models_but_admin_only_areas_are_forbidden() {
    let dir = temp_dir("modeler");
    let port = test_server(&dir, Role::Modeler).await;

    let (status, body) = request(
        port,
        "POST",
        "/api/project/new",
        serde_json::json!({ "name": "Modeler Project" }),
    )
    .await;
    assert_eq!(status, 200, "modeler new failed: {body}");
    let (status, body) = request(
        port,
        "POST",
        "/api/objects",
        serde_json::json!({ "object_type": "storey", "name": "Level 1" }),
    )
    .await;
    assert_eq!(status, 200, "modeler create failed: {body}");

    for (method, path, body) in [
        (
            "PUT",
            "/api/project/meta",
            serde_json::json!({ "description": "x" }),
        ),
        (
            "POST",
            "/api/catalog",
            serde_json::json!({ "name": "C", "category": "beam" }),
        ),
        ("POST", "/api/series", serde_json::json!({ "name": "S" })),
        (
            "POST",
            "/api/series/save",
            serde_json::json!({ "path": "x.omnimseries" }),
        ),
        ("POST", "/api/catalog/import", serde_json::json!({})),
    ] {
        let (status, text) = request(port, method, path, body).await;
        assert_eq!(status, 403, "{method} {path} should be admin-only: {text}");
        assert!(text.contains("OMNI-AUTH-0001"), "body: {text}");
    }
    let (status, _) = get(port, "/api/diagnostics").await;
    assert_eq!(status, 403, "diagnostics is admin-only");
    // Modeler may instantiate from the catalog (create project content).
    let (status, _) = request(
        port,
        "POST",
        "/api/catalog/instantiate",
        serde_json::json!({}),
    )
    .await;
    assert_ne!(status, 403, "catalog instantiate is a modeler action");
}

#[tokio::test]
async fn admin_has_every_capability() {
    let dir = temp_dir("admin");
    let port = test_server(&dir, Role::Admin).await;
    let (status, system) = get(port, "/api/system").await;
    assert_eq!(status, 200);
    assert!(system.contains("\"role\":\"admin\""), "system: {system}");

    let (status, body) = request(
        port,
        "POST",
        "/api/project/new",
        serde_json::json!({ "name": "Admin Project" }),
    )
    .await;
    assert_eq!(status, 200, "admin new failed: {body}");
    let (status, body) = request(
        port,
        "PUT",
        "/api/project/meta",
        serde_json::json!({ "description": "edited" }),
    )
    .await;
    assert_eq!(status, 200, "admin meta failed: {body}");
    assert_eq!(get(port, "/api/diagnostics").await.0, 200);
    let (status, _) = request(port, "POST", "/api/series/save", serde_json::json!({})).await;
    assert_ne!(status, 403, "admin may reach series save validation");
}
