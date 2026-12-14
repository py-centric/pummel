//! Telemetry  -  post-run grade, latency metrics, anomalies, recommendations, and logs.

use crate::PummelRootView;
use crate::components::{
    BadgeSize, MetricCard, MetricCardSize, Sparkline, StatusBadge, StatusTone, metric_grid, page,
    page_header, panel, section_label,
};
use crate::theme::resolve_from_theme;
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, px};
fn grade_tone(grade: &str) -> StatusTone {
    match grade {
        "A" | "A+" | "B" => StatusTone::Success,
        "C" => StatusTone::Warning,
        _ => StatusTone::Danger,
    }
}

fn severity_tone(severity: &str) -> StatusTone {
    let s = severity.to_ascii_lowercase();
    if s.contains("crit") || s.contains("high") {
        StatusTone::Danger
    } else if s.contains("warn") || s.contains("med") {
        StatusTone::Warning
    } else {
        StatusTone::Neutral
    }
}

/// Render real-time latency percentiles, anomaly alerts, and post-run recommendations.
pub fn render_telemetry_view(
    view: &PummelRootView,
    cx: &mut Context<PummelRootView>,
) -> AnyElement {
    let tokens = resolve_from_theme(cx);
    let analysis = view.state.post_run_analysis();
    let anomalies = view.state.anomalies();
    let samples = view.state.telemetry_samples();

    let p95_series: Vec<f32> = samples.iter().map(|s| s.p95_ms as f32).collect();
    let rps_series: Vec<f32> = samples.iter().map(|s| s.rps as f32).collect();

    let mut anomaly_rows = div().flex().flex_col().gap(px(tokens.space_2));
    for anomaly in &anomalies {
        anomaly_rows = anomaly_rows.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .p(px(tokens.space_3))
                .rounded(px(tokens.radius_lg))
                .bg(tokens.surface_container)
                .border_1()
                .border_color(tokens.border_hairline)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tokens.space_1))
                        .child(
                            div()
                                .text_size(px(tokens.text_size_sm))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(tokens.text_primary)
                                .child(SharedString::from(anomaly.summary.clone())),
                        )
                        .child(
                            div()
                                .text_size(px(tokens.text_size_xs))
                                .text_color(tokens.text_muted)
                                .child(format!(
                                    "{} at t+{}s · observed {:.1} vs baseline {:.1} · z={:.2}",
                                    anomaly.metric,
                                    anomaly.elapsed_sec,
                                    anomaly.observed,
                                    anomaly.baseline_mean,
                                    anomaly.z_score
                                )),
                        ),
                )
                .child(
                    StatusBadge::new(
                        anomaly.severity.to_uppercase(),
                        severity_tone(&anomaly.severity),
                    )
                    .size(BadgeSize::Small)
                    .dot(true),
                ),
        );
    }
    if anomalies.is_empty() {
        anomaly_rows = anomaly_rows.child(
            div()
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_muted)
                .child("No anomalies detected in the current telemetry window."),
        );
    }

    let mut rec_list = div().flex().flex_col().gap(px(tokens.space_2));
    for rec in &analysis.recommendations {
        rec_list = rec_list.child(
            div()
                .flex()
                .items_start()
                .gap(px(tokens.space_2))
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_secondary)
                .child(div().text_color(tokens.accent).child("→"))
                .child(SharedString::from(rec.clone())),
        );
    }
    if analysis.recommendations.is_empty() {
        rec_list = rec_list.child(
            div()
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_muted)
                .child("No recommendations. Run a scenario to generate analysis."),
        );
    }

    let mut log_list = div().flex().flex_col().gap(px(tokens.space_1));
    for entry in view.state.logs.iter().take(14) {
        let level_tone = match entry.level.to_ascii_lowercase().as_str() {
            "error" | "fatal" => tokens.error,
            "warn" | "warning" => tokens.warning,
            "info" => tokens.accent,
            _ => tokens.text_muted,
        };
        log_list = log_list.child(
            div()
                .flex()
                .items_center()
                .gap(px(tokens.space_3))
                .font_family(tokens.font_mono)
                .text_size(px(tokens.text_size_xs))
                .child(
                    div()
                        .text_color(tokens.text_muted)
                        .child(format!("[{}]", entry.timestamp)),
                )
                .child(
                    div()
                        .text_color(level_tone)
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(entry.level.to_uppercase()),
                )
                .child(
                    div()
                        .text_color(tokens.text_muted)
                        .child(format!("({})", entry.source)),
                )
                .child(
                    div()
                        .text_color(tokens.text_secondary)
                        .child(SharedString::from(entry.message.clone())),
                ),
        );
    }

    page(&tokens)
        .child(page_header(
            &tokens,
            "Telemetry & Post-Run Analysis",
            format!(
                "Grade {} · {} recorded replay session{} · {} anomaly alert{}",
                analysis.grade,
                view.state.sessions.len(),
                if view.state.sessions.len() == 1 {
                    ""
                } else {
                    "s"
                },
                anomalies.len(),
                if anomalies.len() == 1 { "" } else { "s" }
            ),
        ))
        .child(
            metric_grid(&tokens)
                .child(
                    MetricCard::new("Total Requests", format!("{}", analysis.total_requests))
                        .icon("📨")
                        .tone(StatusTone::Primary)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Fail Rate", format!("{:.2}", analysis.fail_rate_pct))
                        .unit("%")
                        .icon("⚠")
                        .tone(if analysis.fail_rate_pct > 1.0 {
                            StatusTone::Danger
                        } else {
                            StatusTone::Success
                        })
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Avg Latency", format!("{:.1}", analysis.avg_ms))
                        .unit("ms")
                        .icon("⏱")
                        .tone(StatusTone::Neutral)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("p95", format!("{:.1}", analysis.p95_ms))
                        .unit("ms")
                        .icon("📈")
                        .tone(StatusTone::Warning)
                        .size(MetricCardSize::Compact)
                        .sparkline(p95_series),
                )
                .child(
                    MetricCard::new("p99", format!("{:.1}", analysis.p99_ms))
                        .unit("ms")
                        .icon("📊")
                        .tone(StatusTone::Danger)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Peak RPS", format!("{:.0}", analysis.peak_rps))
                        .unit("rps")
                        .icon("⚡")
                        .tone(StatusTone::Success)
                        .size(MetricCardSize::Compact)
                        .sparkline(rps_series),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(tokens.space_4))
                .w_full()
                .child(
                    panel(&tokens, tokens.space_4)
                        .flex_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(section_label(&tokens, "RUN GRADE"))
                                .child(
                                    StatusBadge::new(
                                        format!("GRADE {}", analysis.grade),
                                        grade_tone(&analysis.grade),
                                    )
                                    .size(BadgeSize::Large)
                                    .dot(true),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(tokens.text_size_sm))
                                .text_color(tokens.text_secondary)
                                .child(format!(
                                    "{} failures across {} requests · peak {:.0} rps",
                                    analysis.total_failures,
                                    analysis.total_requests,
                                    analysis.peak_rps
                                )),
                        )
                        .child(
                            div().h(px(56.0)).w_full().child(
                                Sparkline::new(samples.iter().map(|s| s.rps as f32).collect())
                                    .color(tokens.accent)
                                    .height(56.0)
                                    .bar_width(4.0),
                            ),
                        ),
                )
                .child(
                    panel(&tokens, tokens.space_4)
                        .flex_1()
                        .child(section_label(&tokens, "RECOMMENDATIONS"))
                        .child(rec_list),
                ),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(section_label(&tokens, "ANOMALY ALERTS"))
                .child(anomaly_rows),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(section_label(&tokens, "EXECUTION LOGS & EVENT TIMELINE"))
                .child(log_list),
        )
        .into_any_element()
}
