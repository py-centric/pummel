//! Operations  -  scheduled load tests, webhook integrations, and delivery health.

use crate::PummelRootView;
use crate::components::{
    BadgeSize, MetricCard, MetricCardSize, StatusBadge, StatusTone, action_button, metric_grid,
    page, page_header, panel, section_label,
};
use crate::theme::resolve_from_theme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pummel::engine::scheduler::{ScheduleRecurrence, ScheduleStatus};
use pummel::engine::webhooks::WebhookProvider;

fn schedule_tone(status: ScheduleStatus) -> StatusTone {
    match status {
        ScheduleStatus::Scheduled => StatusTone::Success,
        ScheduleStatus::Completed => StatusTone::Primary,
        ScheduleStatus::Paused => StatusTone::Warning,
    }
}

/// Render scheduled runs and webhook integration controls view tab.
pub fn render_operations_view(
    view: &PummelRootView,
    cx: &mut Context<PummelRootView>,
) -> AnyElement {
    let tokens = resolve_from_theme(cx);

    let mut sched_list = div().flex().flex_col().gap(px(tokens.space_2));
    for s in &view.state.schedules {
        let sid = s.id.clone();
        sched_list = sched_list.child(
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
                                        .text_size(px(tokens.text_size_sm))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(tokens.text_primary)
                                        .child(SharedString::from(s.name.clone())),
                                )
                                .child(
                                    StatusBadge::new(
                                        format!("{:?}", s.recurrence),
                                        StatusTone::Primary,
                                    )
                                    .size(BadgeSize::Small),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(tokens.text_size_xs))
                                .text_color(tokens.text_muted)
                                .child(format!(
                                    "Next {} · {} runs",
                                    s.next_run_at.format("%Y-%m-%d %H:%M UTC"),
                                    s.run_count
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(tokens.space_3))
                        .child(
                            StatusBadge::new(format!("{:?}", s.status), schedule_tone(s.status))
                                .size(BadgeSize::Small)
                                .dot(true),
                        )
                        .child(
                            action_button(&tokens, tokens.error_container, tokens.error)
                                .id(SharedString::from(format!("del-sched-{}", s.id)))
                                .child("Delete")
                                .on_click(cx.listener(move |this, _ev, _win, cx| {
                                    this.state.delete_schedule(&sid);
                                    cx.notify();
                                })),
                        ),
                ),
        );
    }
    if view.state.schedules.is_empty() {
        sched_list = sched_list.child(
            div()
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_muted)
                .child("No scheduled runs yet. Add an hourly run to get started."),
        );
    }

    let mut hook_list = div().flex().flex_col().gap(px(tokens.space_2));
    for h in &view.state.webhooks {
        let hid = h.id.clone();
        hook_list = hook_list.child(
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
                                        .text_size(px(tokens.text_size_sm))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(tokens.text_primary)
                                        .child(SharedString::from(h.name.clone())),
                                )
                                .child(
                                    StatusBadge::new(
                                        format!("{:?}", h.provider),
                                        StatusTone::Primary,
                                    )
                                    .size(BadgeSize::Small),
                                ),
                        )
                        .child(
                            div()
                                .font_family(tokens.font_mono)
                                .text_size(px(tokens.text_size_xs))
                                .text_color(tokens.text_muted)
                                .child(SharedString::from(h.url.clone())),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(tokens.space_3))
                        .child(
                            StatusBadge::new(
                                if h.enabled { "Enabled" } else { "Disabled" },
                                if h.enabled {
                                    StatusTone::Success
                                } else {
                                    StatusTone::Neutral
                                },
                            )
                            .size(BadgeSize::Small)
                            .dot(true),
                        )
                        .child(
                            action_button(&tokens, tokens.error_container, tokens.error)
                                .id(SharedString::from(format!("del-hook-{}", h.id)))
                                .child("Delete")
                                .on_click(cx.listener(move |this, _ev, _win, cx| {
                                    this.state.delete_webhook(&hid);
                                    cx.notify();
                                })),
                        ),
                ),
        );
    }
    if view.state.webhooks.is_empty() {
        hook_list = hook_list.child(
            div()
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_muted)
                .child("No webhook integrations configured."),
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
                    "Operations",
                    "Scheduled load tests, outbound alerting, and delivery health (SQLite backed).",
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(tokens.space_2))
                        .child(
                            action_button(&tokens, tokens.primary, tokens.primary_fg)
                                .id("btn-add-schedule")
                                .child("+ Schedule Hourly Run")
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    let idx = this.state.schedules.len() + 1;
                                    this.state.add_schedule(
                                        format!("Hourly Smoke #{idx}"),
                                        ScheduleRecurrence::Hourly,
                                    );
                                    cx.notify();
                                })),
                        )
                        .child(
                            action_button(&tokens, tokens.accent, tokens.canvas)
                                .id("btn-add-webhook")
                                .child("+ Add Local Webhook")
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    let idx = this.state.webhooks.len() + 1;
                                    this.state.add_webhook(
                                        format!("Local Alert Hook #{idx}"),
                                        WebhookProvider::Generic,
                                        "http://127.0.0.1:9000/pummel-alerts".to_string(),
                                    );
                                    cx.notify();
                                })),
                        ),
                ),
        )
        .child(
            metric_grid(&tokens)
                .child(
                    MetricCard::new("Schedules", format!("{}", view.state.schedules.len()))
                        .icon("🗓")
                        .tone(StatusTone::Primary)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Webhooks", format!("{}", view.state.webhooks.len()))
                        .icon("🔔")
                        .tone(StatusTone::Neutral)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Deliveries", format!("{}", view.state.deliveries.len()))
                        .icon("📬")
                        .tone(StatusTone::Success)
                        .size(MetricCardSize::Compact),
                ),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(section_label(&tokens, "SCHEDULED LOAD TESTS"))
                .child(sched_list),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(section_label(&tokens, "WEBHOOK INTEGRATIONS & ALERTING"))
                .child(hook_list),
        )
        .into_any_element()
}
