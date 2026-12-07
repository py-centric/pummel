use axum::body::Body;
use axum::http::{Request, StatusCode};
use pummel::control_plane::{ControlPlaneState, build_router};
use pummel::engine::storage::PummelStore;
use tower::ServiceExt;

fn test_router() -> axum::Router {
    let store = PummelStore::open_in_memory().expect("in-memory SQLite store");
    build_router(ControlPlaneState::new(store))
}

#[tokio::test]
async fn test_control_plane_full_lifecycle() {
    let app = test_router();

    // 1. Health & OpenAPI 3.1
    let health = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);

    let openapi = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(openapi.status(), StatusCode::OK);

    // 2. Templates
    let templates = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/templates")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(templates.status(), StatusCode::OK);

    // 3. Dry-run validation rejects unknown fields
    let invalid_yaml = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/runs/validate")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"yaml":"unknown_key: 123\n"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(invalid_yaml.status(), StatusCode::BAD_REQUEST);

    // 4. Export to k6
    let valid_yaml = serde_json::json!({
        "yaml": "execution:\n  - concurrency: 5\n    ramp-up: 5s\n    hold-for: 10s\n    scenario: s1\nscenarios:\n  s1:\n    requests:\n      - url: http://127.0.0.1:8080/health\n",
        "target": "k6"
    });
    let export_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/export")
                .header("content-type", "application/json")
                .body(Body::from(valid_yaml.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(export_resp.status(), StatusCode::OK);

    // 5. Webhook SSRF / scheme validation
    let bad_hook = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/webhooks")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Bad","provider":"generic","url":"file:///etc/passwd","events":["sla_breach"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_hook.status(), StatusCode::BAD_REQUEST);

    // 6. Schedule creation & listing
    let create_sched = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/schedules")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Hourly","scenario_yaml":"execution: []","recurrence":"hourly","next_run_at":"2026-11-24T00:00:00Z"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_sched.status(), StatusCode::CREATED);

    // 7. Compliance matrix evaluation
    let comp_req = serde_json::json!({
        "yaml": "execution:\n  - concurrency: 5\n    ramp-up: 5s\n    hold-for: 10s\n    scenario: s1\nscenarios:\n  s1:\n    requests:\n      - url: http://127.0.0.1:8080/health\n"
    });
    let comp_resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/compliance")
                .header("content-type", "application/json")
                .body(Body::from(comp_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(comp_resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_multiproject_sessions_and_scoped_path_security() {
    use axum::body::to_bytes;
    use tempfile::tempdir;

    let dir_a = tempdir().unwrap();
    let dir_b = tempdir().unwrap();
    let outside_dir = tempdir().unwrap();

    let scenario_a = dir_a.path().join("service_a.yaml");
    let scenario_b = dir_b.path().join("service_b.yaml");
    let outside_file = outside_dir.path().join("secret.yaml");

    std::fs::write(&scenario_a, "execution: []\nscenarios: {}\n").unwrap();
    std::fs::write(&scenario_b, "execution: []\nscenarios: {}\n").unwrap();
    std::fs::write(&outside_file, "execution: []\nscenarios: {}\n").unwrap();

    let app = test_router();

    // 1. Register Project A and Project B
    let reg_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/projects")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "root_path": dir_a.path().display().to_string(),
                        "name": "Service A"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_a.status(), StatusCode::CREATED);
    let bytes_a = to_bytes(reg_a.into_body(), usize::MAX).await.unwrap();
    let proj_a: serde_json::Value = serde_json::from_slice(&bytes_a).unwrap();
    let proj_a_id = proj_a["id"].as_str().unwrap().to_string();

    let reg_b = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/projects")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "root_path": dir_b.path().display().to_string(),
                        "name": "Service B"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_b.status(), StatusCode::CREATED);
    let bytes_b = to_bytes(reg_b.into_body(), usize::MAX).await.unwrap();
    let proj_b: serde_json::Value = serde_json::from_slice(&bytes_b).unwrap();
    let proj_b_id = proj_b["id"].as_str().unwrap().to_string();

    // 2. Create session attached to Project A, then attach Project B (multi-project session)
    let create_sess = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/workspace-sessions")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "name": "Multi-Service Bench",
                        "project_ids": [proj_a_id]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_sess.status(), StatusCode::CREATED);
    let sess_bytes = to_bytes(create_sess.into_body(), usize::MAX).await.unwrap();
    let sess: serde_json::Value = serde_json::from_slice(&sess_bytes).unwrap();
    let sess_id = sess["id"].as_str().unwrap().to_string();

    let attach_b = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/workspace-sessions/{sess_id}/projects"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "project_id": proj_b_id }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(attach_b.status(), StatusCode::OK);

    // 3. Auto-discover scenarios across BOTH attached projects
    let disc = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/workspace-sessions/{sess_id}/scenarios"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(disc.status(), StatusCode::OK);
    let disc_bytes = to_bytes(disc.into_body(), usize::MAX).await.unwrap();
    let scenarios: Vec<serde_json::Value> = serde_json::from_slice(&disc_bytes).unwrap();
    assert_eq!(scenarios.len(), 2);

    // 4. Load scenario inside registered Project B succeeds
    let load_ok = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/api/v1/workspace-sessions/{sess_id}/load-scenario"
                ))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "file_path": scenario_b.display().to_string() })
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(load_ok.status(), StatusCode::OK);

    // 5. Loading file outside registered project roots is FORBIDDEN (path traversal guard)
    let load_blocked = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/api/v1/workspace-sessions/{sess_id}/load-scenario"
                ))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "file_path": outside_file.display().to_string() })
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(load_blocked.status(), StatusCode::FORBIDDEN);
}
