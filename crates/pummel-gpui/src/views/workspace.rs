//! Scenario Workspace  -  template selection, YAML editing, validation, export, snapshots.

use crate::PummelRootView;
use crate::components::{
    BadgeSize, MetricCard, MetricCardSize, StatusBadge, StatusTone, action_button, metric_grid,
    mono_panel, page, page_header, panel, section_label,
};
use crate::theme::resolve_from_theme;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};

/// Render the primary scenario editor, template selector, and export controls view.
pub fn render_workspace_view(
    view: &PummelRootView,
    cx: &mut Context<PummelRootView>,
) -> AnyElement {
    let tokens = resolve_from_theme(cx);

    let mut template_bar = div().flex().flex_wrap().gap(px(tokens.space_2));
    for tpl in &view.state.templates {
        let tid = tpl.id.clone();
        let active = view.state.selected_template_id == tpl.id;
        template_bar = template_bar.child(
            div()
                .id(SharedString::from(format!("tpl-{}", tpl.id)))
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
                .child(SharedString::from(tpl.name.clone()))
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.load_template(&tid);
                    cx.notify();
                })),
        );
    }

    let mut export_bar = div().flex().flex_wrap().gap(px(tokens.space_2));
    for target in ["k6", "locust", "taurus", "postman", "goose"] {
        let active = view.state.export_target == target;
        export_bar = export_bar.child(
            div()
                .id(SharedString::from(format!("exp-{target}")))
                .px(px(tokens.space_3))
                .py(px(tokens.space_1))
                .rounded(px(tokens.radius_full))
                .bg(if active {
                    tokens.accent_container
                } else {
                    tokens.surface_container
                })
                .border_1()
                .border_color(if active {
                    tokens.accent
                } else {
                    tokens.border_hairline
                })
                .text_color(if active {
                    tokens.accent
                } else {
                    tokens.text_secondary
                })
                .text_size(px(tokens.text_size_xs))
                .font_weight(gpui::FontWeight::MEDIUM)
                .cursor_pointer()
                .child(SharedString::from(format!("Export {target}")))
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.set_export_target(target);
                    cx.notify();
                })),
        );
    }

    let mut snap_bar = div().flex().flex_wrap().gap(px(tokens.space_2));
    for snap in view.state.snapshots.iter().take(6) {
        let sid = snap.id.clone();
        snap_bar = snap_bar.child(
            div()
                .id(SharedString::from(format!("snap-{}", snap.id)))
                .px(px(tokens.space_3))
                .py(px(tokens.space_1))
                .rounded(px(tokens.radius_full))
                .bg(tokens.surface_container)
                .border_1()
                .border_color(tokens.border_hairline)
                .text_color(tokens.text_secondary)
                .text_size(px(tokens.text_size_xs))
                .cursor_pointer()
                .child(SharedString::from(format!("Restore: {}", snap.name)))
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.restore_snapshot(&sid);
                    cx.notify();
                })),
        );
    }
    if view.state.snapshots.is_empty() {
        snap_bar = snap_bar.child(
            div()
                .text_size(px(tokens.text_size_xs))
                .text_color(tokens.text_muted)
                .child("No snapshots yet."),
        );
    }

    let diag_text = if view.state.validation_messages.is_empty() {
        "No diagnostics have been produced yet.".to_string()
    } else {
        view.state.validation_messages.join("\n")
    };
    let export_preview: String = view
        .state
        .exported_preview
        .lines()
        .take(18)
        .collect::<Vec<_>>()
        .join("\n");

    let validation_tone = if view.state.validation_ok {
        StatusTone::Success
    } else {
        StatusTone::Danger
    };

    page(&tokens)
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .w_full()
                .child(page_header(
                    &tokens,
                    "Scenario Workspace",
                    format!(
                        "Editing {} · {} template{} available",
                        view.state.selected_template_id,
                        view.state.templates.len(),
                        if view.state.templates.len() == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(tokens.space_2))
                        .child(
                            action_button(
                                &tokens,
                                if view.state.validation_ok {
                                    tokens.success
                                } else {
                                    tokens.error
                                },
                                tokens.canvas,
                            )
                            .id("btn-validate")
                            .child("Dry-Run Validate")
                            .on_click(cx.listener(
                                |this, _ev, _win, cx| {
                                    this.state.validate_active_yaml();
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            action_button(&tokens, tokens.primary, tokens.primary_fg)
                                .id("btn-save-snap")
                                .child("Save Snapshot")
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    let idx = this.state.snapshots.len() + 1;
                                    this.state.save_snapshot(format!("Snapshot #{idx}"));
                                    cx.notify();
                                })),
                        ),
                ),
        )
        .child(
            metric_grid(&tokens)
                .child(
                    MetricCard::new("Templates", format!("{}", view.state.templates.len()))
                        .icon("🧩")
                        .tone(StatusTone::Primary)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Snapshots", format!("{}", view.state.snapshots.len()))
                        .icon("🗂")
                        .tone(StatusTone::Neutral)
                        .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new(
                        "Validation",
                        if view.state.validation_ok {
                            "PASS"
                        } else {
                            "FAIL"
                        },
                    )
                    .icon("✅")
                    .tone(validation_tone)
                    .size(MetricCardSize::Compact),
                )
                .child(
                    MetricCard::new("Export Target", view.state.export_target.clone())
                        .icon("📦")
                        .tone(StatusTone::Primary)
                        .size(MetricCardSize::Compact),
                ),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(section_label(&tokens, "STARTER TEMPLATES"))
                .child(template_bar),
        )
        .child(
            panel(&tokens, tokens.space_4)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_label(&tokens, "VALIDATION DIAGNOSTICS"))
                        .child(
                            StatusBadge::new(
                                if view.state.validation_ok {
                                    "Configuration valid"
                                } else {
                                    "Configuration invalid"
                                },
                                validation_tone,
                            )
                            .size(BadgeSize::Small)
                            .dot(true),
                        ),
                )
                .child(
                    div()
                        .p(px(tokens.space_3))
                        .rounded(px(tokens.radius_lg))
                        .bg(if view.state.validation_ok {
                            tokens.success_container
                        } else {
                            tokens.error_container
                        })
                        .text_color(if view.state.validation_ok {
                            tokens.success
                        } else {
                            tokens.error
                        })
                        .font_family(tokens.font_mono)
                        .text_size(px(tokens.text_size_xs))
                        .child(SharedString::from(diag_text)),
                )
                .child(section_label(&tokens, "SNAPSHOT HISTORY"))
                .child(snap_bar),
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
                        .child(section_label(&tokens, "SCENARIO YAML"))
                        .child(
                            mono_panel(&tokens)
                                .child(SharedString::from(view.state.active_yaml.clone())),
                        ),
                )
                .child(
                    panel(&tokens, tokens.space_4)
                        .flex_1()
                        .child(section_label(&tokens, "EXPORT TARGETS"))
                        .child(export_bar)
                        .child(section_label(&tokens, "PREVIEW"))
                        .child(mono_panel(&tokens).child(SharedString::from(export_preview))),
                ),
        )
        .into_any_element()
}
