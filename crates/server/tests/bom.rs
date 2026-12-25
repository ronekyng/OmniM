//! Phase 8-4 (ASSEMBLY §1): BOM / quantity endpoint coverage.

use std::sync::Arc;

use omnim_model::Project;
use omnim_server::{create_router, SharedProject};
use tokio::sync::RwLock;

fn init_library() {
    use std::sync::Once;
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        *omnim_model::LIBRARY.write().unwrap() = Some(omnim_model::Library::seeded());
    });
}

async fn test_server() -> (u16, SharedProject) {
    init_library();
    let project: SharedProject = Arc::new(RwLock::new(Project::new("BOM Test")));
    let router = create_router(project.clone(), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    (port, project)
}

fn api_url(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{}{}", port, path)
}

async fn create_wall(port: u16, name: &str) -> (u16, serde_json::Value) {
    let client = reqwest::Client::new();
    let resp = client
        .post(api_url(port, "/api/objects"))
        .json(&serde_json::json!({ "object_type": "wall", "name": name }))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap())
}

async fn create_assembly(port: u16, name: &str, def_id: &str) -> serde_json::Value {
    let client = reqwest::Client::new();
    let resp = client
        .post(api_url(port, "/api/assemblies"))
        .json(&serde_json::json!({
            "name": name,
            "skip_series_gate": true,
            "parts": [
                { "name": "Comp-1", "component_def_id": def_id },
                { "name": "Box-1", "shape": "box", "p1": 0.5, "p2": 0.4, "p3": 0.3 }
            ]
        }))
        .send()
        .await
        .unwrap();
    let text = resp.text().await.unwrap();
    serde_json::from_str(&text).unwrap_or_else(|_| panic!("create assembly failed: {}", text))
}

async fn bom(port: u16, id: &str) -> serde_json::Value {
    let client = reqwest::Client::new();
    let resp = client
        .get(api_url(port, &format!("/api/objects/{}/bom", id)))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    assert_eq!(status, 200, "bom failed: {}", resp.text().await.unwrap());
    resp.json().await.unwrap()
}

#[tokio::test]
async fn bom_lists_subtree_rows_with_kinds_and_volume() {
    let (port, _) = test_server().await;
    let client = reqwest::Client::new();
    // A seeded catalog def ships with a feature-tree template, which the
    // assembly instantiation requires.
    let list: Vec<serde_json::Value> = client
        .get(api_url(port, "/api/catalog"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    // Pick a deterministic solid-profile definition: `list.first()` depends on
    // the catalog HashMap order and can select a layered wall/slab template
    // that requires picked path points, making this test flaky in CI.
    let def_id = list
        .iter()
        .find(|d| d["name"] == "Steel-Beam-IPE")
        .and_then(|d| d["id"].as_str())
        .expect("seeded library must contain Steel-Beam-IPE")
        .to_string();

    let asm = create_assembly(port, "ASM-BOM", &def_id).await;
    let id = asm["assembly_id"].as_str().unwrap().to_string();

    let response = bom(port, &id).await;
    assert_eq!(response["root_id"], id);
    let rows = response["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{}", response);

    // No container row: the Assembly itself has no geometry.
    assert!(
        rows.iter().all(|r| r["object_type"] != "Assembly"),
        "{}",
        response
    );
    // The catalog part carries its source def; the primitive part does not.
    let comp = rows.iter().find(|r| r["name"] == "Comp-1").unwrap();
    assert_eq!(comp["kind"], "component");
    assert_eq!(comp["component_def_id"], def_id);
    let part = rows.iter().find(|r| r["name"] == "Box-1").unwrap();
    assert_eq!(part["kind"], "part");
    assert!(part["component_def_id"].is_null(), "{}", response);

    // Precise mesh metrics + default catalog material mass (P8-4).
    let comp_bbox = comp["bbox_volume_m3"].as_f64().unwrap();
    let comp_volume = comp["volume_m3"].as_f64().unwrap();
    assert!(comp_bbox > 0.0 && comp_bbox < 1.0, "{}", response);
    assert!(comp_volume > 0.0, "{}", response);
    assert!(
        comp_volume < comp_bbox * 0.8,
        "I-beam mesh volume should be well below bbox: {} vs {}",
        comp_volume,
        comp_bbox
    );
    assert!(comp["surface_area_m2"].as_f64().unwrap() > 0.0);
    assert_eq!(comp["material_id"], "S355");
    let density = comp["density_kg_m3"].as_f64().unwrap();
    assert!(density > 0.0);
    let mass = comp["mass_kg"].as_f64().unwrap();
    assert!(
        (mass - comp_volume * density).abs() < 0.01,
        "mass {} != volume {} * density {}",
        mass,
        comp_volume,
        density
    );

    let part_volume = part["volume_m3"].as_f64().unwrap();
    let part_bbox = part["bbox_volume_m3"].as_f64().unwrap();
    let part_area = part["surface_area_m2"].as_f64().unwrap();
    assert!((part_volume - 0.06).abs() < 1e-6, "{}", part_volume);
    assert!((part_bbox - 0.06).abs() < 1e-6, "{}", part_bbox);
    assert!((part_area - 0.94).abs() < 1e-6, "{}", part_area);
    assert!(part["mass_kg"].is_null(), "{}", response);

    // Volume totals use precise mesh volumes; bbox total stays available.
    assert!(
        (response["totals"]["total_volume_m3"].as_f64().unwrap() - (comp_volume + part_volume))
            .abs()
            < 1e-4,
        "{}",
        response
    );
    assert!(response["totals"]["total_bbox_volume_m3"].as_f64().unwrap() >= part_bbox);
    // A row with volume but no material density makes the total mass unknown.
    assert!(
        response["totals"]["total_mass_kg"].is_null(),
        "{}",
        response
    );
}

#[tokio::test]
async fn bom_precise_mass_uses_assigned_material_for_totals() {
    let (port, _) = test_server().await;
    let client = reqwest::Client::new();
    let resp = client
        .post(api_url(port, "/api/assemblies"))
        .json(&serde_json::json!({
            "name": "Mass Assembly",
            "parts": [
                { "name": "MassBox", "shape": "box", "p1": 0.5, "p2": 0.4, "p3": 0.3 }
            ]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let asm: serde_json::Value = resp.json().await.unwrap();
    let assembly_id = asm["assembly_id"].as_str().unwrap().to_string();

    let resp = client
        .post(api_url(port, "/api/materials"))
        .json(&serde_json::json!({
            "id": "bom-test-material",
            "name": "BOM Test Material",
            "category": "concrete",
            "density": 2000.0
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let before = bom(port, &assembly_id).await;
    let part_id = before["rows"][0]["object_id"].as_str().unwrap().to_string();
    assert!(before["rows"][0]["mass_kg"].is_null());

    let resp = client
        .put(api_url(port, &format!("/api/objects/{}/material", part_id)))
        .json(&serde_json::json!({ "material_id": "bom-test-material" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let after = bom(port, &assembly_id).await;
    let row = &after["rows"][0];
    assert_eq!(row["material_id"], "bom-test-material");
    assert_eq!(row["material_name"], "BOM Test Material");
    assert_eq!(row["density_kg_m3"], 2000.0);
    assert!((row["volume_m3"].as_f64().unwrap() - 0.06).abs() < 1e-6);
    assert!((row["mass_kg"].as_f64().unwrap() - 120.0).abs() < 0.01);
    assert!((after["totals"]["total_mass_kg"].as_f64().unwrap() - 120.0).abs() < 0.01);
    assert!((after["totals"]["total_volume_m3"].as_f64().unwrap() - 0.06).abs() < 1e-6);
}

#[tokio::test]
async fn leaf_object_bom_lists_itself() {
    let (port, _) = test_server().await;
    let (status, wall) = create_wall(port, "W-01").await;
    assert_eq!(status, 200);
    let id = wall["id"].as_str().unwrap();

    let response = bom(port, id).await;
    assert_eq!(response["root_id"], id, "{}", response);
    let rows = response["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{}", response);
    assert_eq!(rows[0]["name"], "W-01");
    assert_eq!(rows[0]["kind"], "proxy");
    assert!(rows[0]["component_def_id"].is_null());
}

#[tokio::test]
async fn bom_unknown_object_is_404() {
    let (port, _) = test_server().await;
    let client = reqwest::Client::new();
    let resp = client
        .get(api_url(port, "/api/objects/nope/bom"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 404);
}
