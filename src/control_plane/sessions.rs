use crate::control_plane::ControlPlaneState;
use crate::engine::data_sources::validate_path_within_roots;
use crate::engine::projects::{
    ProjectEntry, SessionRunStatus, WorkspaceSession, discover_project_scenarios,
    discover_session_scenarios,
};
use crate::models::config::Configuration;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
};
use chrono::Utc;
use serde::Deserialize;

#[derive(Deserialize)]
struct RegisterProjectPayload {
    root_path: String,
    name: Option<String>,
}

#[derive(Deserialize)]
struct CreateWorkspaceSessionPayload {
    name: String,
    #[serde(default)]
    project_ids: Vec<String>,
    active_yaml: Option<String>,
}

#[derive(Deserialize)]
struct AttachProjectPayload {
    project_id: String,
}

#[derive(Deserialize)]
struct LoadScenarioPayload {
    file_path: String,
}

/// Mounts all multi-project and workspace-session endpoints onto the Control Plane router.
pub fn routes() -> Router<ControlPlaneState> {
    Router::new()
        .route(
            "/api/v1/projects",
            get(list_projects_handler).post(register_project_handler),
        )
        .route("/api/v1/projects/{id}", delete(delete_project_handler))
        .route(
            "/api/v1/projects/{id}/scenarios",
            get(list_project_scenarios_handler),
        )
        .route(
            "/api/v1/workspace-sessions",
            get(list_workspace_sessions_handler).post(create_workspace_session_handler),
        )
        .route(
            "/api/v1/workspace-sessions/{id}",
            delete(delete_workspace_session_handler),
        )
        .route(
            "/api/v1/workspace-sessions/{id}/projects",
            post(attach_project_handler),
        )
        .route(
            "/api/v1/workspace-sessions/{id}/projects/{project_id}",
            delete(detach_project_handler),
        )
        .route(
            "/api/v1/workspace-sessions/{id}/scenarios",
            get(list_session_scenarios_handler),
        )
        .route(
            "/api/v1/workspace-sessions/{id}/load-scenario",
            post(load_session_scenario_handler),
        )
        .route(
            "/api/v1/workspace-sessions/{id}/run",
            post(start_session_run_handler),
        )
        .route(
            "/api/v1/workspace-sessions/{id}/stop",
            post(stop_session_run_handler),
        )
}

async fn list_projects_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    match state.store.list_json::<ProjectEntry>("projects") {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn register_project_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<RegisterProjectPayload>,
) -> impl IntoResponse {
    let entry = match ProjectEntry::from_directory(&payload.root_path, payload.name) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response();
        }
    };

    if let Ok(existing) = state.store.list_json::<ProjectEntry>("projects")
        && let Some(found) = existing
            .into_iter()
            .find(|p| p.root_path == entry.root_path)
    {
        return (StatusCode::OK, Json(found)).into_response();
    }

    match state.store.upsert_json("projects", &entry.id, &entry) {
        Ok(()) => (StatusCode::CREATED, Json(entry)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_project_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.store.delete_json("projects", &id) {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn list_project_scenarios_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let Ok(projects) = state.store.list_json::<ProjectEntry>("projects") else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(project) = projects.into_iter().find(|p| p.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    Json(discover_project_scenarios(&project, 3, 100)).into_response()
}

async fn list_workspace_sessions_handler(
    State(state): State<ControlPlaneState>,
) -> impl IntoResponse {
    match state
        .store
        .list_json::<WorkspaceSession>("workspace_sessions")
    {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn create_workspace_session_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<CreateWorkspaceSessionPayload>,
) -> impl IntoResponse {
    let session = WorkspaceSession::new(
        payload.name,
        payload.project_ids,
        payload.active_yaml.unwrap_or_default(),
    );
    match state
        .store
        .upsert_json("workspace_sessions", &session.id, &session)
    {
        Ok(()) => (StatusCode::CREATED, Json(session)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_workspace_session_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let abort_opt = {
        let mut runs = state
            .session_runs
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        runs.remove(&id)
    };
    if let Some(tx) = abort_opt {
        let _ = tx.send("Session deleted".to_string()).await;
    }
    match state.store.delete_json("workspace_sessions", &id) {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn attach_project_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
    Json(payload): Json<AttachProjectPayload>,
) -> impl IntoResponse {
    let Ok(mut sessions) = state
        .store
        .list_json::<WorkspaceSession>("workspace_sessions")
    else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(session) = sessions.iter_mut().find(|s| s.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    session.attach_project(payload.project_id);
    if let Err(e) = state
        .store
        .upsert_json("workspace_sessions", &session.id, session)
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response();
    }
    (StatusCode::OK, Json(session.clone())).into_response()
}

async fn detach_project_handler(
    State(state): State<ControlPlaneState>,
    Path((id, project_id)): Path<(String, String)>,
) -> impl IntoResponse {
    let Ok(mut sessions) = state
        .store
        .list_json::<WorkspaceSession>("workspace_sessions")
    else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(session) = sessions.iter_mut().find(|s| s.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    session.detach_project(&project_id);
    if let Err(e) = state
        .store
        .upsert_json("workspace_sessions", &session.id, session)
    {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response();
    }
    (StatusCode::OK, Json(session.clone())).into_response()
}

async fn list_session_scenarios_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let Ok(sessions) = state
        .store
        .list_json::<WorkspaceSession>("workspace_sessions")
    else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(session) = sessions.into_iter().find(|s| s.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let projects = state
        .store
        .list_json::<ProjectEntry>("projects")
        .unwrap_or_default();
    Json(discover_session_scenarios(&session, &projects)).into_response()
}

async fn load_session_scenario_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
    Json(payload): Json<LoadScenarioPayload>,
) -> impl IntoResponse {
    let Ok(mut sessions) = state
        .store
        .list_json::<WorkspaceSession>("workspace_sessions")
    else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(session) = sessions.iter_mut().find(|s| s.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let projects = state
        .store
        .list_json::<ProjectEntry>("projects")
        .unwrap_or_default();
    let allowed_roots = session.resolved_roots(&projects);
    let validated = match validate_path_within_roots(&payload.file_path, &allowed_roots) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response();
        }
    };
    let content = match std::fs::read_to_string(&validated) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response();
        }
    };
    session.active_scenario_path = Some(validated.display().to_string());
    session.active_yaml = content;
    session.updated_at = Utc::now().to_rfc3339();
    let _ = state
        .store
        .upsert_json("workspace_sessions", &session.id, session);
    (StatusCode::OK, Json(session.clone())).into_response()
}

async fn start_session_run_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let Ok(mut sessions) = state
        .store
        .list_json::<WorkspaceSession>("workspace_sessions")
    else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(mut session) = sessions.drain(..).find(|s| s.id == id) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let config: Configuration = match serde_yaml::from_str(&session.active_yaml) {
        Ok(cfg) => cfg,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("[SERDE] {e}") })),
            )
                .into_response();
        }
    };

    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(1);
    {
        let mut runs = state
            .session_runs
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if runs.contains_key(&session.id) {
            return (
                StatusCode::CONFLICT,
                Json(serde_json::json!({ "error": "Session already has an active run" })),
            )
                .into_response();
        }
        runs.insert(session.id.clone(), tx);
    }

    session.run_status = SessionRunStatus::Running;
    session.last_error = None;
    session.updated_at = Utc::now().to_rfc3339();
    let _ = state
        .store
        .upsert_json("workspace_sessions", &session.id, &session);

    let bg_state = state.clone();
    let mut bg_session = session.clone();
    tokio::spawn(async move {
        let attack_fut = crate::engine::goose::run_attack(config);
        tokio::pin!(attack_fut);
        let final_status = tokio::select! {
            res = &mut attack_fut => match res {
                Ok(()) => (SessionRunStatus::Completed, None),
                Err(e) => (SessionRunStatus::Failed, Some(e.to_string())),
            },
            reason = rx.recv() => (
                SessionRunStatus::Aborted,
                reason.or_else(|| Some("Aborted by user".to_string())),
            ),
        };
        bg_session.run_status = final_status.0;
        bg_session.last_error = final_status.1;
        bg_session.updated_at = Utc::now().to_rfc3339();
        let _ = bg_state
            .store
            .upsert_json("workspace_sessions", &bg_session.id, &bg_session);
        let mut runs = bg_state
            .session_runs
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        runs.remove(&bg_session.id);
    });

    (StatusCode::ACCEPTED, Json(session)).into_response()
}

async fn stop_session_run_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tx_opt = {
        let runs = state
            .session_runs
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        runs.get(&id).cloned()
    };
    if let Some(tx) = tx_opt {
        let _ = tx
            .send("Aborted via session stop endpoint".to_string())
            .await;
        (StatusCode::OK, "Session stop initiated").into_response()
    } else {
        (StatusCode::NOT_FOUND, "No active run for session").into_response()
    }
}
