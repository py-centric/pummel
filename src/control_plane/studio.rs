//! Standalone Studio Web UI and Multi-Project Workspace (`/api/projects`) HTTP handlers.

use crate::control_plane::{ControlPlaneState, build_router};
use crate::engine::PummelError;
use crate::projects::{CreateProjectInput, NewRunRecord, UpdateProjectInput, UpsertScenarioInput};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse},
    routing::{delete, get, post},
};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Default loopback port for `pummel` / `pummel studio`.
pub const DEFAULT_STUDIO_PORT: u16 = 8090;

const STUDIO_UI_HTML: &str = include_str!("studio_ui.html");

/// Mounts the embedded Studio UI (`GET /`) and `/api/projects` multi-project routes.
pub fn routes() -> Router<ControlPlaneState> {
    Router::new()
        .route("/", get(studio_index_handler))
        .route("/assets/{file}", get(studio_asset_handler))
        .route(
            "/api/projects",
            get(list_projects_handler).post(create_project_handler),
        )
        .route(
            "/api/projects/{slug}",
            get(get_project_handler)
                .put(update_project_handler)
                .patch(update_project_handler)
                .delete(delete_project_handler),
        )
        .route("/api/projects/{slug}/select", post(select_project_handler))
        .route(
            "/api/projects/{slug}/scenarios",
            get(list_scenarios_handler).post(upsert_scenario_handler),
        )
        .route(
            "/api/projects/{slug}/scenarios/{scenario_id}",
            delete(delete_scenario_handler),
        )
        .route(
            "/api/projects/{slug}/runs",
            get(list_runs_handler).post(record_run_handler),
        )
        .route(
            "/api/projects/{slug}/runs/{run_id}",
            delete(delete_run_handler),
        )
}

/// Binds a `TcpListener` on `127.0.0.1`, starting at `start_port` and falling back
/// to the next available port (up to +99, then OS-assigned ephemeral port).
///
/// # Errors
///
/// Returns `PummelError::Io` if no loopback port can be bound.
pub async fn bind_available_loopback(
    start_port: u16,
) -> Result<(tokio::net::TcpListener, SocketAddr), PummelError> {
    if start_port > 0 {
        let end_port = start_port.saturating_add(99);
        for port in start_port..=end_port {
            let addr = SocketAddr::from(([127, 0, 0, 1], port));
            if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
                let bound = listener.local_addr().unwrap_or(addr);
                return Ok((listener, bound));
            }
        }
    }
    let fallback = SocketAddr::from(([127, 0, 0, 1], 0));
    let listener = tokio::net::TcpListener::bind(fallback)
        .await
        .map_err(|e| PummelError::Io {
            source: e,
            context: "Failed to bind Pummel Studio on 127.0.0.1".to_string(),
        })?;
    let bound = listener.local_addr().map_err(|e| PummelError::Io {
        source: e,
        context: "Failed to resolve bound loopback address".to_string(),
    })?;
    Ok((listener, bound))
}

/// Returns true when a graphical session is available and auto-open is not suppressed.
#[must_use]
pub fn should_auto_open_browser(no_open: bool) -> bool {
    if no_open {
        return false;
    }
    if std::env::var("PUMMEL_NO_OPEN")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false)
    {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var("WAYLAND_DISPLAY")
            .map(|v| !v.is_empty())
            .unwrap_or(false)
            || std::env::var("DISPLAY")
                .map(|v| !v.is_empty())
                .unwrap_or(false)
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

/// Attempts to open `url` in the user's default browser without blocking the server.
pub fn open_in_browser(url: &str) {
    #[cfg(target_os = "linux")]
    let launcher = ("xdg-open", vec![url]);
    #[cfg(target_os = "macos")]
    let launcher = ("open", vec![url]);
    #[cfg(target_os = "windows")]
    let launcher = ("cmd", vec!["/C", "start", "", url]);

    let _ = Command::new(launcher.0)
        .args(launcher.1)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Starts Pummel Studio on the first available loopback port starting at `start_port`,
/// prints the live URL, optionally launches the browser, and serves the Axum router.
///
/// # Errors
///
/// Returns `PummelError::Io` if binding or serving fails.
pub async fn serve_studio(
    start_port: u16,
    state: ControlPlaneState,
    no_open: bool,
) -> Result<(), PummelError> {
    let (listener, bound) = bind_available_loopback(start_port).await?;
    let url = format!("http://{bound}");
    println!("Pummel Studio listening on {url}");
    tracing::info!("Pummel Studio listening on {url}");

    if should_auto_open_browser(no_open) {
        open_in_browser(&url);
    }

    axum::serve(listener, build_router(state))
        .await
        .map_err(|e| PummelError::Io {
            source: e,
            context: "Pummel Studio server error".to_string(),
        })
}

fn error_response(err: PummelError) -> axum::response::Response {
    let msg = err.to_string();
    let status = match err {
        PummelError::Validation { ref reason, .. } if reason.contains("not found") => {
            StatusCode::NOT_FOUND
        }
        PummelError::Validation { ref reason, .. } if reason.contains("already exists") => {
            StatusCode::CONFLICT
        }
        PummelError::Validation { .. } => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(serde_json::json!({ "error": msg }))).into_response()
}

fn resolve_web_dist_dir() -> Option<PathBuf> {
    if let Ok(env_dir) = std::env::var("PUMMEL_WEB_DIST") {
        let p = PathBuf::from(env_dir);
        if p.join("index.html").is_file() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        let beside_exe = exe_dir.join("web").join("dist");
        if beside_exe.join("index.html").is_file() {
            return Some(beside_exe);
        }
    }
    let cwd_dist = PathBuf::from("web").join("dist");
    if cwd_dist.join("index.html").is_file() {
        return Some(cwd_dist);
    }
    None
}

async fn studio_index_handler() -> Html<String> {
    if let Some(dist_dir) = resolve_web_dist_dir()
        && let Ok(html) = std::fs::read_to_string(dist_dir.join("index.html"))
    {
        return Html(html);
    }
    Html(STUDIO_UI_HTML.to_string())
}

async fn studio_asset_handler(Path(file): Path<String>) -> impl IntoResponse {
    if file.is_empty() || file.contains("..") || file.contains('/') || file.contains('\\') {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(dist_dir) = resolve_web_dist_dir() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let asset_path = dist_dir.join("assets").join(&file);
    let Ok(bytes) = std::fs::read(&asset_path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let content_type = if file.ends_with(".js") || file.ends_with(".mjs") {
        "application/javascript; charset=utf-8"
    } else if file.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if file.ends_with(".svg") {
        "image/svg+xml"
    } else if file.ends_with(".png") {
        "image/png"
    } else if file.ends_with(".woff2") {
        "font/woff2"
    } else if file.ends_with(".json") {
        "application/json; charset=utf-8"
    } else {
        "application/octet-stream"
    };
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, content_type)],
        bytes,
    )
        .into_response()
}

async fn list_projects_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    Json(state.projects.list())
}

async fn create_project_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<CreateProjectInput>,
) -> impl IntoResponse {
    match state.projects.create(payload) {
        Ok(proj) => (StatusCode::CREATED, Json(proj)).into_response(),
        Err(e) => error_response(e),
    }
}

async fn get_project_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match state.projects.get(&slug) {
        Some(proj) => (StatusCode::OK, Json(proj)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": format!("Project '{slug}' not found") })),
        )
            .into_response(),
    }
}

async fn update_project_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
    Json(payload): Json<UpdateProjectInput>,
) -> impl IntoResponse {
    match state.projects.update(&slug, payload) {
        Ok(proj) => (StatusCode::OK, Json(proj)).into_response(),
        Err(e) => error_response(e),
    }
}

async fn delete_project_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match state.projects.delete(&slug) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => error_response(e),
    }
}

async fn select_project_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match state.projects.select(&slug) {
        Ok(proj) => (StatusCode::OK, Json(proj)).into_response(),
        Err(e) => error_response(e),
    }
}

async fn list_scenarios_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match state.projects.list_scenarios(&slug) {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => error_response(e),
    }
}

async fn upsert_scenario_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
    Json(payload): Json<UpsertScenarioInput>,
) -> impl IntoResponse {
    match state.projects.upsert_scenario(&slug, payload) {
        Ok(scen) => (StatusCode::CREATED, Json(scen)).into_response(),
        Err(e) => error_response(e),
    }
}

async fn delete_scenario_handler(
    State(state): State<ControlPlaneState>,
    Path((slug, scenario_id)): Path<(String, String)>,
) -> impl IntoResponse {
    match state.projects.delete_scenario(&slug, &scenario_id) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => error_response(e),
    }
}

async fn list_runs_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match state.projects.list_runs(&slug) {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => error_response(e),
    }
}

async fn record_run_handler(
    State(state): State<ControlPlaneState>,
    Path(slug): Path<String>,
    Json(payload): Json<NewRunRecord>,
) -> impl IntoResponse {
    match state.projects.record_run(&slug, payload) {
        Ok(rec) => (StatusCode::CREATED, Json(rec)).into_response(),
        Err(e) => error_response(e),
    }
}

async fn delete_run_handler(
    State(state): State<ControlPlaneState>,
    Path((slug, run_id)): Path<(String, String)>,
) -> impl IntoResponse {
    match state.projects.delete_run(&slug, &run_id) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => error_response(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::storage::PummelStore;
    use crate::projects::ProjectStore;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tempfile::tempdir;
    use tower::ServiceExt;

    fn test_app() -> (Router, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let store = PummelStore::open_in_memory().unwrap();
        let projects = ProjectStore::open(dir.path().join("projects.json")).unwrap();
        let state = ControlPlaneState::with_projects(store, projects);
        (build_router(state), dir)
    }

    #[tokio::test]
    async fn test_studio_root_serves_html_with_switcher() {
        let (app, _dir) = test_app();
        let res = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = to_bytes(res.into_body(), 256 * 1024).await.unwrap();
        let html = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(html.contains("Pummel Studio"));
        assert!(html.contains("project-switcher"));
        assert!(html.contains("/api/projects"));
    }

    #[tokio::test]
    async fn test_studio_projects_scenarios_runs_api_lifecycle() {
        let (app, _dir) = test_app();

        // 1. List seeded projects
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/projects")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(res.into_body(), 64 * 1024).await.unwrap()).unwrap();
        assert_eq!(body["active_slug"], "default");
        assert_eq!(body["projects"].as_array().unwrap().len(), 1);

        // 2. Create project
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/projects")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"name":"Checkout API","description":"E-commerce load tests"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        // 3. Select project
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/projects/checkout-api/select")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // 4. Update project
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri("/api/projects/checkout-api")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"description":"Updated checkout suite"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // 5. Add scenario
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/projects/checkout-api/scenarios")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"name":"Cart Burst","yaml":"execution: []\nscenarios: {}\n"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let scen: serde_json::Value =
            serde_json::from_slice(&to_bytes(res.into_body(), 64 * 1024).await.unwrap()).unwrap();
        let scen_id = scen["id"].as_str().unwrap().to_string();

        // 6. Record run
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/projects/checkout-api/runs")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"scenario_name":"Cart Burst","duration_sec":10,"total_requests":500,"total_failures":1,"avg_ms":20.5,"p95_ms":60.0,"p99_ms":95.0}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let run: serde_json::Value =
            serde_json::from_slice(&to_bytes(res.into_body(), 64 * 1024).await.unwrap()).unwrap();
        let run_id = run["id"].as_str().unwrap().to_string();

        // 7. Delete run, scenario, and project
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/projects/checkout-api/runs/{run_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/projects/checkout-api/scenarios/{scen_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/api/projects/checkout-api")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn test_bind_available_loopback_falls_back_when_port_busy() {
        let occupied = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let busy_port = occupied.local_addr().unwrap().port();
        let (_listener, bound) = bind_available_loopback(busy_port).await.unwrap();
        assert_eq!(bound.ip(), std::net::Ipv4Addr::LOCALHOST);
        assert_ne!(bound.port(), busy_port);
        drop(occupied);
    }

    #[test]
    fn test_should_auto_open_respects_no_open() {
        assert!(!should_auto_open_browser(true));
    }
}
