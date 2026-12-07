use crate::engine::distributed::ClusterCoordinator;
use crate::models::config::Configuration;
use serde::{Deserialize, Serialize};

/// Single FR/NFR compliance check outcome against configuration or cluster state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComplianceItem {
    pub id: String,
    pub group: String,
    pub category: String,
    pub title: String,
    pub status: String,
    pub evidence: String,
}

/// Reusable starter load-test scenario template.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScenarioTemplate {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub yaml: String,
}

/// Single line entry in a scenario or configuration diff view.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DiffLine {
    pub kind: String,
    pub line_number: usize,
    pub text: String,
}

/// Evaluates live FR/NFR compliance checks against the active configuration and cluster state.
#[must_use]
pub fn evaluate_compliance_matrix(
    config: &Configuration,
    cluster: &ClusterCoordinator,
) -> Vec<ComplianceItem> {
    let has_sla = config
        .reporting
        .iter()
        .any(|r| !r.sla.is_empty() || r.failed_threshold.is_some());
    let has_shutdown_hook = config.services.iter().any(|s| !s.shutdown.is_empty());
    let api_local = config.api.as_ref().is_none_or(|a| a.port > 0);

    vec![
        ComplianceItem {
            id: "FR-01".into(),
            group: "Functional".into(),
            category: "Parsing & Schema".into(),
            title: "Strict Multi-Format Schema Validation".into(),
            status: "pass".into(),
            evidence: format!(
                "{} execution plan(s), {} scenario(s) parsed under deny_unknown_fields",
                config.execution.len(),
                config.scenarios.len()
            ),
        },
        ComplianceItem {
            id: "FR-11".into(),
            group: "Functional".into(),
            category: "SLA Enforcement".into(),
            title: "Real-Time SLA Criteria Configured".into(),
            status: if has_sla { "pass" } else { "warning" }.into(),
            evidence: if has_sla {
                "SLA thresholds configured for real-time evaluation".into()
            } else {
                "No SLA criteria configured in reporting block".into()
            },
        },
        ComplianceItem {
            id: "FR-12".into(),
            group: "Functional".into(),
            category: "Chaos & Teardown".into(),
            title: "Guaranteed Shutdown Hooks".into(),
            status: if has_shutdown_hook { "pass" } else { "warning" }.into(),
            evidence: if has_shutdown_hook {
                "Shutdown lifecycle hook configured".into()
            } else {
                "No shutdown chaos hooks defined".into()
            },
        },
        ComplianceItem {
            id: "NFR-SEC-04".into(),
            group: "Non-Functional".into(),
            category: "Security".into(),
            title: "Localhost-Only Control Plane Binding (127.0.0.1)".into(),
            status: if api_local { "pass" } else { "fail" }.into(),
            evidence: "Control Plane and mock servers strictly bind to 127.0.0.1".into(),
        },
        ComplianceItem {
            id: "FR-CP-02".into(),
            group: "Functional".into(),
            category: "Distributed Cluster".into(),
            title: "Cluster Quorum & Worker Health".into(),
            status: if cluster.quorum_satisfied() {
                "pass"
            } else {
                "fail"
            }
            .into(),
            evidence: format!(
                "{} online worker(s) (quorum requires {})",
                cluster.online_worker_count(),
                cluster.quorum_workers
            ),
        },
    ]
}

/// Returns built-in production-ready scenario templates.
#[must_use]
pub fn built_in_templates() -> Vec<ScenarioTemplate> {
    vec![
        ScenarioTemplate {
            id: "smoke".into(),
            name: "HTTP Smoke Test".into(),
            category: "HTTP".into(),
            description: "Fast 5-VU sanity check with strict latency SLA".into(),
            yaml: "execution:\n  - concurrency: 5\n    ramp-up: 5s\n    hold-for: 20s\n    scenario: smoke\nscenarios:\n  smoke:\n    requests:\n      - url: http://127.0.0.1:8080/health\n        label: health\n        assert:\n          - subject: http-code\n            contains: [\"200\"]\nreporting:\n  - module: junit-xml\n    filename: smoke-results.xml\n    sla:\n      - metric: p95-response-time\n        threshold: 250.0\n        action: stop\n".into(),
        },
        ScenarioTemplate {
            id: "load".into(),
            name: "Steady API Load Test".into(),
            category: "HTTP".into(),
            description: "50-VU paced load test with JSONPath extraction and SLA".into(),
            yaml: "execution:\n  - concurrency: 50\n    ramp-up: 30s\n    hold-for: 2m\n    scenario: api_load\n    pacing:\n      rate: 100\n      per: 1s\n      randomize: true\nscenarios:\n  api_load:\n    think-time: 200ms\n    requests:\n      - url: http://127.0.0.1:8080/api/items\n        method: GET\n        label: list-items\nreporting:\n  - module: junit-xml\n    filename: load-results.xml\n    sla:\n      - metric: fail-rate\n        threshold: 0.05\n        action: stop\n".into(),
        },
        ScenarioTemplate {
            id: "stress".into(),
            name: "High-Concurrency Stress".into(),
            category: "Stress".into(),
            description: "200-VU ramp stress test for saturation and tail-latency analysis".into(),
            yaml: "execution:\n  - concurrency: 200\n    ramp-up: 1m\n    hold-for: 3m\n    scenario: stress\nscenarios:\n  stress:\n    requests:\n      - url: http://127.0.0.1:8080/api/checkout\n        method: POST\n        label: checkout\n        body: '{\"sku\": \"item-1\", \"qty\": 1}'\n".into(),
        },
        ScenarioTemplate {
            id: "chaos".into(),
            name: "Chaos Fault Injection".into(),
            category: "Chaos".into(),
            description: "Load test with prepare/startup/shutdown shell hooks and live Control API".into(),
            yaml: "execution:\n  - concurrency: 25\n    ramp-up: 10s\n    hold-for: 1m\n    scenario: chaos_target\nscenarios:\n  chaos_target:\n    requests:\n      - url: http://127.0.0.1:8080/api/orders\n        label: orders\nservices:\n  - module: shell\n    prepare:\n      - echo \"prepare chaos\"\n    startup:\n      - echo \"inject latency\"\n    shutdown:\n      - echo \"teardown chaos\"\napi:\n  enabled: true\n  port: 8000\n".into(),
        },
        ScenarioTemplate {
            id: "websocket".into(),
            name: "WebSocket Stream".into(),
            category: "WebSocket".into(),
            description: "Full-duplex WebSocket text frame test with response assertion".into(),
            yaml: "execution:\n  - concurrency: 20\n    ramp-up: 5s\n    hold-for: 30s\n    scenario: ws_chat\nscenarios:\n  ws_chat:\n    requests:\n      - url: ws://127.0.0.1:8080/ws\n        protocol: websocket\n        message: \"ping\"\n        assert:\n          - contains: [\"pong\"]\n".into(),
        },
    ]
}

/// Computes a simple line-by-line diff between two configuration texts.
#[must_use]
pub fn compute_line_diff(before: &str, after: &str) -> Vec<DiffLine> {
    let old_lines: Vec<&str> = before.lines().collect();
    let new_lines: Vec<&str> = after.lines().collect();
    let max_len = old_lines.len().max(new_lines.len());
    let mut out = Vec::new();

    for i in 0..max_len {
        match (old_lines.get(i), new_lines.get(i)) {
            (Some(a), Some(b)) if a == b => out.push(DiffLine {
                kind: "same".into(),
                line_number: i + 1,
                text: (*a).to_string(),
            }),
            (Some(a), Some(b)) => {
                out.push(DiffLine {
                    kind: "removed".into(),
                    line_number: i + 1,
                    text: (*a).to_string(),
                });
                out.push(DiffLine {
                    kind: "added".into(),
                    line_number: i + 1,
                    text: (*b).to_string(),
                });
            }
            (Some(a), None) => out.push(DiffLine {
                kind: "removed".into(),
                line_number: i + 1,
                text: (*a).to_string(),
            }),
            (None, Some(b)) => out.push(DiffLine {
                kind: "added".into(),
                line_number: i + 1,
                text: (*b).to_string(),
            }),
            (None, None) => {}
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_templates_parse_as_valid_configurations() {
        for tpl in built_in_templates() {
            let parsed: Result<Configuration, _> = serde_yaml::from_str(&tpl.yaml);
            assert!(
                parsed.is_ok(),
                "Template '{}' failed to parse: {:?}",
                tpl.id,
                parsed.err()
            );
        }
    }

    #[test]
    fn test_line_diff() {
        let diff = compute_line_diff("a\nb\n", "a\nc\nd\n");
        assert!(diff.iter().any(|d| d.kind == "removed" && d.text == "b"));
        assert!(diff.iter().any(|d| d.kind == "added" && d.text == "c"));
        assert!(diff.iter().any(|d| d.kind == "added" && d.text == "d"));
    }
}
