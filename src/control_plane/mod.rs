/// Multi-user collaborative workspace session handlers.
pub mod sessions;
/// Standalone Studio Web UI and multi-project workspace (`/api/projects`) handlers.
pub mod studio;

use crate::engine::PummelError;
use crate::engine::anomaly::{
    AnomalyDetectorConfig, DetectedAnomaly, PostRunAnalysis, TelemetrySample,
    analyze_telemetry_anomalies, generate_post_run_analysis,
};
use crate::engine::ci_pipelines::{CiProvider, fetch_pipeline_status};
use crate::engine::compliance::{
    built_in_templates, compute_line_diff, evaluate_compliance_matrix,
};
use crate::engine::distributed::{ClusterCoordinator, WorkerHeartbeat};
use crate::engine::reporting::RealTimeMetrics;
use crate::engine::scheduler::{ScheduleRecurrence, ScheduledTestTask};
use crate::engine::storage::{ConfigSnapshot, PummelStore};
use crate::engine::validation::validate_config;
use crate::engine::webhooks::{
    WebhookDeliveryRecord, WebhookEventKind, WebhookEventPayload, WebhookIntegration,
    WebhookProvider, dispatch_webhook, select_matching_webhooks, validate_webhook_url,
};
use crate::models::config::Configuration;
use crate::projects::{ProjectStore, default_projects_path};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};
use tokio::sync::broadcast;
use uuid::Uuid;

/// Shared Axum router state for the Pummel control plane server.
#[derive(Clone)]
pub struct ControlPlaneState {
    pub store: Arc<PummelStore>,
    pub projects: Arc<ProjectStore>,
    pub cluster: Arc<RwLock<ClusterCoordinator>>,
    pub metrics: Arc<RwLock<RealTimeMetrics>>,
    pub telemetry_history: Arc<RwLock<Vec<TelemetrySample>>>,
    pub anomalies: Arc<RwLock<Vec<DetectedAnomaly>>>,
    pub anomaly_config: Arc<RwLock<AnomalyDetectorConfig>>,
    pub abort_tx: Arc<RwLock<Option<tokio::sync::mpsc::Sender<String>>>>,
    pub session_runs: Arc<RwLock<HashMap<String, tokio::sync::mpsc::Sender<String>>>>,
    pub http_client: reqwest::Client,
    pub shutdown_tx: broadcast::Sender<()>,
}

impl ControlPlaneState {
    /// Creates a new `ControlPlaneState` backed by the provided `PummelStore` and default `ProjectStore`.
    #[must_use]
    pub fn new(store: PummelStore) -> Self {
        let projects = ProjectStore::open(default_projects_path()).unwrap_or_else(|_| {
            let fallback =
                std::env::temp_dir().join(format!("pummel-projects-{}.json", Uuid::new_v4()));
            ProjectStore::open(&fallback).expect("failed to initialize fallback project store")
        });
        Self::with_projects(store, projects)
    }

    /// Creates a new `ControlPlaneState` with an explicit `ProjectStore`.
    #[must_use]
    pub fn with_projects(store: PummelStore, projects: ProjectStore) -> Self {
        Self {
            store: Arc::new(store),
            projects: Arc::new(projects),
            cluster: Arc::new(RwLock::new(ClusterCoordinator::default())),
            metrics: Arc::new(RwLock::new(RealTimeMetrics::default())),
            telemetry_history: Arc::new(RwLock::new(Vec::new())),
            anomalies: Arc::new(RwLock::new(Vec::new())),
            anomaly_config: Arc::new(RwLock::new(AnomalyDetectorConfig::default())),
            abort_tx: Arc::new(RwLock::new(None)),
            session_runs: Arc::new(RwLock::new(HashMap::new())),
            http_client: reqwest::Client::new(),
            shutdown_tx: broadcast::channel(16).0,
        }
    }

    /// Evaluates telemetry anomalies for the latest sample and dispatches matching webhooks.
    pub async fn record_telemetry_sample(&self, sample: TelemetrySample, scenario: &str) {
        let new_anomalies = {
            let mut history = self
                .telemetry_history
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            history.push(sample);
            if history.len() > 3600 {
                let drop_count = history.len() - 3600;
                history.drain(0..drop_count);
            }
            let cfg = self
                .anomaly_config
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone();
            analyze_telemetry_anomalies(&history, &cfg)
        };

        if !new_anomalies.is_empty() {
            {
                let mut stored = self
                    .anomalies
                    .write()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                stored.extend(new_anomalies.clone());
                if stored.len() > 200 {
                    let drop_count = stored.len() - 200;
                    stored.drain(0..drop_count);
                }
            }
            if let Ok(webhooks) = self.store.list_json::<WebhookIntegration>("webhooks") {
                for anom in new_anomalies {
                    let ev = WebhookEventPayload {
                        kind: WebhookEventKind::AnomalyDetected,
                        title: format!("Anomaly: {}", anom.metric),
                        message: anom.summary.clone(),
                        severity: anom.severity.clone(),
                        scenario: scenario.to_string(),
                    };
                    for hook in select_matching_webhooks(&webhooks, ev.kind) {
                        let rec = dispatch_webhook(&self.http_client, hook, &ev).await;
                        let _ = self
                            .store
                            .save_webhook_delivery(&rec.id, &rec.timestamp, &rec);
                    }
                }
            }
        }
    }
}

#[derive(Deserialize)]
struct ConfigTextPayload {
    yaml: String,
}

#[derive(Deserialize)]
struct ImportPayload {
    content: String,
    format: String,
}

#[derive(Deserialize)]
struct ExportPayload {
    yaml: String,
    target: String,
}

#[derive(Deserialize)]
struct RegisterWorkerPayload {
    hostname: String,
    region: String,
    endpoint: String,
    cpu_cores: Option<u32>,
    capacity_weight: Option<u32>,
}

#[derive(Deserialize)]
struct DistributePayload {
    concurrency: usize,
}

#[derive(Deserialize)]
struct CreateSnapshotPayload {
    name: String,
    format: Option<String>,
    content: String,
}

#[derive(Deserialize)]
struct DiffPayload {
    before: String,
    after: String,
}

#[derive(Deserialize)]
struct CreateSchedulePayload {
    name: String,
    scenario_yaml: String,
    recurrence: ScheduleRecurrence,
    next_run_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct CreateWebhookPayload {
    name: String,
    provider: WebhookProvider,
    url: String,
    events: Vec<WebhookEventKind>,
}

#[derive(Deserialize)]
struct PipelineQuery {
    provider: Option<String>,
    repo: String,
    branch: Option<String>,
    gitlab_host: Option<String>,
}

#[derive(Serialize)]
struct ValidationResponse {
    valid: bool,
    warnings: Vec<String>,
    errors: Vec<String>,
}

/// Builds the localhost-only Axum Control Plane router.
pub fn build_router(state: ControlPlaneState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/health/liveness", get(liveness_handler))
        .route("/health/readiness", get(readiness_handler))
        .route("/api/v1/health", get(health_handler))
        .route("/robots.txt", get(robots_handler))
        .route("/openapi.json", get(openapi_handler))
        .route("/metrics", get(metrics_handler))
        .route("/api/v1/metrics", get(metrics_handler))
        .route("/control/stop", post(stop_handler))
        .route("/api/v1/runs/stop", post(stop_handler))
        .route("/api/v1/runs/validate", post(validate_handler))
        .route("/api/v1/runs/analysis", get(analysis_handler))
        .route("/api/v1/import", post(import_handler))
        .route("/api/v1/export", post(export_handler))
        .route(
            "/api/v1/workers",
            get(list_workers_handler).post(register_worker_handler),
        )
        .route("/api/v1/workers/{id}", delete(delete_worker_handler))
        .route(
            "/api/v1/workers/{id}/heartbeat",
            post(worker_heartbeat_handler),
        )
        .route(
            "/api/v1/workers/distribute",
            post(distribute_workers_handler),
        )
        .route(
            "/api/v1/snapshots",
            get(list_snapshots_handler).post(create_snapshot_handler),
        )
        .route("/api/v1/snapshots/{id}", delete(delete_snapshot_handler))
        .route("/api/v1/snapshots/diff", post(diff_snapshots_handler))
        .route(
            "/api/v1/schedules",
            get(list_schedules_handler).post(create_schedule_handler),
        )
        .route("/api/v1/schedules/{id}", delete(delete_schedule_handler))
        .route(
            "/api/v1/webhooks",
            get(list_webhooks_handler).post(create_webhook_handler),
        )
        .route("/api/v1/webhooks/{id}", delete(delete_webhook_handler))
        .route("/api/v1/webhooks/deliveries", get(list_deliveries_handler))
        .route("/api/v1/sessions", get(list_sessions_handler))
        .route("/api/v1/heatmaps", get(list_heatmaps_handler))
        .route("/api/v1/templates", get(list_templates_handler))
        .route("/api/v1/compliance", post(compliance_handler))
        .route("/api/v1/pipelines/status", get(pipeline_status_handler))
        .merge(sessions::routes())
        .merge(studio::routes())
        .layer(middleware::from_fn(security_headers_middleware))
        .with_state(state)
}

/// Starts the Control Plane HTTP server bound strictly to `127.0.0.1:<port>`.
///
/// # Errors
///
/// Returns `PummelError::Io` if binding or serving fails.
pub async fn serve(port: u16, state: ControlPlaneState) -> Result<(), PummelError> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| PummelError::Io {
            source: e,
            context: format!("Failed to bind Control Plane on http://{addr}"),
        })?;
    tracing::info!("Pummel Control Plane listening on http://{}", addr);

    let router = build_router(state);
    let shutdown_signal = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal)
        .await
        .map_err(|e| PummelError::Io {
            source: e,
            context: "Control Plane server error".to_string(),
        })
}

async fn health_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "ok": true,
        "service": "pummel-control-plane",
        "version": env!("CARGO_PKG_VERSION"),
        "bind": "127.0.0.1",
    }))
}

/// Liveness probe: indicates the control plane process is running.
async fn liveness_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "ok": true,
        "service": "pummel-control-plane",
        "check": "liveness",
    }))
}

/// Readiness probe: indicates the control plane is ready to serve traffic.
async fn readiness_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    let _store = state.store;
    let _cluster = state.cluster;
    Json(serde_json::json!({
        "ok": true,
        "service": "pummel-control-plane",
        "check": "readiness",
        "bind": "127.0.0.1",
    }))
}

/// robots.txt: disallow crawling of the localhost-only control plane.
async fn robots_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "User-agent: *\nDisallow: /\n",
    )
        .into_response()
}

/// RFC 7807 Problem Details error response.
#[allow(dead_code)]
fn problem_details(
    status: StatusCode,
    title: impl Into<String>,
    detail: impl Into<String>,
    instance: impl Into<String>,
) -> Response {
    let body = serde_json::json!({
        "type": "about:blank",
        "title": title.into(),
        "status": status.as_u16(),
        "detail": detail.into(),
        "instance": instance.into(),
    });
    (
        status,
        [(header::CONTENT_TYPE, "application/problem+json")],
        Json(body),
    )
        .into_response()
}

/// Security headers middleware applied to all Control Plane responses.
async fn security_headers_middleware(
    req: axum::extract::Request,
    next: middleware::Next,
) -> Result<Response, StatusCode> {
    let mut response = next.run(req).await;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        "script-src 'self'; object-src 'none'; base-uri 'self'"
            .parse()
            .unwrap(),
    );
    headers.insert(header::X_FRAME_OPTIONS, "DENY".parse().unwrap());
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    headers.insert(header::REFERRER_POLICY, "no-referrer".parse().unwrap());
    Ok(response)
}

async fn openapi_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Pummel Control Plane API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Localhost-only (127.0.0.1) Control Plane API for Pummel load engine, distributed workers, schedules, webhooks, and GPUI."
        },
        "paths": {
            "/": { "get": { "summary": "Standalone Pummel Studio Web UI" } },
            "/api/projects": { "get": { "summary": "List multi-project workspaces" }, "post": { "summary": "Create project workspace" } },
            "/api/projects/{slug}": { "get": { "summary": "Get project workspace" }, "put": { "summary": "Update project workspace" }, "delete": { "summary": "Delete project workspace" } },
            "/api/projects/{slug}/select": { "post": { "summary": "Switch active project workspace" } },
            "/api/projects/{slug}/scenarios": { "get": { "summary": "List project scenarios" }, "post": { "summary": "Create or update project scenario" } },
            "/api/projects/{slug}/runs": { "get": { "summary": "List project run history" }, "post": { "summary": "Record project run" } },
            "/api/v1/health": { "get": { "summary": "Control Plane health check" } },
            "/api/v1/metrics": { "get": { "summary": "Live real-time metrics snapshot" } },
            "/api/v1/runs/validate": { "post": { "summary": "Dry-run validate YAML scenario" } },
            "/api/v1/runs/stop": { "post": { "summary": "Gracefully abort active load test" } },
            "/api/v1/runs/analysis": { "get": { "summary": "Post-run analysis and anomaly report" } },
            "/api/v1/import": { "post": { "summary": "Import Postman/HAR/OpenAPI to Pummel YAML" } },
            "/api/v1/export": { "post": { "summary": "Export Pummel YAML to k6/Locust/Taurus/Postman/Goose" } },
            "/api/v1/workers": { "get": { "summary": "List cluster workers" }, "post": { "summary": "Register worker" } },
            "/api/v1/workers/distribute": { "post": { "summary": "Distribute VUs across online workers" } },
            "/api/v1/snapshots": { "get": { "summary": "List config snapshots" }, "post": { "summary": "Save config snapshot" } },
            "/api/v1/schedules": { "get": { "summary": "List scheduled tests" }, "post": { "summary": "Create scheduled test" } },
            "/api/v1/webhooks": { "get": { "summary": "List webhook integrations" }, "post": { "summary": "Create webhook" } },
            "/api/v1/templates": { "get": { "summary": "List built-in scenario templates" } },
            "/api/v1/compliance": { "post": { "summary": "Evaluate FR/NFR compliance matrix" } },
            "/api/v1/pipelines/status": { "get": { "summary": "Fetch GitHub/GitLab CI pipeline status" } }
        }
    }))
}

async fn metrics_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    let snapshot = state
        .metrics
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();

    let mut body = String::new();
    body.push_str("# HELP pummel_http_requests_total Total HTTP requests per endpoint\n");
    body.push_str("# TYPE pummel_http_requests_total counter\n");
    for (endpoint, stats) in &snapshot.endpoints {
        body.push_str(&format!(
            "pummel_http_requests_total{{endpoint=\"{}\"}} {}\n",
            endpoint, stats.count
        ));
    }
    body.push_str(
        "# HELP pummel_http_request_failures_total Total HTTP request failures per endpoint\n",
    );
    body.push_str("# TYPE pummel_http_request_failures_total counter\n");
    for (endpoint, stats) in &snapshot.endpoints {
        body.push_str(&format!(
            "pummel_http_request_failures_total{{endpoint=\"{}\"}} {}\n",
            endpoint, stats.failures
        ));
    }
    body.push_str(
        "# HELP pummel_http_request_duration_ms_total Total request duration ms per endpoint\n",
    );
    body.push_str("# TYPE pummel_http_request_duration_ms_total counter\n");
    for (endpoint, stats) in &snapshot.endpoints {
        body.push_str(&format!(
            "pummel_http_request_duration_ms_total{{endpoint=\"{}\"}} {}\n",
            endpoint, stats.total_time_ms
        ));
    }

    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        body,
    )
        .into_response()
}

async fn stop_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    let tx_opt = state
        .abort_tx
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    if let Some(tx) = tx_opt {
        let _ = tx.send("Aborted via Control Plane API".to_string()).await;
    }
    (StatusCode::OK, "Load test stop initiated")
}

async fn validate_handler(Json(payload): Json<ConfigTextPayload>) -> impl IntoResponse {
    match serde_yaml::from_str::<Configuration>(&payload.yaml) {
        Ok(cfg) => {
            let summary = validate_config(&cfg).await;
            let mut errors = Vec::new();
            if !summary.normalization_successful {
                errors.push("Normalization failed".to_string());
            }
            if !summary.translation_successful {
                errors.push("Translation to Goose attack failed".to_string());
            }
            for (file, status) in &summary.file_existence {
                if matches!(status, crate::engine::validation::FileStatus::Missing) {
                    errors.push(format!("Missing data-source: {file}"));
                }
            }
            let resp = ValidationResponse {
                valid: summary.is_valid(),
                warnings: Vec::new(),
                errors,
            };
            (StatusCode::OK, Json(resp)).into_response()
        }
        Err(e) => problem_details(
            StatusCode::BAD_REQUEST,
            "Invalid scenario YAML",
            format!("Failed to parse scenario configuration: {e}"),
            "/api/v1/runs/validate",
        ),
    }
}

async fn analysis_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    let history = state
        .telemetry_history
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    let anomalies = state
        .anomalies
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    let metrics = state
        .metrics
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    let total_requests: u64 = metrics.endpoints.values().map(|e| e.count as u64).sum();
    let total_failures: u64 = metrics.endpoints.values().map(|e| e.failures as u64).sum();
    let report: PostRunAnalysis =
        generate_post_run_analysis(total_requests, total_failures, &history, &anomalies);
    Json(serde_json::json!({
        "analysis": report,
        "anomalies": anomalies,
    }))
}

async fn import_handler(Json(payload): Json<ImportPayload>) -> impl IntoResponse {
    match crate::importer::import(&payload.content, &payload.format) {
        Ok(cfg) => match serde_yaml::to_string(&cfg) {
            Ok(yaml) => (StatusCode::OK, Json(serde_json::json!({ "yaml": yaml }))).into_response(),
            Err(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response(),
        },
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn export_handler(Json(payload): Json<ExportPayload>) -> impl IntoResponse {
    let cfg: Configuration = match serde_yaml::from_str(&payload.yaml) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("[SERDE] {e}") })),
            )
                .into_response();
        }
    };
    match crate::exporter::export(&cfg, &payload.target) {
        Ok(script) => (
            StatusCode::OK,
            Json(serde_json::json!({ "target": payload.target, "script": script })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn list_workers_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    let cluster = state
        .cluster
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    Json(cluster)
}

async fn register_worker_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<RegisterWorkerPayload>,
) -> impl IntoResponse {
    let mut cluster = state
        .cluster
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let node = cluster.register_worker(
        payload.hostname,
        payload.region,
        payload.endpoint,
        payload.cpu_cores.unwrap_or(4),
        payload.capacity_weight.unwrap_or(100),
    );
    (StatusCode::CREATED, Json(node))
}

async fn delete_worker_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let mut cluster = state
        .cluster
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if cluster.remove_worker(&id) {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

async fn worker_heartbeat_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
    Json(hb): Json<WorkerHeartbeat>,
) -> impl IntoResponse {
    let now_ms = Utc::now().timestamp_millis().max(0) as u64;
    let mut cluster = state
        .cluster
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if cluster.record_heartbeat(&id, hb, now_ms) {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    }
}

async fn distribute_workers_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<DistributePayload>,
) -> impl IntoResponse {
    let mut cluster = state
        .cluster
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    cluster.distribute_vus(payload.concurrency);
    Json(cluster.workers.clone())
}

async fn list_snapshots_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    match state.store.list_snapshots() {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn create_snapshot_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<CreateSnapshotPayload>,
) -> impl IntoResponse {
    let snap = ConfigSnapshot {
        id: format!("snap-{}", &Uuid::new_v4().to_string()[..8]),
        name: payload.name,
        format: payload.format.unwrap_or_else(|| "yaml".to_string()),
        content: payload.content,
        created_at: Utc::now().to_rfc3339(),
    };
    match state.store.save_snapshot(&snap) {
        Ok(()) => (StatusCode::CREATED, Json(snap)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_snapshot_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.store.delete_snapshot(&id) {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn diff_snapshots_handler(Json(payload): Json<DiffPayload>) -> impl IntoResponse {
    Json(compute_line_diff(&payload.before, &payload.after))
}

async fn list_schedules_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    match state
        .store
        .list_json::<ScheduledTestTask>("scheduled_tests")
    {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn create_schedule_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<CreateSchedulePayload>,
) -> impl IntoResponse {
    let task = ScheduledTestTask::new(
        payload.name,
        payload.scenario_yaml,
        payload.recurrence,
        payload.next_run_at,
    );
    match state.store.upsert_json("scheduled_tests", &task.id, &task) {
        Ok(()) => (StatusCode::CREATED, Json(task)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_schedule_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.store.delete_json("scheduled_tests", &id) {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn list_webhooks_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    match state.store.list_json::<WebhookIntegration>("webhooks") {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn create_webhook_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<CreateWebhookPayload>,
) -> impl IntoResponse {
    if let Err(e) = validate_webhook_url(&payload.url) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response();
    }
    let hook = WebhookIntegration {
        id: format!("hook-{}", &Uuid::new_v4().to_string()[..8]),
        name: payload.name,
        provider: payload.provider,
        url: payload.url,
        enabled: true,
        events: payload.events,
    };
    match state.store.upsert_json("webhooks", &hook.id, &hook) {
        Ok(()) => (StatusCode::CREATED, Json(hook)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_webhook_handler(
    State(state): State<ControlPlaneState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.store.delete_json("webhooks", &id) {
        Ok(true) => StatusCode::NO_CONTENT,
        Ok(false) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn list_deliveries_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    match state
        .store
        .list_webhook_deliveries::<WebhookDeliveryRecord>(50)
    {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn list_sessions_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    match state.store.list_sessions(50) {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn list_heatmaps_handler(State(state): State<ControlPlaneState>) -> impl IntoResponse {
    match state.store.list_heatmaps(50) {
        Ok(list) => (StatusCode::OK, Json(list)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn list_templates_handler() -> impl IntoResponse {
    Json(built_in_templates())
}

async fn compliance_handler(
    State(state): State<ControlPlaneState>,
    Json(payload): Json<ConfigTextPayload>,
) -> impl IntoResponse {
    let cfg: Configuration = match serde_yaml::from_str(&payload.yaml) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("[SERDE] {e}") })),
            )
                .into_response();
        }
    };
    let cluster = state
        .cluster
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    Json(evaluate_compliance_matrix(&cfg, &cluster)).into_response()
}

async fn pipeline_status_handler(
    State(state): State<ControlPlaneState>,
    Query(query): Query<PipelineQuery>,
) -> impl IntoResponse {
    let provider = match query.provider.as_deref() {
        Some("gitlab") => CiProvider::Gitlab,
        _ => CiProvider::Github,
    };
    match fetch_pipeline_status(
        &state.http_client,
        provider,
        &query.repo,
        query.branch.as_deref(),
        query.gitlab_host.as_deref(),
    )
    .await
    {
        Ok(report) => (StatusCode::OK, Json(report)).into_response(),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn test_app() -> Router {
        let store = PummelStore::open_in_memory().expect("in-memory store");
        build_router(ControlPlaneState::new(store))
    }

    #[tokio::test]
    async fn test_health_and_openapi_routes() {
        let app = test_app();
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let spec_resp = app
            .oneshot(
                Request::builder()
                    .uri("/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(spec_resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_templates_and_snapshots_routes() {
        let app = test_app();
        let create_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/snapshots")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"name":"v1","content":"execution: []","format":"yaml"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_resp.status(), StatusCode::CREATED);

        let list_resp = app
            .oneshot(
                Request::builder()
                    .uri("/api/v1/snapshots")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_workers_register_and_distribute() {
        let app = test_app();
        let reg = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/workers")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"hostname":"node-2","region":"eu-west-1","endpoint":"http://127.0.0.1:8002","cpu_cores":8,"capacity_weight":100}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reg.status(), StatusCode::CREATED);

        let dist = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/workers/distribute")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"concurrency":40}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(dist.status(), StatusCode::OK);
    }
}
