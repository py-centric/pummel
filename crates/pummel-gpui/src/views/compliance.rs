//! Compliance  -  live FR/NFR matrix with group filters and audit totals.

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
use std::collections::BTreeSet;

fn item_tone(status: &str) -> StatusTone {
    match status {
        "pass" => StatusTone::Success,
        "warning" => StatusTone::Warning,
        _ => StatusTone::Danger,
    }
}

/// Render the constitutional compliance checklist and filter view tab.
pub fn render_compliance_view(
    view: &PummelRootView,
    cx: &mut Context<PummelRootView>,
) -> AnyElement {
    let tokens = resolve_from_theme(cx);

    let total = view.state.compliance_items.len();
    let passing = view
        .state
        .compliance_items
        .iter()
        .filter(|i| i.status == "pass")
        .count();
    let warnings = view
        .state
        .compliance_items
        .iter()
        .filter(|i| i.status == "warning")
        .count();
    let failing = total.saturating_sub(passing + warnings);

    let mut groups: Vec<String> = vec!["All".to_string()];
    let mut seen = BTreeSet::new();
    for item in &view.state.compliance_items {
        if seen.insert(item.group.clone()) {
            groups.push(item.group.clone());
        }
    }

    let mut filter_bar = div().flex().flex_wrap().gap(px(tokens.space_2));
    for group in &groups {
        let g = group.clone();
        let active = view.state.compliance_filter == *group;
        filter_bar = filter_bar.child(
            div()
                .id(SharedString::from(format!("cmp-filter-{group}")))
                .px(px(tokens.space_3))
                .py(px(tokens.space_1))
                .rounded(px(tokens.radius_full))
                .bg(if active {
                    tokens.primary_container
                } else {
                    tokens.surface_container
                })
                .border_1()
                .border_color(if active {
                    tokens.primary
                } else {
                    tokens.border_hairline
                })
                .text_color(if active {
                    tokens.primary
                } else {
                    tokens.text_secondary
                })
                .text_size(px(tokens.text_size_xs))
                .font_weight(gpui::FontWeight::MEDIUM)
                .cursor_pointer()
                .child(SharedString::from(group.clone()))
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.compliance_filter = g.clone();
                    cx.notify();
                })),
        );
    }

    let mut rows = div().flex().flex_col().gap(px(tokens.space_2));
    let mut rendered = 0usize;
    for item in &view.state.compliance_items {
        if view.state.compliance_filter != "All" && item.group != view.state.compliance_filter {
            continue;
        }
        rendered += 1;
        rows = rows.child(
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
                                        .text_size(px(tokens.text_size_xs))
                                        .text_color(tokens.text_muted)
                                        .child(SharedString::from(item.id.clone())),
                                )
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_sm))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(tokens.text_primary)
                                        .child(SharedString::from(item.title.clone())),
                                )
                                .child(
                                    div()
                                        .px(px(tokens.space_2))
                                        .py(px(1.0))
                                        .rounded(px(tokens.radius_sm))
                                        .bg(tokens.surface)
                                        .text_size(px(tokens.text_size_xs))
                                        .text_color(tokens.text_muted)
                                        .child(SharedString::from(item.category.clone())),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(tokens.text_size_xs))
                                .text_color(tokens.text_muted)
                                .child(SharedString::from(item.evidence.clone())),
                        ),
                )
                .child(
                    StatusBadge::new(item.status.to_uppercase(), item_tone(&item.status))
                        .size(BadgeSize::Small)
                        .dot(true),
                ),
        );
    }
    if rendered == 0 {
        rows = rows.child(
            div()
                .p(px(tokens.space_4))
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_muted)
                .child("No compliance items match the selected group."),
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
                    "Live FR / NFR Compliance Matrix",
                    format!(
                        "{passing} pass · {warnings} warning · {failing} fail across {total} checks"
                    ),
                ))
                .child(
                    action_button(&tokens, tokens.primary, tokens.primary_fg)
                        .id("btn-reaudit")
                        .child("Re-run Audit")
                        .on_click(cx.listener(|this, _ev, _win, cx| {
                            this.state.refresh_compliance();
                            cx.notify();
                        })),
                ),
        )
        .child(
            metric_grid(&tokens)
                .child(
                    MetricCard::new("Checks", format!("{total}"))
                        .icon("📋")
                        .tone(StatusTone::Primary)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Passing", format!("{passing}"))
                        .icon("✅")
                        .tone(StatusTone::Success)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Warnings", format!("{warnings}"))
                        .icon("⚠")
                        .tone(StatusTone::Warning)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Failing", format!("{failing}"))
                        .icon("⛔")
                        .tone(StatusTone::Danger)
                        .size(MetricCardSize::Compact),
                ),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(section_label(&tokens, "FILTER BY GROUP"))
                .child(filter_bar),
        )
        .child(panel(&tokens, tokens.space_4).child(rows))
        .into_any_element()
}
