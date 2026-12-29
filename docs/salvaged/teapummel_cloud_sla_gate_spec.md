# Salvaged Spec: TeaPummel Cloud SLA p99 Budget Gate

Source (read-only): `/home/v/Projects/foss/L3_apps/teapummel_cloud` (MIT, `src/teapummel_cloud/domain/engine.py`, `docs/architecture.md`)

## 1. Core SLA Budget Gate (`sla_p99_budget_gate`)

Combines multi-protocol Tea contract assertions with Pummel Rust load-test p95/p99 latency budgets as an automated CI release gate.

### Evaluation Rules (`execute_evaluate_sla_budget`)

Inputs:
- `workspace_id`: tenant/project identifier
- `target_ref`: SUT URL or reference string
- `quantity`, `unit_value_zar_cents`: integer ZAR-cent exposure/value
- `metadata.p99_ms`: observed Pummel p99 latency in milliseconds (default `145`)

Deterministic verdict logic:
1. Compute `total_value = quantity * unit_value_zar_cents` and `savings_cents = (total_value * 75) // 100`.
2. Default: `status = "PASS"`, `risk_score = 12`.
3. Target risk-token check on lowercased `target_ref`:
   - Any of `("offshore", "unverified", "secret", "expired", "http://")` -> `status = "ACTION_REQUIRED"`, `risk_score = 78`.
4. Constitutional p99 latency ceiling:
   - If `p99_ms > 500`: `status = "ACTION_REQUIRED"`, `risk_score = 85` (`Pummel p99 latency <p99_ms>ms breaches 500ms constitutional SLA budget`).
   - Else: record `Tea contract + Pummel p99 latency (<p99_ms>ms <= 500ms) PASS`.

## 2. Orchestration Architecture

- Unified domain core consumed by three surfaces:
  - Litestar HTTP API (`:8000`)
  - Typer CLI (`teapummel_cloud doctor`, `teapummel_cloud evaluate --workspace-id <id> --target-ref <url>`)
  - FastMCP server (`:19110`)
- Infrastructure adapters invoke:
  - `tea` for multi-protocol contract assertions against `sut.yaml`
  - `pummel` for Rust load generation (`loadtests/pummel_smoke.yaml`)
  - `pc_observability` and `pc_saas_billing`

## 3. Commercial Reference Tier (`[INV-ZAR-CENTS]`)

- `tier_id`: `standard-sovereign`
- `monthly_zar_cents`: `490000` (R4,900.00 / mo)
- `monthly_usd_cents`: `27500` ($275.00 / mo)
- `gross_margin_bps`: `8500` (85.00%)

## 4. Pummel Integration Notes

- Add a CI release-gate mode (or threshold flag) enforcing `p99_ms <= 500` as a default constitutional ceiling alongside custom SLO thresholds.
- Emit structured pass/action-required JSON receipts so Tea assertions and Pummel latency telemetry share a single gate decision.
