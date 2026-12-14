mod common;

use ::goose::metrics::{GooseRequestMetricAggregate, GooseRequestMetricTimingData};
use ::goose::prelude::*;
use pummel::engine::PummelError;
use pummel::engine::goose;
use pummel::engine::pacing::PacingEngine;
use pummel::engine::reporting::{CliSummary, Reporter, percentile};
use pummel::engine::sla::{SlaEngine, SlaResult};
use pummel::engine::validation::validate_env_refs;
use pummel::exporter::taurus::validate_taurus_compatibility;
use pummel::models::config::{
    AssertionDefinition, Configuration, DetailedRequest, ExecutionPlan, HTTPRequestDefinition,
    HttpMethod, PacingConfig, ReportingDefinition, ScenarioDefinition, SlaAction, SlaCriterion,
    SlaMetric,
};
use pummel::normalizer::{SchemaNormalizer, ShorthandConfiguration};
use pummel::parser::toml::TomlParser;
use pummel::parser::yaml::YamlParser;
use pummel::translator::StateTranslator;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use tempfile::NamedTempFile;

fn ac_base_config(addr: std::net::SocketAddr) -> Configuration {
    let mut scenarios = HashMap::new();
    scenarios.insert(
        "smoke".to_string(),
        ScenarioDefinition {
            requests: vec![HTTPRequestDefinition::Detailed(Box::new(DetailedRequest {
                url: format!("http://{}/", addr),
                method: Some(HttpMethod::Get),
                headers: None,
                body: None,
                label: None,
                body_file: None,
                timeout: None,
                on_start: false,
                think_time: None,
                extract_jsonpath: None,
                extract_regexp: None,
                extract_xpath: None,
                assert: vec![AssertionDefinition {
                    contains: vec!["Hello".to_string()],
                    subject: "body".to_string(),
                    regexp: false,
                    not: false,
                }],
                protocol: None,
                message: None,
                method_name: None,
                grpc_mode: None,
                messages: vec![],
                execute_if: None,
                loop_while: None,
            }))],
            weight: 1,
            think_time: None,
            data_sources: None,
            headers: None,
        },
    );
    Configuration {
        execution: vec![ExecutionPlan {
            concurrency: 5,
            ramp_up: "0s".to_string(),
            hold_for: "1s".to_string(),
            scenario: "smoke".to_string(),
            throughput: None,
            steps: None,
            pacing: None,
        }],
        scenarios,
        reporting: vec![],
        services: vec![],
        api: None,
        cordon: None,
    }
}

/// AC1: Taurus/YAML and shorthand scenario parsing & validation.
#[tokio::test]
async fn ac1_yaml_shorthand_parsing_and_validation() {
    let addr = common::start_mock_server().await;

    // YAML scenario parsing (Taurus-compatible YAML).
    let yaml = format!(
        r#"
execution:
- concurrency: 5
  ramp-up: 0s
  hold-for: 1s
  scenario: smoke

scenarios:
  smoke:
    requests:
    - http://{}/
 "#,
        addr
    );
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "{}", yaml).unwrap();
    let config = YamlParser::parse(file.path()).unwrap();
    assert_eq!(config.execution.len(), 1);
    assert_eq!(config.execution[0].concurrency, 5);
    assert!(config.scenarios.contains_key("smoke"));

    // Taurus compatibility validation.
    assert!(validate_taurus_compatibility(&config).is_ok());

    // JSON scenario parsing.
    let json = serde_json::to_string(&config).unwrap();
    let mut json_file = NamedTempFile::new().unwrap();
    writeln!(json_file, "{}", json).unwrap();
    let parsed_back = pummel::parser::json::JsonParser::parse(json_file.path()).unwrap();
    assert_eq!(parsed_back.execution[0].concurrency, 5);

    // TOML shorthand parsing via parser + normalizer.
    let toml_content = format!(
        r#"
[execution]
concurrency = 2
scenario = "shorthand"

[scenarios.shorthand]
requests = ["http://{}/"]
 "#,
        addr
    );
    let shorthand: ShorthandConfiguration = toml::from_str(&toml_content).unwrap();
    let normalized = SchemaNormalizer::normalize_shorthand(shorthand);
    assert_eq!(normalized.execution[0].concurrency, 2);
    assert!(normalized.scenarios.contains_key("shorthand"));

    // State translation succeeds for a valid normalized config.
    let attack = StateTranslator::translate(&normalized, None, None)
        .await
        .unwrap();
    let _ = attack;
}

/// AC2: virtual-user concurrency, pacing, and SLA threshold evaluation.
#[tokio::test]
async fn ac2_concurrency_pacing_sla_evaluation() {
    let addr = common::start_mock_server().await;
    let mut config = ac_base_config(addr);

    // Pacing: fixed rate 10 per 1s => 100ms delay.
    let pacing = PacingConfig {
        rate: 10,
        per: "1s".to_string(),
        randomize: false,
    };
    let delay = PacingEngine::calculate_delay(&pacing);
    assert_eq!(delay.as_millis(), 100);

    // Zero rate => zero delay (fail-closed, no division by zero).
    let zero = PacingConfig {
        rate: 0,
        per: "1s".to_string(),
        randomize: false,
    };
    assert_eq!(PacingEngine::calculate_delay(&zero).as_millis(), 0);

    config.execution[0].pacing = Some(pacing.clone());

    // SLA criteria: fail-rate and avg-response-time thresholds.
    let criteria = vec![
        SlaCriterion {
            metric: SlaMetric::FailRate,
            threshold: 0.1,
            subject: None,
            duration: None,
            action: SlaAction::Stop,
        },
        SlaCriterion {
            metric: SlaMetric::AvgResponseTime,
            threshold: 5000.0,
            subject: None,
            duration: None,
            action: SlaAction::Warn,
        },
    ];

    let result = goose::run_attack(config).await;
    assert!(result.is_ok());

    // Post-run SLA evaluation against empty metrics (no requests) stays closed.
    let empty_stats = ::goose::metrics::GooseMetrics::default();
    let results = SlaEngine::evaluate(&criteria, &empty_stats);
    assert_eq!(results.len(), 2);
    assert!(results[0].passed); // fail-rate 0 <= 0.1
    assert!(results[1].passed); // avg 0 <= 5000

    // Breach with Stop action is closed as an error.
    let breaching = vec![SlaResult {
        metric: SlaMetric::FailRate,
        actual: 0.5,
        threshold: 0.1,
        passed: false,
        action: SlaAction::Stop,
        subject: None,
    }];
    let err = SlaEngine::check_breaches(&breaching);
    assert!(err.is_err());
    assert!(matches!(err, Err(PummelError::SlaViolation { .. })));
}

/// AC3: latency percentile and metrics aggregation accuracy.
#[test]
fn ac3_latency_percentile_aggregation_accuracy() {
    // 30 requests: ten each at 100ms, 200ms, 300ms.
    let mut times = BTreeMap::new();
    times.insert(100, 10);
    times.insert(200, 10);
    times.insert(300, 10);
    let timing = GooseRequestMetricTimingData {
        counter: 30,
        total_time: 6000,
        minimum_time: 100,
        maximum_time: 300,
        times,
    };
    let agg = GooseRequestMetricAggregate {
        path: "/api/items".to_string(),
        method: GooseMethod::Get,
        raw_data: timing,
        coordinated_omission_data: None,
        status_code_counts: HashMap::new(),
        success_count: 27,
        fail_count: 3,
        load_test_hash: 0,
    };

    let mut metrics = ::goose::metrics::GooseMetrics::default();
    metrics.duration = 10;
    metrics.maximum_users = 5;
    metrics.requests.insert("/api/items".to_string(), agg);

    // Percentile aggregation accuracy.
    assert!((percentile(&metrics.requests["/api/items"].raw_data.times, 90.0) - 300.0).abs() < 0.1);
    assert!((percentile(&metrics.requests["/api/items"].raw_data.times, 50.0) - 200.0).abs() < 0.1);

    // SLA percentile evaluation against metrics.
    let criteria = vec![
        SlaCriterion {
            metric: SlaMetric::P90ResponseTime,
            threshold: 350.0,
            subject: Some("/api/items".to_string()),
            duration: None,
            action: SlaAction::Warn,
        },
        SlaCriterion {
            metric: SlaMetric::P95ResponseTime,
            threshold: 350.0,
            subject: None,
            duration: None,
            action: SlaAction::Warn,
        },
        SlaCriterion {
            metric: SlaMetric::P99ResponseTime,
            threshold: 350.0,
            subject: None,
            duration: None,
            action: SlaAction::Warn,
        },
        SlaCriterion {
            metric: SlaMetric::FailRate,
            threshold: 0.1,
            subject: None,
            duration: None,
            action: SlaAction::Warn,
        },
        SlaCriterion {
            metric: SlaMetric::Throughput,
            threshold: 0.0,
            subject: None,
            duration: None,
            action: SlaAction::Warn,
        },
    ];
    let results = SlaEngine::evaluate(&criteria, &metrics);
    assert_eq!(results.len(), 5);
    assert!(results[0].passed); // P90 = 300 <= 350
    assert!(results[1].passed); // P95 = 300 <= 350
    assert!(results[2].passed); // P99 = 300 <= 350
    assert!((results[3].actual - 0.1).abs() < 0.01); // 3 fails / 30 = 0.1
    assert!((results[4].actual - 3000.0).abs() < 0.01); // 30 total requests / (10ms / 1000) = 3000.0 RPS

    // CliSummary aggregation accuracy.
    let summary = CliSummary::from_metrics(&metrics);
    assert_eq!(summary.total_requests, 30);
    assert_eq!(summary.total_failures, 3);
    assert_eq!(summary.duration_secs, 10);
    assert_eq!(summary.endpoints.len(), 1);
    assert!((summary.endpoints[0].avg_response_time_ms - 200.0).abs() < 0.1);
    assert!((summary.endpoints[0].p95_response_time_ms - 300.0).abs() < 0.1);
    assert!((summary.endpoints[0].p99_response_time_ms - 300.0).abs() < 0.1);
}

/// AC4: deterministic report / JSON serialization output.
#[test]
fn ac4_deterministic_report_and_json_serialization() {
    let mut scenarios = HashMap::new();
    scenarios.insert(
        "deterministic".to_string(),
        ScenarioDefinition {
            requests: vec![HTTPRequestDefinition::Simple(
                "http://localhost:8080/health".to_string(),
            )],
            weight: 1,
            think_time: Some("100ms".to_string()),
            data_sources: None,
            headers: None,
        },
    );
    let config = Configuration {
        execution: vec![ExecutionPlan {
            concurrency: 3,
            ramp_up: "0s".to_string(),
            hold_for: "5s".to_string(),
            scenario: "deterministic".to_string(),
            throughput: None,
            steps: None,
            pacing: None,
        }],
        scenarios,
        reporting: vec![ReportingDefinition {
            module: "junit-xml".to_string(),
            filename: Some("report.xml".to_string()),
            ..ReportingDefinition::default()
        }],
        services: vec![],
        api: None,
        cordon: None,
    };

    // JSON serialization is deterministic across repeated serializations.
    let first = serde_json::to_string_pretty(&config).unwrap();
    let second = serde_json::to_string_pretty(&config).unwrap();
    assert_eq!(first, second);

    // Round-trip JSON preserves structure.
    let roundtrip: Configuration = serde_json::from_str(&first).unwrap();
    assert_eq!(roundtrip.execution[0].concurrency, 3);
    assert_eq!(roundtrip.scenarios.len(), 1);
    assert_eq!(roundtrip.reporting.len(), 1);

    // JUnit report generation produces deterministic XML output.
    let temp_file = NamedTempFile::new().unwrap();
    let junit_def = ReportingDefinition {
        module: "junit-xml".to_string(),
        filename: Some(temp_file.path().to_string_lossy().to_string()),
        ..ReportingDefinition::default()
    };
    let empty_metrics = ::goose::metrics::GooseMetrics::default();
    let reporter = pummel::engine::reporting::JUnitReporter;
    assert!(reporter.report(&junit_def, &empty_metrics).is_ok());
    let xml = std::fs::read_to_string(temp_file.path()).unwrap();
    assert!(xml.contains("<testsuites>"));
    assert!(xml.contains("</testsuites>"));

    // Non-matching module early-exits with Ok (deterministic no-op).
    let ignore_def = ReportingDefinition {
        module: "other".to_string(),
        ..ReportingDefinition::default()
    };
    assert!(reporter.report(&ignore_def, &empty_metrics).is_ok());

    // Sensitive env var references are detected (fail-closed signal).
    let mut bad = HashMap::new();
    bad.insert(
        "leaky".to_string(),
        ScenarioDefinition {
            requests: vec![HTTPRequestDefinition::Simple(
                "https://${env.AWS_SECRET_KEY}.example.com/api".to_string(),
            )],
            weight: 1,
            think_time: None,
            data_sources: None,
            headers: None,
        },
    );
    let leaky_config = Configuration {
        execution: vec![],
        scenarios: bad,
        reporting: vec![],
        services: vec![],
        api: None,
        cordon: None,
    };
    let warnings = validate_env_refs(&leaky_config);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("AWS_SECRET_KEY"));
}

/// AC5: malformed scenario / invalid URL / zero-duration fail-closed error handling.
#[tokio::test]
async fn ac5_malformed_invalid_zero_duration_fail_closed() {
    // Malformed YAML fails to parse (Serde error, fail-closed).
    let mut bad_yaml = NamedTempFile::new().unwrap();
    writeln!(bad_yaml, "execution: [unclosed").unwrap();
    let res = YamlParser::parse(bad_yaml.path());
    assert!(res.is_err());
    assert!(matches!(res, Err(PummelError::Serde { .. })));

    // Malformed TOML fails to parse.
    let mut bad_toml = NamedTempFile::new().unwrap();
    writeln!(bad_toml, "invalid toml = =").unwrap();
    let res = TomlParser::parse(bad_toml.path());
    assert!(res.is_err());
    assert!(matches!(res, Err(PummelError::Serde { .. })));

    // Deny unknown fields: malformed scenario config is rejected.
    let unknown: Result<Configuration, _> =
        serde_yaml::from_str("execution: []\nscenarios: {}\nbad_field: true");
    assert!(unknown.is_err());

    // Missing file is an IO error (fail-closed).
    let missing = YamlParser::parse(std::path::Path::new("/nonexistent/scenario.yaml"));
    assert!(matches!(missing, Err(PummelError::Io { .. })));

    // Zero-duration SLA throughput evaluation stays closed at 0.0.
    let empty_stats = ::goose::metrics::GooseMetrics::default();
    let criteria = vec![SlaCriterion {
        metric: SlaMetric::Throughput,
        threshold: 10.0,
        subject: None,
        duration: None,
        action: SlaAction::Warn,
    }];
    let results = SlaEngine::evaluate(&criteria, &empty_stats);
    assert!((results[0].actual - 0.0).abs() < 0.01);

    // Invalid concurrency/duration YAML fails closed in parsing.
    let bad_dur: Result<Configuration, _> = serde_yaml::from_str(
        "execution:\n- concurrency: not_a_number\n  scenario: smoke\nscenarios: {}\n",
    );
    assert!(bad_dur.is_err());

    // Malformed JSON scenario fails closed with Serde error.
    let mut bad_json = NamedTempFile::new().unwrap();
    writeln!(bad_json, "{{\"execution\": [broken").unwrap();
    let bad_json_res = pummel::parser::json::JsonParser::parse(bad_json.path());
    assert!(matches!(bad_json_res, Err(PummelError::Serde { .. })));
}
