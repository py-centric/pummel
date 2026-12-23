# pummel

> A high-performance, protocol-agnostic load generator that bridges Taurus YAML configurations with a Rust-native attack engine.

[![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Rust](https://img.shields.io/badge/Rust-2024%20Edition-orange.svg)](https://www.rust-lang.org/)

## Architecture

`pummel` is organized as a Cargo workspace (`Cargo.toml`, `crates/pummel-gpui`) paired with a Python MCP bridge (`pummel-mcp/`) and a React/Vite web dashboard (`web/`). Incoming YAML, JSON, and TOML specs pass through format-specific parsers and a shorthand normalizer into the `StateTranslator`, which compiles scenarios for the Goose load engine, optional Axum/Tonic localhost mock server, real-time SLA evaluator, and reporters (CLI, JUnit XML, InfluxDB, HTML). See [docs/architecture.md](docs/architecture.md) for the full system overview, pipeline detail, module dependency map, sequence diagram, and security architecture.

## Why This Exists

Performance testing tools are either easy to configure (JMeter, k6) or fast (custom Go/Rust harnesses), but rarely both. `pummel` lets you define complex multi-protocol scenarios in familiar Taurus YAML and execute them with near-zero overhead via the Goose engine: no JVM, no Node runtime, no container orchestration required.

## Quick Start

```bash
git clone https://github.com/py-centric/pummel.git
cd pummel
cargo build --release
```

Create a config file `load_test.yaml`:

```yaml
execution:
  - concurrency: 10
    ramp-up: 5s
    hold-for: 30s
    scenario: smoke-test

scenarios:
  smoke-test:
    requests:
      - url: http://localhost:8080/api/health
      - url: http://localhost:8080/api/users
        method: POST
        body: '{"name": "test-user"}'
```

Run it:

```bash
./target/release/pummel load_test.yaml
```

## Installation

**Prerequisites**: Rust 2024+ toolchain.

```bash
# Install Rust if you don't have it
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and build
git clone https://github.com/py-centric/pummel.git
cd pummel
cargo build --release
```

Binary: `./target/release/pummel`.

**Optional optimization** for maximum load generation performance:

```bash
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

## CLI Reference

```
Usage: pummel [OPTIONS] [CONFIG]
       pummel import [OPTIONS] <FILE>
       pummel control-plane [--port <PORT>] [--db <PATH>] [--project <DIR>]...

Commands:
  import                      Import external format (Postman, HAR, OpenAPI) into Pummel YAML
  control-plane               Start the localhost-only (127.0.0.1) Axum Control Plane API server

Native Desktop UI (GPUI - Multi-Project Sessions):
  cargo run -p pummel-gpui --bin pummel-ui -- --project /path/to/svc-a --project /path/to/svc-b

Arguments:
  [CONFIG]                    Path to configuration file (.yaml, .yml, .json, .toml)

Options:
  -d, --dry-run               Validate configuration and dependencies without executing
  -m, --mock                  Start an internal mock server based on the configuration
      --mock-run              Start the mock server and run the configuration against it
      --export <TARGET>       Export configuration to an external format ('k6', 'locust', 'taurus', 'postman', 'goose')
  -e, --export-out <FILE>     Destination file path for exported script (defaults to stdout)
      --export-k6 <FILE>      Convenience flag to export directly to a k6 script file
      --export-locust <FILE>  Convenience flag to export directly to a Locust script file
      --export-taurus <FILE>  Convenience flag to export directly to a canonical Taurus YAML file
      --export-postman <FILE> Convenience flag to export directly to a Postman Collection JSON file
      --export-goose <FILE>   Convenience flag to export directly to a pure Rust Goose script (main.rs)
      --import <FORMAT>       Import configuration from external format ('postman', 'har', 'openapi')
      --import-out <FILE>     Destination file path for imported configuration (defaults to stdout)
  -h, --help                  Print help
  -V, --version               Print version
```

### `--dry-run`

Validates the configuration, checks that data source files exist, verifies the config translates to a Goose attack, and scans for sensitive environment variable references: all without sending any traffic.

```bash
pummel --dry-run load_test.yaml
```

Output:

```
[OK] Parsing configuration
[OK] Normalizing configuration
[OK] Verifying data-source: users.csv
[OK] Translating to Goose Attack
Validation Successful.
```

### `--mock`

Starts a protocol-aware mock server (HTTP via Axum, gRPC via Tonic) that simulates backend responses based on assertion definitions in your config. The server binds to `127.0.0.1` (localhost only) on random ports.

```bash
pummel --mock load_test.yaml
# Mock server started at http://127.0.0.1:54321
# gRPC Mock server started at 127.0.0.1:54322
# Press Ctrl+C to stop.
```

### `--mock-run`

Starts the mock server **and** runs the load test against it automatically. The host is overridden to point at the mock server: no real backend needed.

```bash
pummel --mock-run load_test.yaml
```

### `--export` (k6, Locust, Taurus)

Transpiles any declarative Pummel configuration into external tool formats, enabling seamless test portability across runners:

* **k6** (`--export k6` or `--export-k6 <FILE>`): Generates idiomatic ES6 scripts with `options.stages`, SLA thresholds, `check()` blocks, and JSONPath/regex extractions.
* **Locust** (`--export locust` or `--export-locust <FILE>`): Generates Python `locustfile.py` with `HttpUser`, `@task` methods, `LoadTestShape` stage control, assertions, and variable binding.
* **Taurus** (`--export taurus` or `--export-taurus <FILE>`): Canonicalizes any scenario (including TOML shorthand, JSON configs, and `-o` CLI overrides) into clean Taurus YAML compatible with BlazeMeter and `bzt`.

```bash
# Export to k6
pummel load_test.yaml --export k6 -e load_test.js
pummel load_test.yaml --export-k6 load_test.js

# Export to Locust
pummel load_test.yaml --export locust -e locustfile.py
pummel load_test.yaml --export-locust locustfile.py

# Export to canonical Taurus YAML
pummel shorthand.toml --export taurus -e canonical.yaml
pummel shorthand.toml --export-taurus canonical.yaml
```

## Configuration Formats

`pummel` supports three configuration formats, all producing the same internal representation.

### YAML (Taurus-compatible)

```yaml
execution:
  - concurrency: 50
    ramp-up: 30s
    hold-for: 5m
    scenario: api-test
    pacing:
      rate: 100
      per: 1s
      randomize: true

scenarios:
  api-test:
    think-time: 200ms
    headers:
      Authorization: Bearer ${env.API_TOKEN}
    data-sources:
      - users.csv
      - path: products.csv
        delimiter: ";"
        loop_data: true
    requests:
      - url: /api/login
        method: POST
        label: login
        body: '{"user": "${email}", "pass": "${password}"}'
        timeout: 10s
        assert:
          - contains: ["token"]
            subject: body
        extract-jsonpath:
          auth_token: $.token

      - url: /api/users/${auth_token}
        method: GET
        label: get-user

reporting:
  - module: influxdb
    url: http://influxdb:8086
    bucket: load_tests
    token: ${env.INFLUX_TOKEN}
    interval: 10s
  - module: junit-xml
    filename: results.xml
    sla:
      - metric: avg-response-time
        threshold: 500.0
        action: warn
      - metric: fail-rate
        threshold: 0.10
        action: stop
```

### JSON

```json
{
  "execution": [{
    "concurrency": 10,
    "ramp-up": "5s",
    "hold-for": "30s",
    "scenario": "basic"
  }],
  "scenarios": {
    "basic": {
      "requests": [
        "http://example.com/health",
        {
          "url": "/api/data",
          "method": "GET",
          "label": "get-data"
        }
      ]
    }
  }
}
```

### TOML (Shorthand)

The TOML format supports a compact shorthand where scenario names with dot notation (e.g., `auth.search`) automatically inherit parent requests as `on_start` steps:

```toml
[execution]
concurrency = 10
ramp-up = "10s"
hold-for = "1m"
scenario = "auth.search"

[scenarios]
auth = { requests = ["/login"] }
"auth.search" = { requests = ["/search"] }
```

## Protocol Support

| Feature | HTTP/S | WebSocket | gRPC (Dynamic) |
| :--- | :---: | :---: | :---: |
| **Methods** | GET, POST, PUT, DELETE, PATCH, HEAD, OPTIONS | Text frames | Unary, Server-Stream, Client-Stream, Bidi-Stream |
| **Assertions** | Body/Status | Message Content | Response Message |
| **Extraction** | JSONPath/Regex/XPath | Regex/XPath | Regex |
| **Mocking** | Integrated (Axum) | Integrated (Axum) | Integrated (Tonic) |
| **Real-time Metrics** | Yes | Yes | Yes |

### Dynamic gRPC

`pummel` uses gRPC server reflection to discover service schemas at runtime. No `.proto` files or code generation required.

```yaml
scenarios:
  streaming_test:
    requests:
      - url: grpc://localhost:50051
        protocol: grpc
        method-name: my.service.v1.RealtimeService/GetStatus
        grpc-mode: server-streaming
        body: '{"id": "user-123"}'
        assert:
          - contains: ["ACTIVE"]
            subject: body
```

`grpc-mode` supports: `unary` (default), `server-streaming`, `client-streaming`, `bidi-streaming`.

### WebSocket Testing

```yaml
scenarios:
  chat_test:
    requests:
      - url: ws://localhost:8080/ws
        protocol: websocket
        message: "Hello Server"
        assert:
          - contains: ["Welcome"]
```

### XPath Extraction

Extract variables from XML responses (e.g., SOAP services):

```yaml
requests:
  - url: https://api.example.com/soap
    extract-xpath:
      token: "//auth:Session/token/text()"
    assert:
      - contains: ["Success"]
```

## Reporting

### CLI Summary

A terminal-friendly summary table is **always** printed after a test run:

```
==========================================================================================
  PUMMEL LOAD TEST SUMMARY
==========================================================================================
  Duration: 30s  |  Max Users: 50  |  Total Requests: 15234  |  Failures: 12 (0.1%)
------------------------------------------------------------------------------------------
  Method   Path                                     Requests    Fails    Avg(ms)  p95(ms)  p99(ms)
------------------------------------------------------------------------------------------
  POST     /api/login                                  5120        0      45.2     89.3    142.1
  GET      /api/users/abc123                           5044        8      32.1     67.8    105.4
  GET      /api/health                                 5070        4       5.1     12.3     21.7
------------------------------------------------------------------------------------------
```

### InfluxDB

Real-time metric pushes during the test and a final summary push:

```yaml
reporting:
  - module: influxdb
    url: http://influxdb:8086
    bucket: load_tests
    token: ${env.INFLUX_TOKEN}
    interval: 10s   # push every 10 seconds during the test
```

### JUnit XML

Post-test XML report for CI/CD integration:

```yaml
reporting:
  - module: junit-xml
    filename: results.xml
```

### HTML Report

Goose-native HTML report:

```yaml
reporting:
  - module: html
    filename: report.html
```

### Grafana Observability Dashboards

`pummel` includes turnkey Grafana 11+ dashboards and automated provisioning under `deploy/grafana/`:

* **Pummel Load Test and Performance Dashboard** (`deploy/grafana/dashboards/pummel-performance-dashboard.json`): Real-time throughput (RPS), active virtual users, response time percentiles (p50, p90, p95, p99), error rates, HTTP status breakdown, and Loki trace diagnostics.
* **k6 Compatibility Dashboard** (`deploy/grafana/dashboards/k6-load-test-dashboard.json`): Companion dashboard for visualizing tests exported from Pummel and executed in k6.
* **Provisioned Datasources** (`deploy/grafana/provisioning/datasources/datasources.yaml`): Fixed UIDs (`Prometheus`, `InfluxDB`, `Loki`, `jaeger`).
* **Alert Rules** (`deploy/grafana/provisioning/rules/load-test-alerts.yml`): Pre-configured Prometheus alerting rules for error rates and P99 latency SLA breaches.

## Architecture

`pummel` follows a modular pipeline optimized for async concurrency. The core flow is:

```mermaid
graph LR
    CLI["CLI<br/>main.rs"] --> P1["YamlParser"]
    CLI --> P2["JsonParser"]
    CLI --> P3["TomlParser"]
    P1 --> CFG[Configuration]
    P2 --> CFG
    P3 --> CFG
    CFG --> NORM["SchemaNormalizer<br/>(shorthand only)"]
    NORM --> CFG2[Configuration]
    CFG2 --> VALID["validate_config<br/>(--dry-run)"]
    CFG2 --> MOCK["start_mock_server<br/>(--mock / --mock-run)"]
    CFG2 --> TRANS["StateTranslator"]
    TRANS --> GOOSE["Goose Attack"]
    GOOSE --> REPORT["CliSummary<br/>+ Reporters"]
```

### Engine Modules

All engine modules live under `src/engine/`:

```mermaid
graph TB
    subgraph "Engine Modules"
        MOD goose["goose.rs<br/>Orchestration & execution"]
        MOD trans["translator/<br/>Config → Goose Attack"]
        MOD cf["control_flow.rs<br/>AssertionEngine + ControlFlowEngine"]
        MOD ext["extraction.rs<br/>JSONPath / Regex / XPath"]
        MOD interp["interpolation.rs<br/>${var} substitution"]
        MOD macro["macros.rs<br/>faker / uuid / env vars"]
        MOD env["env.rs<br/>EnvironmentLoader"]
        MOD pacing["pacing.rs<br/>PacingEngine"]
        MOD sla["sla.rs<br/>SlaEngine"]
        MOD ds["data_sources.rs<br/>CSV + path validation"]
        MOD reporting["reporting.rs<br/>CLI / JUnit / InfluxDB"]
        MOD mock["mock.rs<br/>Axum + Tonic mock server"]
        MOD validation["validation.rs<br/>Dry-run validation"]
        MOD grpc["grpc_dynamic.rs<br/>gRPC reflection"]
        MOD utils["utils.rs<br/>Time parsing"]
        MOD proto["proto/<br/>Protobuf definitions"]
    end

    goose --> trans
    goose --> reporting
    goose --> sla
    trans --> cf
    trans --> ext
    trans --> interp
    trans --> macro
    trans --> ds
    trans --> pacing
    trans --> grpc
    macro --> env
    mock --> proto
    grpc --> proto
```

### Data Flow

```mermaid
sequenceDiagram
    participant User as User
    participant CLI as CLI (main.rs)
    participant Parser as Parser (YAML/JSON/TOML)
    participant Normalizer as SchemaNormalizer
    participant Config as Configuration
    participant Translator as StateTranslator
    participant Goose as Goose Engine
    participant Reporters as Reporters

    User->>CLI: pummel config.yaml
    CLI->>Parser: Parse file by extension
    Parser->>Config: Deserialize to Configuration
    alt TOML shorthand
        CLI->>Normalizer: normalize_shorthand()
        Normalizer->>Config: Unified Configuration
    end

    alt --dry-run
        CLI->>CLI: validate_config() → print report
    else --mock
        CLI->>CLI: start_mock_server() → listen
    else --mock-run
        CLI->>CLI: start_mock_server()
        CLI->>Translator: translate(config, host_override)
    else (normal run)
        CLI->>Translator: translate(config)
    end

    Translator->>Translator: gRPC reflection discovery
    Translator->>Translator: Load CSV data sources
    Translator->>Translator: Build Goose Scenarios + Transactions
    Translator->>Goose: GooseAttack
    Goose->>Goose: Execute load test
    Goose->>Reporters: Push metrics (InfluxDB)
    Goose->>Reporters: Generate JUnit XML / HTML
    Goose->>CLI: Print CLI Summary
```

### Security Boundaries

```mermaid
graph TB
    subgraph "Trusted (allowed)"
        LOCAL["127.0.0.1<br/>Mock server binding"]
        SAFE_ENV["HOME, PATH, LANG<br/>USER, DEBUG"]
        LOCAL_FILES["Files within<br/>project directory"]
    end

    subgraph "Blocked (rejected)"
        SENSITIVE_ENV["AWS_SECRET_KEY<br/>DB_PASSWORD<br/>API_TOKEN<br/>*KEY, *TOKEN, *PASSWORD"]
        PATH_TRAV["../../etc/passwd<br/>Any path outside project root"]
        OVERSIZED["> 100 MB files"]
    end

    subgraph "Defenses"
        DENY_UNKNOWN["serde deny_unknown_fields<br/>on all config structs"]
        MASKING["Log masking: [REDACTED]<br/>for sensitive env vars"]
        XML_ESC["XML escaping in<br/>JUnit reporter"]
    end

    SENSITIVE_ENV -.->|"Rejected by<br/>is_sensitive_var()"| MASKING
    PATH_TRAV -.->|"Blocked by<br/>validate_path()"| LOCAL_FILES
    OVERSIZED -.->|"Blocked by<br/>check_file_size()"| LOCAL_FILES
```

Key security measures:

- **Mock server**: Binds to `127.0.0.1` only (never `0.0.0.0`)
- **Sensitive env vars**: Blocked by pattern matching (`AWS_*`, `SECRET*`, `*_KEY`, `*_TOKEN`, `*_PASSWORD`, `DATABASE_URL`, `DB_*`, `PRIVATE*`). Values masked as `[REDACTED]` in logs
- **Path traversal**: All file reads (CSV data sources, body files) validated to stay within the project directory
- **File size limits**: Data sources and body files capped at 100 MB
- **Config validation**: `#[serde(deny_unknown_fields)]` on all configuration structs rejects typos at parse time
- **XML injection**: JUnit reporter escapes user-controlled strings

## Chaos Engineering

`pummel` natively supports chaos engineering workflows with lifecycle hooks, real-time SLA breach actions, and a dynamic control API.

```yaml
# Inject chaos with Toxiproxy during the test
services:
  - module: shell
    prepare:
      - toxiproxy-cli create db_proxy -l 0.0.0.0:13306 -u db:3306
    startup:
      - toxiproxy-cli toxic add -t latency -a latency=500 db_proxy
    shutdown:
      - toxiproxy-cli delete db_proxy

# Auto-rollback on SLA breach
reporting:
  - module: junit-xml
    sla:
      - metric: avg-response-time
        threshold: 500.0
        action: "exec:curl -X POST http://rollback/api/undo"

# Live metrics & remote abort
api:
  enabled: true
  port: 8000
```

The control API exposes `GET /metrics` (live JSON metrics) and `POST /control/stop` (graceful shutdown), binding to `127.0.0.1` only.

## Error Handling

`pummel` uses structured error types (`PummelError`) with tagged variants for precise diagnostics:

| Variant | Description |
|---------|-------------|
| `[IO]` | File system errors with context |
| `[SERDE]` | Deserialization failures with optional file path and source chain |
| `[GOOSE]` | Underlying Goose engine errors |
| `[VALIDATION]` | Configuration field validation failures |
| `[MOCK]` | Mock server startup errors |
| `[NETWORK]` | Connection failures with host/operation details |
| `[SLA]` | SLA threshold breaches |
| `[ENV]` | Blocked sensitive environment variables |
| `[NOT IMPLEMENTED]` | Features not yet available |
| `[INTERNAL]` | Internal assertion failures |

## Interoperability: Import & Export

`pummel` provides seamless bidirectional conversion across major API, performance testing, and browser recording formats.

### Importing Scenarios

Ingest external definitions and traffic recordings into clean, production-ready Pummel YAML:

```bash
# Import Postman Collection (v2.0 / v2.1)
pummel import api_collection.json --from postman -o pummel.yaml

# Import Browser HTTP Archive (HAR v1.2) with static asset filtering
pummel import recording.har --from har -o pummel.yaml

# Import OpenAPI 3.0 / 3.1 specification (YAML or JSON)
pummel import openapi.yaml --from openapi -o pummel.yaml

# Auto-detect format from file extension or content
pummel import recording.har -o pummel.yaml
```

### Exporting Scenarios

Transpile Pummel configurations into external platform scripts or native code:

```bash
# Transpile to k6 (JavaScript)
pummel load_test.yaml --export-k6 test_k6.js

# Transpile to Locust (Python with LoadTestShape)
pummel load_test.yaml --export-locust locustfile.py

# Export canonical Taurus YAML (normalizing TOML shorthand or JSON configs)
pummel shorthand.toml --export-taurus canonical.yaml

# Export to Postman Collection (v2.1 JSON)
pummel load_test.yaml --export-postman collection.json

# Export to standalone pure Rust Goose harness (main.rs)
pummel load_test.yaml --export-goose main.rs
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) if it exists, otherwise:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/my-feature`)
3. Write tests before implementation
4. Ensure `cargo clippy`, `cargo fmt --check`, and `cargo test` pass
5. Submit a pull request

## License

Apache License 2.0. See [LICENSE](LICENSE) for details.

## Contributions Policy

This repository is published as open source for transparency and public use. It is **not** guaranteed to be an open-contribution project. Unsolicited pull requests and feature requests **may not be accepted** or reviewed and may be closed at the maintainer's sole discretion.

See [CONTRIBUTING.md](CONTRIBUTING.md) for details. Security issues should be reported privately via GitHub Private Vulnerability Reporting as described in [SECURITY.md](SECURITY.md).
