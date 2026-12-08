//! Pummel high-performance load generation, multi-protocol scenario compiler, and Axum telemetry control plane.

/// Axum HTTP control plane, WebSocket telemetry stream, and MCP bridge.
pub mod control_plane;
/// Core load-test execution engine, schedulers, SLA evaluator, and storage.
pub mod engine;
/// Scenario exporters for Goose, Locust, Postman, and Taurus formats.
pub mod exporter;
/// Scenario importers from HAR, OpenAPI, and Postman collections.
pub mod importer;
/// Strongly typed load scenario, SLA, and reporting models.
pub mod models;
/// Shorthand and schema normalization pass for scenario configs.
pub mod normalizer;
/// YAML, JSON, and TOML configuration parsers.
pub mod parser;
/// Multi-project load-test workspace and tenant switcher storage.
pub mod projects;
/// Scenario AST-to-runner translator.
pub mod translator;
