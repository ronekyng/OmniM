//! Phase 8-2 (ROADMAP civil): terrain TIN, elevation query, grid earthwork and
//! full-alignment bridge/tunnel generation.

use std::sync::Arc;
use std::sync::Once;

use omnim_model::Project;
use omnim_server::{create_router, SharedProject};
use tokio::sync::RwLock;

fn init_library() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        *omnim_model::LIBRARY.write().unwrap() = Some(omnim_model::Library::seeded());
    });
}

async fn test_server() -> (u16, SharedProject) {
    init_library();
    let project: SharedProject = Arc::new(RwLock::new(Project::new("Civil Test")));
    let router = create_router(project.clone(), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    (port, project)
}

fn url(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{}{}", port, path)
}

async fn post(port: u16, body: serde_json::Value) -> (u16, serde_json::Value) {
    let client = reqwest::Client::new();
    let resp = client
        .post(url(port, "/api/genrule"))
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text)),
    )
}

fn prop(obj: &serde_json::Value, name: &str) -> Option<String> {
    obj["properties"]
        .as_array()?
        .iter()
        .find(|p| p["name"] == name)
        .and_then(|p| p["value"]["value_type"]["StringValue"].as_str())
        .map(|s| s.to_string())
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("omnim-test-civil-{}-{}", tag, std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Survey points on a 10×10 m pad: corners z=1, a raised hill at the centre
/// (z=3), and two lateral mids at 2.
fn pad_points(hill: bool) -> Vec<[f64; 3]> {
    let mut pts = vec![
        [0.0, 0.0, 1.0],
        [10.0, 0.0, 1.0],
        [10.0, 10.0, 1.0],
        [0.0, 10.0, 1.0],
        [5.0, 0.0, 2.0],
        [10.0, 5.0, 2.0],
        [5.0, 10.0, 2.0],
        [0.0, 5.0, 2.0],
    ];
    if hill {
        pts.push([5.0, 5.0, 3.0]);
    }
    pts
}

#[tokio::test]
async fn terrain_fitting_stores_tin_and_answers_elevation() {
    let (port, _) = test_server().await;
    let (status, terrain) = post(
        port,
        serde_json::json!({
            "genrule": "terrain",
            "name": "Pad-1",
            "points": pad_points(true)
        }),
    )
    .await;
    assert_eq!(status, 200, "{}", terrain);
    assert_eq!(terrain["object_type"], 210, "{}", terrain);
    let id = terrain["id"].as_str().unwrap().to_string();

    // Fast elevation lookup: centre is a vertex → z = 3.
    let client = reqwest::Client::new();
    let at = client
        .get(url(port, "/api/terrain/{id}/elevation"))
        .query(&[("id", "x"), ("y", "5")])
        .send()
        .await;
    let _ = at;
    let resp = client
        .get(url(port, &format!("/api/terrain/{}/elevation", id)))
        .query(&[("x", "5"), ("y", "5")])
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    let z = resp.json::<serde_json::Value>().await.unwrap();
    assert_eq!(z["elevation"], 3.0, "{}", z);

    // Outside the hull → 404.
    let outside = client
        .get(url(port, &format!("/api/terrain/{}/elevation", id)))
        .query(&[("x", "20"), ("y", "20")])
        .send()
        .await
        .unwrap();
    assert_eq!(outside.status().as_u16(), 404);
}

#[tokio::test]
async fn earthwork_balances_cut_fill_on_the_grid() {
    let (port, _) = test_server().await;
    // Design level 2.0 on the hill pad: the hill (z=3) becomes cut.
    let client = reqwest::Client::new();
    let resp = client
        .post(url(port, "/api/earthwork"))
        .json(&serde_json::json!({
            "cell": 1.0,
            "design_z": 2.0,
            "points": pad_points(true)
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    let bal = resp.json::<serde_json::Value>().await.unwrap();
    // The hill cell(s) reaching 3.0 contribute cut; corners at 1.0 fill.
    let cut = bal["cut_volume_m3"].as_f64().unwrap();
    let fill = bal["fill_volume_m3"].as_f64().unwrap();
    assert!(cut > 0.0, "{}", bal);
    assert!(fill > 0.0, "{}", bal);
    let net = bal["net_volume_m3"].as_f64().unwrap();
    assert!((net - (cut - fill)).abs() < 1e-6);

    // Grid dimensions + coverage sanity.
    assert_eq!(bal["grid_cols"].as_u64().unwrap(), 10);
    assert_eq!(bal["grid_rows"].as_u64().unwrap(), 10);
    assert!(bal["outside_cells"].as_u64().unwrap() + bal["sampled_cells"].as_u64().unwrap() == 100);

    // Validation: bad cell / no input.
    let bad = client
        .post(url(port, "/api/earthwork"))
        .json(&serde_json::json!({ "cell": 0.0, "design_z": 0.0, "points": pad_points(false) }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status().as_u16(), 400);
    let none = client
        .post(url(port, "/api/earthwork"))
        .json(&serde_json::json!({ "cell": 1.0, "design_z": 0.0 }))
        .send()
        .await
        .unwrap();
    assert_eq!(none.status().as_u16(), 400);
}

#[tokio::test]
async fn bridge_and_tunnel_follow_the_full_alignment() {
    let (port, _) = test_server().await;

    // Bridge deck along a polyline (previously: only the first→last segment).
    let (status, bridge) = post(
        port,
        serde_json::json!({
            "genrule": "bridge",
            "name": "BR-2",
            "width": 2.0,
            "thickness": 0.3,
            "path": { "points": [[0.0, 0.0, 5.0], [4.0, 0.0, 5.0], [4.0, 6.0, 5.0]] }
        }),
    )
    .await;
    assert_eq!(status, 200, "{}", bridge);
    assert_eq!(bridge["object_type"], 201, "{}", bridge);
    assert!(bridge["geometry"]["bbox"]["min"].is_object(), "{}", bridge);

    // Tunnel tube along the same plotted polyline.
    let (status, tunnel) = post(
        port,
        serde_json::json!({
            "genrule": "tunnel",
            "name": "TN-1",
            "radius": 1.2,
            "path": { "points": [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [5.0, 5.0, 0.0]] }
        }),
    )
    .await;
    assert_eq!(status, 200, "{}", tunnel);
    assert_eq!(tunnel["object_type"], 202, "{}", tunnel);

    // Domain: invalid alignment shape is 400.
    let (status, _) = post(
        port,
        serde_json::json!({
            "genrule": "tunnel",
            "name": "bad",
            "radius": -1.0
        }),
    )
    .await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn terrain_contours_create_contour_lines_with_undo_redo() {
    let (port, project) = test_server().await;
    let (status, terrain) = post(
        port,
        serde_json::json!({
            "genrule": "terrain",
            "name": "Pad-Contour",
            "points": pad_points(true)
        }),
    )
    .await;
    assert_eq!(status, 200, "{}", terrain);
    let terrain_id = terrain["id"].as_str().unwrap().to_string();
    let client = reqwest::Client::new();

    let resp = client
        .post(url(port, &format!("/api/terrain/{}/contours", terrain_id)))
        .json(&serde_json::json!({ "interval": 1.0 }))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "{}", body);
    assert_eq!(body["terrain_id"], terrain_id, "{}", body);
    assert_eq!(body["interval"], 1.0, "{}", body);
    assert_eq!(body["base_z"], 0.0, "{}", body);
    assert_eq!(body["elevations"][0], 2.0, "{}", body);
    let count = body["contour_count"].as_u64().unwrap();
    assert!(count >= 1, "{}", body);
    let created = body["created"].as_array().unwrap();
    assert_eq!(created.len() as u64, count);
    let mut ids = Vec::new();
    let mut total_points = 0usize;
    for obj in created {
        assert_eq!(obj["object_type"], 502, "ContourLine: {}", obj);
        let id = obj["id"].as_str().unwrap().to_string();
        ids.push(id.clone());
        assert_eq!(
            prop(obj, "terrain_id").as_deref(),
            Some(terrain_id.as_str())
        );
        assert_eq!(prop(obj, "elevation").as_deref(), Some("2.000"));
        assert_eq!(prop(obj, "interval").as_deref(), Some("1"));
        assert_eq!(prop(obj, "contour_index").as_deref(), Some("2"));
        let closed = prop(obj, "closed").unwrap();
        assert!(closed == "true" || closed == "false", "{}", closed);
        let points: Vec<[f64; 3]> = serde_json::from_str(&prop(obj, "points").unwrap()).unwrap();
        assert!(!points.is_empty(), "{}", obj);
        assert!(
            points.iter().all(|p| (p[2] - 2.0).abs() < 1e-9),
            "{:?}",
            points
        );
        assert_eq!(
            prop(obj, "point_count").as_deref(),
            Some(points.len().to_string().as_str())
        );
        total_points += points.len();
        let fetched = client
            .get(url(port, &format!("/api/objects/{}", id)))
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert!(fetched["geometry"]["bbox"].is_object(), "{}", fetched);
    }
    assert_eq!(body["point_count"].as_u64().unwrap() as usize, total_points);

    // One undo removes the whole contour batch; redo restores all of it.
    let undo = client.post(url(port, "/api/undo")).send().await.unwrap();
    assert_eq!(undo.status().as_u16(), 200);
    for id in &ids {
        assert!(project.read().await.objects.get(id).is_none(), "{}", id);
    }
    let redo = client.post(url(port, "/api/redo")).send().await.unwrap();
    assert_eq!(redo.status().as_u16(), 200);
    for id in &ids {
        assert!(project.read().await.objects.get(id).is_some(), "{}", id);
    }
}

#[tokio::test]
async fn terrain_contours_validate_inputs_and_return_empty_when_no_levels() {
    let (port, project) = test_server().await;
    let client = reqwest::Client::new();
    let (status, terrain) = post(
        port,
        serde_json::json!({
            "genrule": "terrain",
            "name": "Pad-NoContour",
            "points": pad_points(false)
        }),
    )
    .await;
    assert_eq!(status, 200, "{}", terrain);
    let terrain_id = terrain["id"].as_str().unwrap().to_string();
    let before = project.read().await.objects.list().len();

    // z-range is [1, 2]; interval 1 has no level strictly inside → 200 empty.
    let resp = client
        .post(url(port, &format!("/api/terrain/{}/contours", terrain_id)))
        .json(&serde_json::json!({ "interval": 1.0 }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["contour_count"], 0, "{}", body);
    assert_eq!(body["created"].as_array().unwrap().len(), 0);
    assert_eq!(body["elevations"].as_array().unwrap().len(), 0);
    assert_eq!(project.read().await.objects.list().len(), before);

    // Invalid interval → 400, unknown / non-terrain → 404, no objects created.
    for interval in [0.0_f64, -1.0] {
        let resp = client
            .post(url(port, &format!("/api/terrain/{}/contours", terrain_id)))
            .json(&serde_json::json!({ "interval": interval }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status().as_u16(), 400, "interval {}", interval);
    }
    let missing = client
        .post(url(port, "/api/terrain/missing/contours"))
        .json(&serde_json::json!({ "interval": 1.0 }))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status().as_u16(), 404);

    let other: serde_json::Value = client
        .post(url(port, "/api/objects"))
        .json(&serde_json::json!({ "object_type": "generic", "name": "NotTerrain" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let other_id = other["id"].as_str().unwrap();
    let wrong_type = client
        .post(url(port, &format!("/api/terrain/{}/contours", other_id)))
        .json(&serde_json::json!({ "interval": 1.0 }))
        .send()
        .await
        .unwrap();
    assert_eq!(wrong_type.status().as_u16(), 404);
    // The generic creation is the only new object; contour failures added none.
    assert_eq!(project.read().await.objects.list().len(), before + 1);
}

#[tokio::test]
async fn terrain_contours_persist_to_project_file() {
    use omnim_model::Project;
    let dir = temp_dir("contour_persist");
    let path = dir.join("project.omnim");
    let project: SharedProject = Arc::new(RwLock::new(Project::new("Contour Persist")));
    let router = create_router(project.clone(), Some(path.to_string_lossy().into_owned()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });

    let (status, terrain) = post(
        port,
        serde_json::json!({
            "genrule": "terrain",
            "name": "Pad-Persist",
            "points": pad_points(true)
        }),
    )
    .await;
    assert_eq!(status, 200, "{}", terrain);
    let terrain_id = terrain["id"].as_str().unwrap().to_string();
    let body: serde_json::Value = reqwest::Client::new()
        .post(url(port, &format!("/api/terrain/{}/contours", terrain_id)))
        .json(&serde_json::json!({ "interval": 1.0 }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(body["contour_count"].as_u64().unwrap() >= 1, "{}", body);
    let saved = Project::load(path.to_str().unwrap()).expect("saved project should load");
    let contours: Vec<_> = saved
        .objects
        .list()
        .into_iter()
        .filter(|o| o.object_type == omnim_core::ObjectType::ContourLine as i32)
        .collect();
    assert_eq!(
        contours.len() as u64,
        body["contour_count"].as_u64().unwrap()
    );
    assert!(contours.iter().all(|o| {
        o.get_property("terrain_id")
            .and_then(|p| match p.value.as_ref()?.value_type.as_ref()? {
                omnim_core::property_value::ValueType::StringValue(v) => Some(v.as_str()),
                _ => None,
            })
            == Some(terrain_id.as_str())
    }));
    std::fs::remove_dir_all(&dir).ok();
}
