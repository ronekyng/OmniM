use omnim_model::Project;
use omnim_server::{create_router, SharedProject};
use std::sync::Arc;
use tokio::sync::RwLock;

fn api_url(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{}{}", port, path)
}

/// P9-S1..S3: chat/translate return a validated preview plan; previewing never
/// mutates the project and commands only apply on explicit client submission.
#[tokio::test]
async fn amir_plan_preview_validates_without_executing() {
    std::env::set_var("AMIR_PROVIDER", "mock");
    std::env::set_var("AMIR_API_KEY", "mock-key");

    let project: SharedProject = Arc::new(RwLock::new(Project::new("AMIR Plan Test")));
    let router = create_router(project, None);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    let client = reqwest::Client::new();

    // Multi-step chat: two steps, minimum confidence, low risk, explicit confirmation.
    let resp = client
        .post(api_url(port, "/api/amir/chat"))
        .json(&serde_json::json!({
            "session_id": null,
            "text": "create wall and column",
            "selected_ids": null
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let chat: serde_json::Value = resp.json().await.unwrap();
    let plan = &chat["plan"];
    assert_eq!(plan["can_apply"], true);
    assert_eq!(plan["requires_confirmation"], true);
    assert_eq!(plan["risk"], "low");
    assert!((plan["confidence"].as_f64().unwrap() - 0.88).abs() < 1e-6);
    assert_eq!(plan["steps"].as_array().unwrap().len(), 2);
    assert_eq!(plan["steps"][0]["index"], 1);
    assert_eq!(plan["steps"][0]["risk"], "low");
    assert!(plan["steps"][0]["explanation"].as_str().is_some());
    assert!(plan["steps"][0]["issues"].as_array().unwrap().is_empty());
    assert!(plan["steps"][1]["summary"]
        .as_str()
        .unwrap()
        .contains("Column"));

    // Preview must not mutate the model.
    let stats: serde_json::Value = client
        .get(api_url(port, "/api/stats"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(stats["object_count"], 0);

    // High-risk request with a missing target fails preview validation.
    let resp = client
        .post(api_url(port, "/api/amir/chat"))
        .json(&serde_json::json!({
            "session_id": chat["session_id"],
            "text": "delete missing wall",
            "selected_ids": null
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let bad: serde_json::Value = resp.json().await.unwrap();
    let bad_plan = &bad["plan"];
    assert_eq!(bad_plan["can_apply"], false);
    assert_eq!(bad_plan["requires_confirmation"], true);
    assert_eq!(bad_plan["risk"], "high");
    assert_eq!(bad_plan["steps"][0]["issues"][0]["code"], "not_found");
    assert!(bad_plan["steps"][0]["issues"][0]["message"]
        .as_str()
        .unwrap()
        .contains("not found"));

    // RAG preview: citations come from the bundled local guidance corpus.
    let resp = client
        .post(api_url(port, "/api/amir/chat"))
        .json(&serde_json::json!({
            "session_id": null,
            "text": "fire rated wall guidance",
            "selected_ids": null
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let rag: serde_json::Value = resp.json().await.unwrap();
    let sources = rag["plan"]["sources"].as_array().unwrap();
    assert!(!sources.is_empty());
    assert_eq!(sources[0]["id"], "STD-WALL-01");
    assert!(sources[0]["source"]
        .as_str()
        .unwrap()
        .starts_with("fixtures/standards/"));
    assert!(sources[0]["snippet"].as_str().unwrap().contains("200 mm"));
    assert_eq!(rag["plan"]["can_apply"], true);

    // Translate keeps legacy fields plus the same plan contract.
    let resp = client
        .post(api_url(port, "/api/amir/translate"))
        .json(&serde_json::json!({
            "text": "create wall",
            "selected_ids": null
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let translate: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(translate["success"], true);
    assert_eq!(translate["plan"]["can_apply"], true);
    assert_eq!(translate["plan"]["steps"].as_array().unwrap().len(), 1);

    // Explicit apply (what the UI does after confirmation) mutates the model.
    let command = chat["plan"]["steps"][0]["commands"][0].clone();
    let resp = client
        .post(api_url(port, "/api/omcom"))
        .json(&command)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let execution: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(execution["success"], true);

    let stats: serde_json::Value = client
        .get(api_url(port, "/api/stats"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(stats["object_count"], 1);

    // P9-S5 selected-reference repair: one selected object resolves `selected`.
    let objects: serde_json::Value = client
        .get(api_url(port, "/api/objects"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let selected_id = objects[0]["id"].as_str().unwrap().to_string();
    assert_eq!(objects[0]["name"], "PlanWall");

    let resp = client
        .post(api_url(port, "/api/amir/chat"))
        .json(&serde_json::json!({
            "session_id": null,
            "text": "delete selected object",
            "selected_ids": [selected_id]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let selected_plan: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(selected_plan["plan"]["can_apply"], true);
    assert_eq!(selected_plan["plan"]["requires_confirmation"], true);
    assert_eq!(selected_plan["plan"]["risk"], "high");
    assert_eq!(selected_plan["plan"]["repairs"][0]["step"], 1);
    assert_eq!(
        selected_plan["plan"]["repairs"][0]["reason"],
        "selected_ref"
    );
    assert_eq!(selected_plan["plan"]["repairs"][0]["from"], "selected");
    assert_eq!(selected_plan["plan"]["repairs"][0]["to"], selected_id);
    assert!(selected_plan["plan"]["repairs"][0]["field"]
        .as_str()
        .unwrap()
        .contains("object_id"));
    // Preview still does not mutate.
    let stats: serde_json::Value = client
        .get(api_url(port, "/api/stats"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(stats["object_count"], 1);
    let cmd = selected_plan["plan"]["steps"][0]["commands"][0].clone();
    let resp = client
        .post(api_url(port, "/api/omcom"))
        .json(&cmd)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let execution: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(execution["success"], true);
    let stats: serde_json::Value = client
        .get(api_url(port, "/api/stats"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(stats["object_count"], 0);

    // P9-S5 unique-name repair: a unique name resolves to the object ID.
    let created: serde_json::Value = client
        .post(api_url(port, "/api/objects"))
        .json(&serde_json::json!({
            "object_type": "Wall",
            "name": "ByNameWall"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let by_name_id = created["id"].as_str().unwrap().to_string();
    let resp = client
        .post(api_url(port, "/api/amir/chat"))
        .json(&serde_json::json!({
            "session_id": null,
            "text": "delete wall by name",
            "selected_ids": null
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let name_plan: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(name_plan["plan"]["can_apply"], true);
    assert_eq!(name_plan["plan"]["repairs"][0]["reason"], "name_match");
    assert_eq!(name_plan["plan"]["repairs"][0]["from"], "ByNameWall");
    assert_eq!(name_plan["plan"]["repairs"][0]["to"], by_name_id);

    // P9-S6 multi-agent: cross-domain request fans out to building + plant agents.
    let resp = client
        .post(api_url(port, "/api/amir/chat"))
        .json(&serde_json::json!({
            "session_id": null,
            "text": "create wall and pipe",
            "selected_ids": null
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let multi: serde_json::Value = resp.json().await.unwrap();
    let multi_plan = &multi["plan"];
    assert_eq!(multi_plan["can_apply"], true);
    assert_eq!(multi_plan["steps"].as_array().unwrap().len(), 2);
    assert_eq!(multi_plan["steps"][0]["agent"], "building");
    assert_eq!(multi_plan["steps"][1]["agent"], "plant");
    assert!(multi_plan["steps"][0]["summary"]
        .as_str()
        .unwrap()
        .contains("AgentWall"));
    assert!(multi_plan["steps"][1]["summary"]
        .as_str()
        .unwrap()
        .contains("AgentPipe"));
    let stats: serde_json::Value = client
        .get(api_url(port, "/api/stats"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(stats["object_count"], 1);
    for step in multi_plan["steps"].as_array().unwrap() {
        let cmd = step["commands"][0].clone();
        let resp = client
            .post(api_url(port, "/api/omcom"))
            .json(&cmd)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        let execution: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(execution["success"], true);
    }
    let objects: Vec<serde_json::Value> = client
        .get(api_url(port, "/api/objects"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let names: Vec<&str> = objects
        .iter()
        .filter_map(|obj| obj["name"].as_str())
        .collect();
    assert!(names.contains(&"AgentWall"));
    assert!(names.contains(&"AgentPipe"));

    // Multi-selection does not guess: `selected` stays unresolved and invalid.
    let resp = client
        .post(api_url(port, "/api/amir/chat"))
        .json(&serde_json::json!({
            "session_id": null,
            "text": "delete selected object",
            "selected_ids": ["id-a", "id-b"]
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let ambiguous: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(ambiguous["plan"]["can_apply"], false);
    assert!(ambiguous["plan"]["repairs"].as_array().unwrap().is_empty());
    assert_eq!(
        ambiguous["plan"]["steps"][0]["issues"][0]["code"],
        "not_found"
    );

    std::env::remove_var("AMIR_PROVIDER");
    std::env::remove_var("AMIR_API_KEY");
}
