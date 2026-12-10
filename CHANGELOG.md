# Changelog

All notable changes to **Pummel** (`pummel`) are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/), and versions follow semantic versioning.

## [1.0.0] - 2026-12-10 (GA Release)

### Added
- High-performance protocol benchmarking and load testing engine supporting HTTP/1.1, HTTP/2, WebSocket, gRPC, and custom protocols.
- Goose-based load generation with configurable scenarios, throttling, and SLA-driven execution.
- Protocol translators for Postman, HAR, cURL, and OpenAPI specifications.
- Real-time metrics collection and reporting with InfluxDB, Prometheus, and HTML exporters.
- Data source management with CSV, JSON, and templated variable support.
- Web-based Load Studio UI (React 19, M3E) for scenario design and live monitoring.
- MCP (Model Context Protocol) server for AI-assisted load test authoring.
- Comprehensive test suite with 252 unit and integration tests.
- Cargo-deny policy with permissive license allow-list for load testing dependencies.
- Gitleaks configuration for secret scanning with test fixture allowances.

### Changed
- Bumped minimum Rust version to 1.85+.
- Updated Goose to 0.18 for improved WebSocket and HTTP/2 support.
- Migrated to 2024 edition for modern Rust patterns.

### Security
- Added `.gitleaksignore` for verified non-secret test fixtures (localStorage keys in web UI).
- Created `deny.toml` with license allow-list covering MIT, Apache-2.0, BSD, Unicode, Unlicense, 0BSD, LGPL-2.1-or-later.
- Ignored RUSTSEC-2026-0543 (chrono unmaintained notice) pending migration to jiff/time.

### Testing
- All 252 library tests pass (`cargo test --lib`).
- Integration tests cover protocol translation, attack execution, SLA actions, and data source handling.
- Property-based tests for body resolution and file size limits.

### Build & CI
- Workspace structure with `pummel-gpui` crate for GUI components.
- Optional features: `grpc`, `xpath`, `influxdb-reporter`, `faker-macros`.
- Development dependencies: `ntest`, `tempfile`, `tower`, `tower-http`.

## [0.1.0] - 2026-06-11 (Initial Release)

### Added
- Initial load testing engine with Goose integration.
- Basic HTTP/WebSocket protocol support.
- Postman and HAR importers.
- HTML and InfluxDB reporters.
- Web UI prototype.
