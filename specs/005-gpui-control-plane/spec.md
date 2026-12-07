# Feature Specification: GPUI Native Desktop UI & Production Rust Control Plane

**Feature Branch**: `005-gpui-control-plane`
**Status**: In Progress
**Architecture**: Single-binary Rust Workspace (`pummel` core + `127.0.0.1` Axum Control Plane + embedded SQLite + `pummel-gpui` native GPUI desktop application)

## Overview

Replaces the browser-only React AI Studio prototype (`ui/`) and Express server (`ui/server.ts`) with a production-ready, native Rust stack:

1. **Zero Simulated Stubs**: Every capability previously simulated in `ui/src/engine/` is implemented natively in Rust under `src/engine/` and `src/control_plane/`.
2. **Unified `127.0.0.1` Axum Control Plane**: Serves REST + SSE/WebSocket live telemetry endpoints consumed by both the native GPUI app and headless CLI / `pummel-mcp` clients.
3. **Embedded SQLite Persistence**: Replaces `localStorage` with a local SQLite database (`storage.rs`) for run history, latency heatmaps, session replays, config snapshots, schedules, alert rules, and webhook integrations.
4. **Native GPUI Desktop UI (`crates/pummel-gpui`)**: Full feature parity with the `ui/` prototype (excluding the removed unrelated Facilities/Lost-and-Found pages), using granular GPUI `Entity<T>` state and bounded ring buffers (`MAX_TIMINGS = 10_000`).

## Functional Requirements

- **FR-CP-01 (Persistent Local Store)**: SQLite store (`src/engine/storage.rs`) for snapshots, scheduled tasks, webhook integrations, webhook deliveries, recorded run heatmaps, and recorded test sessions.
- **FR-CP-02 (Distributed Coordinator & Auto-Scaling)**: Real manager/worker state and coordination (`src/engine/distributed.rs`) supporting `weighted-capacity` and `round-robin` VU distribution, quorum verification, worker health heartbeats, chaos fault injection, and policy-driven auto-scaling (`AutoScaleConfig`).
- **FR-CP-03 (Cron / Interval Scheduler)**: Background test scheduler (`src/engine/scheduler.rs`) supporting one-shot (`once`), `hourly`, `daily`, and `weekly` recurring runs with execution tracking.
- **FR-CP-04 (Webhook & Alerting Engine)**: Async HTTP webhook dispatcher (`src/engine/webhooks.rs`) supporting Slack, PagerDuty, Discord, and generic JSON payloads with SSRF URL validation, SLA/anomaly event filtering, and delivery audit logs.
- **FR-CP-05 (Anomaly Detection & Post-Run Analysis)**: Statistical latency/error-rate anomaly detection (`src/engine/anomaly.rs`) and automated post-run summary/recommendation generation.
- **FR-CP-06 (CI Pipeline Status & Compliance Matrix)**: Native Rust GitHub Actions & GitLab CI status client (`src/engine/ci_pipelines.rs`) and live FR/NFR compliance matrix evaluator (`src/engine/compliance.rs`).
- **FR-CP-07 (Snapshots, Diffs, Templates & Benchmarking)**: Config snapshot management with unified line diffs, built-in scenario templates (`smoke`, `load`, `stress`, `spike`, `chaos`, `grpc-stream`, `websocket`), and multi-scenario benchmark comparison.
- **FR-CP-08 (Axum Control Plane API)**: Localhost-only (`127.0.0.1`) Axum HTTP + SSE/WebSocket API (`src/control_plane/`) exposing health, live metrics, run start/stop/mock-run, dry-run validation, import/export, snapshots, workers, schedules, webhooks, compliance, CI pipelines, and OpenAPI 3.1 JSON (`/openapi.json`).
- **FR-CP-09 (GPUI Native Desktop Application)**: `crates/pummel-gpui` implementing full feature parity across Cluster Overview, Workspace (editor, dry-run, snapshots, diffs, templates, import/export, benchmarks), Telemetry & Analytics (trends chart, latency heatmap, comparison, replay bar, logs, event timeline, post-run analysis), Operations (scheduler, alerting, webhooks, auto-scale, CI pipelines, git hooks), Compliance Matrix, and Global Command Search.

## Non-Functional Requirements

- **NFR-CP-01 (Security)**: Strictly `127.0.0.1` binding for Control Plane and mock server; URL scheme/SSRF validation on webhooks and CI hosts; all existing Pummel security invariants preserved (`deny_unknown_fields`, path traversal guard, 100 MB file cap, sensitive env blocklist).
- **NFR-CP-02 (Bounded Memory)**: Latency timing vectors capped at `MAX_TIMINGS = 10_000`; log and telemetry histories bounded.
- **NFR-CP-03 (Verification Gates)**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace` must pass after every phase.
