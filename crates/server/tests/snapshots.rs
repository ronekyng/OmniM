//! DATA_INTEGRITY §7 (UI-DAT-10): named snapshots for destructive operations.
//! Replace imports and >20-object property batches take a snapshot stored in
//! `<project dir>/.omnim.snapshots/`; restoring one replaces the session and is
//! undoable for the rest of the session.

use std::sync::Arc;

use omnim_model::{OmniObject, Project};
use omnim_server::{create_router, SharedProject};
use tokio::sync::RwLock;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omnim-test-snapshots-{}-{}",
        tag,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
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

fn project_with_objects(count: usize) -> (Project, Vec<String>) {
    let mut project = Project::new("Snapshot Fixture");
    let mut ids = Vec::new();
    for n in 0..count {
        let obj = OmniObject::new(omnim_core::ObjectType::Beam, format!("Beam-{n}"));
        ids.push(obj.id.clone());
        project.objects.insert(obj);
    }
    project.objects.rebuild_children();
    (project, ids)
}

#[tokio::test]
async fn replace_import_takes_a_named_snapshot() {
    let dir = temp_dir("replace");
    let (project, _) = project_with_objects(2);
    let port = test_server(&dir, project).await;

    let resp = reqwest::Client::new()
        .post(url(port, "/api/import/ifc?mode=replace"))
        .body(include_str!("../../../fixtures/ifc/simple.ifc"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);

    let (status, snapshots) = get(port, "/api/project/snapshots").await;
    assert_eq!(status, 200);
    let list = snapshots.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["label"], "Replace import");
    assert_eq!(list[0]["command_id"], "IFC_REPLACE");
    assert_eq!(list[0]["object_count"], 2);
    let id = list[0]["id"].as_str().unwrap();
    // Stored next to the project file.
    assert!(dir
        .join(".omnim.snapshots")
        .join(format!("{id}.json"))
        .exists());
}

#[tokio::test]
async fn restoring_a_snapshot_replaces_the_session_and_is_undoable() {
    let dir = temp_dir("restore");
    let (project, ids) = project_with_objects(1);
    let port = test_server(&dir, project).await;

    // A replace import snapshots the 1-object pre-import state.
    let resp = reqwest::Client::new()
        .post(url(port, "/api/import/ifc?mode=replace"))
        .body(include_str!("../../../fixtures/ifc/test_building.ifc"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    let imported_count = get(port, "/api/objects").await.1.as_array().unwrap().len();
    assert!(imported_count > 1);

    let snapshots = get(port, "/api/project/snapshots").await.1;
    let id = snapshots[0]["id"].as_str().unwrap().to_string();

    let (status, restored) = post(
        port,
        &format!("/api/project/snapshots/{id}/restore"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, 200, "restore failed: {restored}");
    let objects = get(port, "/api/objects").await.1;
    let objects = objects.as_array().unwrap();
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0]["id"], ids[0]);

    // The restore itself is one undo step.
    let (status, _) = post(port, "/api/undo", serde_json::json!({})).await;
    assert_eq!(status, 200);
    let objects = get(port, "/api/objects").await.1;
    assert_eq!(objects.as_array().unwrap().len(), imported_count);
}

#[tokio::test]
async fn batches_over_twenty_objects_snapshot_but_small_ones_do_not() {
    let dir = temp_dir("batch-big");
    let (project, ids) = project_with_objects(21);
    let port = test_server(&dir, project).await;

    let (status, body) = post(
        port,
        "/api/objects/properties/batch",
        serde_json::json!({ "ids": ids, "properties": { "rating": "A" } }),
    )
    .await;
    assert_eq!(status, 200, "batch failed: {body}");
    assert_eq!(body["updated"], 21);

    let snapshots = get(port, "/api/project/snapshots").await.1;
    let list = snapshots.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["label"], "Batch property update");
    assert_eq!(list[0]["command_id"], "BATCH_SET_PROPERTY");
    assert_eq!(list[0]["object_count"], 21);

    // One undo removes the whole batch.
    let (status, _) = post(port, "/api/undo", serde_json::json!({})).await;
    assert_eq!(status, 200);
    let first = get(port, &format!("/api/objects/{}", ids[0])).await.1;
    assert!(
        first["properties"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["name"] != "rating"),
        "undo should remove the batch property"
    );

    // Five objects stay below the snapshot threshold.
    let dir = temp_dir("batch-small");
    let (project, ids) = project_with_objects(5);
    let port = test_server(&dir, project).await;
    let (status, _) = post(
        port,
        "/api/objects/properties/batch",
        serde_json::json!({ "ids": ids, "properties": { "rating": "B" } }),
    )
    .await;
    assert_eq!(status, 200);
    let snapshots = get(port, "/api/project/snapshots").await.1;
    assert_eq!(snapshots.as_array().unwrap().len(), 0);
}
