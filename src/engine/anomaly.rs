use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Point-in-time telemetry observation evaluated by anomaly detection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TelemetrySample {
    pub elapsed_sec: u64,
    pub rps: f64,
    pub active_vus: usize,
    pub avg_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub fail_rate_pct: f64,
}

/// Threshold settings for detecting latency, throughput, and error-rate anomalies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyDetectorConfig {
    pub enabled: bool,
    pub z_score_threshold: f64,
    pub fail_rate_spike_pct: f64,
    pub min_baseline_samples: usize,
}

impl Default for AnomalyDetectorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            z_score_threshold: 2.5,
            fail_rate_spike_pct: 5.0,
            min_baseline_samples: 5,
        }
    }
}

/// Individual anomaly finding detected against rolling baseline telemetry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DetectedAnomaly {
    pub id: String,
    pub elapsed_sec: u64,
    pub metric: String,
    pub observed: f64,
    pub baseline_mean: f64,
    pub z_score: f64,
    pub severity: String,
    pub summary: String,
}

/// Aggregated anomaly analysis and grade produced after a run completes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostRunAnalysis {
    pub grade: String,
    pub total_requests: u64,
    pub total_failures: u64,
    pub fail_rate_pct: f64,
    pub avg_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub peak_rps: f64,
    pub anomaly_count: usize,
    pub recommendations: Vec<String>,
}

/// Detects latency (p95) and error-rate anomalies from a time-series of telemetry samples.
#[must_use]
pub fn analyze_telemetry_anomalies(
    samples: &[TelemetrySample],
    config: &AnomalyDetectorConfig,
) -> Vec<DetectedAnomaly> {
    if !config.enabled || samples.len() <= config.min_baseline_samples {
        return Vec::new();
    }

    let mut anomalies = Vec::new();
    let baseline = &samples[..samples.len() - 1];
    let latest = &samples[samples.len() - 1];

    let p95_values: Vec<f64> = baseline.iter().map(|s| s.p95_ms).collect();
    let mean = p95_values.iter().sum::<f64>() / (p95_values.len() as f64);
    let variance = p95_values
        .iter()
        .map(|v| {
            let d = v - mean;
            d * d
        })
        .sum::<f64>()
        / (p95_values.len() as f64);
    let std_dev = variance.sqrt().max(1.0);
    let z = (latest.p95_ms - mean) / std_dev;

    if z >= config.z_score_threshold {
        anomalies.push(DetectedAnomaly {
            id: format!("anom-{}", &Uuid::new_v4().to_string()[..8]),
            elapsed_sec: latest.elapsed_sec,
            metric: "p95-response-time".to_string(),
            observed: latest.p95_ms,
            baseline_mean: mean,
            z_score: z,
            severity: if z >= 4.0 { "critical" } else { "warning" }.to_string(),
            summary: format!(
                "p95 latency spiked to {:.1}ms (baseline {:.1}ms, z={:.2})",
                latest.p95_ms, mean, z
            ),
        });
    }

    if latest.fail_rate_pct >= config.fail_rate_spike_pct {
        anomalies.push(DetectedAnomaly {
            id: format!("anom-{}", &Uuid::new_v4().to_string()[..8]),
            elapsed_sec: latest.elapsed_sec,
            metric: "fail-rate".to_string(),
            observed: latest.fail_rate_pct,
            baseline_mean: 0.0,
            z_score: latest.fail_rate_pct,
            severity: if latest.fail_rate_pct >= 15.0 {
                "critical"
            } else {
                "warning"
            }
            .to_string(),
            summary: format!(
                "Failure rate elevated at {:.2}% (threshold {:.2}%)",
                latest.fail_rate_pct, config.fail_rate_spike_pct
            ),
        });
    }

    anomalies
}

/// Generates a post-run summary grade and actionable engineering recommendations.
#[must_use]
pub fn generate_post_run_analysis(
    total_requests: u64,
    total_failures: u64,
    samples: &[TelemetrySample],
    anomalies: &[DetectedAnomaly],
) -> PostRunAnalysis {
    let fail_rate_pct = if total_requests > 0 {
        (total_failures as f64 / total_requests as f64) * 100.0
    } else {
        0.0
    };
    let avg_ms = if samples.is_empty() {
        0.0
    } else {
        samples.iter().map(|s| s.avg_ms).sum::<f64>() / (samples.len() as f64)
    };
    let p95_ms = samples.iter().map(|s| s.p95_ms).fold(0.0_f64, f64::max);
    let p99_ms = samples.iter().map(|s| s.p99_ms).fold(0.0_f64, f64::max);
    let peak_rps = samples.iter().map(|s| s.rps).fold(0.0_f64, f64::max);

    let mut recommendations = Vec::new();
    if fail_rate_pct > 5.0 {
        recommendations.push(
            "Error rate exceeded 5%; inspect upstream rate-limits, connection pools, and timeouts."
                .to_string(),
        );
    } else if fail_rate_pct > 1.0 {
        recommendations.push(
            "Error rate exceeded 1%; review failing endpoint assertions and retry policies."
                .to_string(),
        );
    }
    if p99_ms > 1000.0 {
        recommendations.push(
            "Tail latency (p99 > 1000ms) indicates queuing or GC/DB lock contention under load."
                .to_string(),
        );
    }
    if !anomalies.is_empty() {
        recommendations.push(format!(
            "{} runtime anomalies detected; correlate with chaos hooks or resource saturation.",
            anomalies.len()
        ));
    }
    if recommendations.is_empty() {
        recommendations
            .push("All latency and error indicators stayed within healthy thresholds.".to_string());
    }

    let grade = if fail_rate_pct >= 10.0 || p99_ms >= 2500.0 {
        "F"
    } else if fail_rate_pct >= 5.0 || p99_ms >= 1500.0 {
        "D"
    } else if fail_rate_pct >= 2.0 || p95_ms >= 800.0 {
        "C"
    } else if fail_rate_pct >= 0.5 || p95_ms >= 400.0 || !anomalies.is_empty() {
        "B"
    } else {
        "A"
    };

    PostRunAnalysis {
        grade: grade.to_string(),
        total_requests,
        total_failures,
        fail_rate_pct,
        avg_ms,
        p95_ms,
        p99_ms,
        peak_rps,
        anomaly_count: anomalies.len(),
        recommendations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detects_p95_latency_spike() {
        let mut samples: Vec<TelemetrySample> = (1..=8)
            .map(|sec| TelemetrySample {
                elapsed_sec: sec,
                rps: 200.0,
                active_vus: 20,
                avg_ms: 25.0,
                p95_ms: 40.0 + (sec % 2) as f64,
                p99_ms: 60.0,
                fail_rate_pct: 0.1,
            })
            .collect();
        samples.push(TelemetrySample {
            elapsed_sec: 9,
            rps: 180.0,
            active_vus: 20,
            avg_ms: 140.0,
            p95_ms: 420.0,
            p99_ms: 650.0,
            fail_rate_pct: 0.2,
        });

        let anomalies = analyze_telemetry_anomalies(&samples, &AnomalyDetectorConfig::default());
        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].metric, "p95-response-time");
    }

    #[test]
    fn test_post_run_analysis_grading() {
        let samples = vec![TelemetrySample {
            elapsed_sec: 1,
            rps: 500.0,
            active_vus: 50,
            avg_ms: 15.0,
            p95_ms: 35.0,
            p99_ms: 60.0,
            fail_rate_pct: 0.0,
        }];
        let report = generate_post_run_analysis(5000, 0, &samples, &[]);
        assert_eq!(report.grade, "A");
    }
}
