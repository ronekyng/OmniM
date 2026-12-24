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

    std::env::remove_var("AMIR_PROVIDER");
    std::env::remove_var("AMIR_API_KEY");
}
