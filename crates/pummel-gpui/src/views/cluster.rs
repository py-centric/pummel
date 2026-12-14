//! Cluster Overview  -  workers, quorum, auto-scale policy, and per-node telemetry.

use crate::PummelRootView;
use crate::components::{
    BadgeSize, MetricCard, MetricCardSize, StatusBadge, StatusTone, action_button, metric_grid,
    page, page_header, panel, progress_bar, section_label,
};
use crate::theme::resolve_from_theme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pummel::engine::distributed::WorkerStatus;

fn status_tone(status: WorkerStatus) -> StatusTone {
    match status {
        WorkerStatus::Ready => StatusTone::Success,
        WorkerStatus::Running => StatusTone::Primary,
        WorkerStatus::Degraded => StatusTone::Warning,
        WorkerStatus::Offline => StatusTone::Danger,
    }
}

/// Render the distributed worker cluster overview and auto-scale policy tab.
pub fn render_cluster_view(view: &PummelRootView, cx: &mut Context<PummelRootView>) -> AnyElement {
    let tokens = resolve_from_theme(cx);
    let workers = view.state.workers();
    let auto_scale = view.state.auto_scale_decision();
    let (quorum_ok, strategy, auto_scale_enabled) = {
        let c = view
            .state
            .control_plane
            .cluster
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        (c.quorum_satisfied(), c.shard_strategy, c.auto_scale.enabled)
    };

    let total_vus: usize = workers.iter().map(|w| w.assigned_vus).sum();
    let total_rps: f64 = workers.iter().map(|w| w.current_rps).sum();
    let healthy = workers
        .iter()
        .filter(|w| matches!(w.status, WorkerStatus::Ready | WorkerStatus::Running))
        .count();

    let mut worker_rows = div().flex().flex_col().gap(px(tokens.space_2));
    for w in &workers {
        let wid = w.id.clone();
        let cpu_color = if w.cpu_usage_pct >= 85.0 {
            tokens.error
        } else if w.cpu_usage_pct >= 65.0 {
            tokens.warning
        } else {
            tokens.success
        };

        worker_rows = worker_rows.child(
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
                                .flex()
                                .items_center()
                                .gap(px(tokens.space_2))
                                .child(
                                    div()
                                        .font_family(tokens.font_mono)
                                        .text_size(px(tokens.text_size_sm))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(tokens.text_primary)
                                        .child(SharedString::from(w.id.clone())),
                                )
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_xs))
                                        .text_color(tokens.text_muted)
                                        .child(format!("{} · {}", w.region, w.endpoint)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(tokens.space_4))
                                .text_size(px(tokens.text_size_xs))
                                .text_color(tokens.text_muted)
                                .child(format!("VUs {}", w.assigned_vus))
                                .child(format!("RPS {:.0}", w.current_rps))
                                .child(format!("p95 {:.0}ms", w.avg_latency_ms))
                                .child(format!("err {:.2}%", w.error_rate_pct)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(tokens.space_4))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(tokens.space_2))
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_xs))
                                        .text_color(tokens.text_muted)
                                        .child(format!("CPU {:.0}%", w.cpu_usage_pct)),
                                )
                                .child(progress_bar(&tokens, w.cpu_usage_pct as f32, cpu_color)),
                        )
                        .child(
                            StatusBadge::new(format!("{:?}", w.status), status_tone(w.status))
                                .size(BadgeSize::Small)
                                .dot(true),
                        )
                        .child(
                            action_button(&tokens, tokens.error_container, tokens.error)
                                .id(SharedString::from(format!("rm-{}", w.id)))
                                .child("Remove")
                                .on_click(cx.listener(move |this, _ev, _win, cx| {
                                    this.state.remove_worker(&wid);
                                    cx.notify();
                                })),
                        ),
                ),
        );
    }

    if workers.is_empty() {
        worker_rows = worker_rows.child(
            div()
                .p(px(tokens.space_6))
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_muted)
                .child("No worker nodes registered. Add a worker to begin distributing load."),
        );
    }

    page(&tokens)
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .w_full()
                .child(page_header(
                    &tokens,
                    "Cluster Overview",
                    format!(
                        "Quorum {} · shard strategy {:?} · {} of {} workers healthy",
                        if quorum_ok { "satisfied" } else { "degraded" },
                        strategy,
                        healthy,
                        workers.len()
                    ),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(tokens.space_2))
                        .child(
                            action_button(&tokens, tokens.primary, tokens.primary_fg)
                                .id("btn-add-worker")
                                .child("+ Add Worker")
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    this.state.add_worker("eu-west-1");
                                    cx.notify();
                                })),
                        )
                        .child(
                            action_button(&tokens, tokens.surface_container, tokens.text_primary)
                                .id("btn-toggle-shard")
                                .child("Shard Strategy")
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    this.state.toggle_shard_strategy();
                                    cx.notify();
                                })),
                        )
                        .child(
                            action_button(
                                &tokens,
                                if auto_scale_enabled {
                                    tokens.success_container
                                } else {
                                    tokens.surface_container
                                },
                                if auto_scale_enabled {
                                    tokens.success
                                } else {
                                    tokens.text_muted
                                },
                            )
                            .id("btn-toggle-autoscale")
                            .child(if auto_scale_enabled {
                                "Auto-Scale On"
                            } else {
                                "Auto-Scale Off"
                            })
                            .on_click(cx.listener(
                                |this, _ev, _win, cx| {
                                    this.state.toggle_auto_scale();
                                    cx.notify();
                                },
                            )),
                        ),
                ),
        )
        .child(
            metric_grid(&tokens)
                .child(
                    MetricCard::new("Quorum", if quorum_ok { "OK" } else { "DEGRADED" })
                        .icon("🛡")
                        .tone(if quorum_ok {
                            StatusTone::Success
                        } else {
                            StatusTone::Danger
                        })
                        .size(MetricCardSize::Standard),
                )
                .child(
                    MetricCard::new("Workers", format!("{}", workers.len()))
                        .unit("nodes")
                        .icon("🖧")
                        .tone(StatusTone::Primary)
                        .size(MetricCardSize::Standard),
                )
                .child(
                    MetricCard::new("Assigned VUs", format!("{total_vus}"))
                        .unit("VUs")
                        .icon("🎯")
                        .tone(StatusTone::Neutral)
                        .size(MetricCardSize::Standard),
                )
                .child(
                    MetricCard::new("Throughput", format!("{total_rps:.0}"))
                        .unit("rps")
                        .icon("⚡")
                        .tone(StatusTone::Success)
                        .size(MetricCardSize::Standard),
                ),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_label(&tokens, "AUTO-SCALE POLICY DECISION"))
                        .child(
                            StatusBadge::new(
                                format!("{:?}", auto_scale.action),
                                if auto_scale_enabled {
                                    StatusTone::Success
                                } else {
                                    StatusTone::Neutral
                                },
                            )
                            .size(BadgeSize::Small),
                        ),
                )
                .child(
                    div()
                        .text_size(px(tokens.text_size_sm))
                        .text_color(tokens.text_secondary)
                        .child(format!(
                            "Target {} workers · {}",
                            auto_scale.target_worker_count, auto_scale.reason
                        )),
                ),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_label(&tokens, "WORKER FLEET"))
                        .child(
                            div()
                                .text_size(px(tokens.text_size_xs))
                                .text_color(tokens.text_muted)
                                .child(format!("{} total", workers.len())),
                        ),
                )
                .child(worker_rows),
        )
        .into_any_element()
}
