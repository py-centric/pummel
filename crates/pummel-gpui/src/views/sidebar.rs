//! Workspace Sidebar  -  Sessions, Projects, Scenarios (Expanded & Collapsed)

use crate::PummelRootView;
use crate::components::{BadgeSize, GlassSurfaceCard, GlassVariant, StatusBadge, StatusTone};
use crate::design_tokens::PummelDesignTokens;
use crate::state::ActiveTab;
use crate::theme::resolve_from_theme;
use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, PathPromptOptions,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use pummel::engine::projects::SessionRunStatus;

/// Glass card base used for clickable rows (GlassSurfaceCard is presentational only).
fn glass_row(tokens: &PummelDesignTokens, active: bool) -> Div {
    let border = if active {
        tokens.primary
    } else {
        tokens.glass_border
    };
    div()
        .flex()
        .flex_col()
        .gap(px(tokens.space_1))
        .w_full()
        .p(px(tokens.space_3))
        .rounded(px(tokens.radius_lg))
        .bg(if active {
            tokens.glass_3
        } else {
            tokens.glass_1
        })
        .border_1()
        .border_color(border)
}

/// Small pill-styled action button.
fn action_pill(tokens: &PummelDesignTokens, bg: gpui::Rgba, fg: gpui::Rgba) -> Div {
    div()
        .flex()
        .items_center()
        .px(px(tokens.space_2))
        .py(px(2.0))
        .rounded(px(tokens.radius_sm))
        .bg(bg)
        .text_color(fg)
        .text_size(px(tokens.text_size_xs))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .cursor_pointer()
}

/// Render the left workspace sidebar (expanded) listing sessions, projects, and scenarios.
pub fn render_workspace_sidebar(
    view: &PummelRootView,
    cx: &mut Context<PummelRootView>,
) -> AnyElement {
    let tokens = resolve_from_theme(cx);

    let active_session_id = view.state.active_session_id.clone();
    let attached_ids: Vec<String> = view
        .state
        .active_session()
        .map(|s| s.project_ids.clone())
        .unwrap_or_default();

    // 1. Sessions Section
    let mut session_rows = div().flex().flex_col().gap(px(tokens.space_2));
    for sess in &view.state.workspace_sessions {
        let sid = sess.id.clone();
        let is_active = sess.id == active_session_id;
        let (badge_text, badge_tone) = match sess.run_status {
            SessionRunStatus::Idle => ("IDLE", StatusTone::Neutral),
            SessionRunStatus::Running => ("RUN", StatusTone::Success),
            SessionRunStatus::Completed => ("OK", StatusTone::Success),
            SessionRunStatus::Aborted => ("STOP", StatusTone::Warning),
            SessionRunStatus::Failed => ("ERR", StatusTone::Danger),
        };

        session_rows = session_rows.child(
            glass_row(&tokens, is_active)
                .id(SharedString::from(format!("session-row-{sid}")))
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(tokens.text_size_sm))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(tokens.text_primary)
                                .child(SharedString::from(format!(
                                    "{} ({} projects)",
                                    sess.name,
                                    sess.project_ids.len()
                                ))),
                        )
                        .child(
                            StatusBadge::new(badge_text, badge_tone)
                                .size(BadgeSize::Small)
                                .dot(true),
                        ),
                )
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.switch_session(&sid);
                    this.state.active_tab = ActiveTab::Workspace;
                    cx.notify();
                })),
        );
    }

    // 2. Registered Projects Section (Multi-Project Roots)
    let mut project_rows = div().flex().flex_col().gap(px(tokens.space_2));
    for proj in &view.state.projects {
        let pid = proj.id.clone();
        let pid_focus = proj.id.clone();
        let is_attached = attached_ids.contains(&proj.id);
        let is_focused = view.state.active_project_id.as_ref() == Some(&proj.id);
        project_rows = project_rows.child(
            glass_row(&tokens, is_focused)
                .id(SharedString::from(format!("project-row-{pid}")))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.active_project_id = Some(pid_focus.clone());
                    this.state.attach_project_to_active_session(&pid_focus);
                    this.state.active_tab = ActiveTab::Workspace;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(tokens.text_size_base))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(tokens.text_primary)
                                .child(SharedString::from(proj.name.clone())),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(tokens.space_2))
                                .child(
                                    StatusBadge::new(
                                        if is_attached { "Attached" } else { "Detached" },
                                        if is_attached {
                                            StatusTone::Success
                                        } else {
                                            StatusTone::Neutral
                                        },
                                    )
                                    .size(BadgeSize::Small)
                                    .dot(true),
                                )
                                .child(
                                    action_pill(
                                        &tokens,
                                        if is_attached {
                                            tokens.surface_container
                                        } else {
                                            tokens.primary
                                        },
                                        if is_attached {
                                            tokens.text_muted
                                        } else {
                                            tokens.primary_fg
                                        },
                                    )
                                    .id(SharedString::from(format!("project-toggle-{pid}")))
                                    .child(SharedString::from(if is_attached {
                                        "Detach"
                                    } else {
                                        "Attach"
                                    }))
                                    .on_click(cx.listener(
                                        move |this, _ev, _win, cx| {
                                            if is_attached {
                                                this.state.detach_project_from_active_session(&pid);
                                            } else {
                                                this.state.attach_project_to_active_session(&pid);
                                            }
                                            cx.notify();
                                        },
                                    )),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_size(px(tokens.text_size_xs))
                        .text_color(tokens.text_muted)
                        .child(SharedString::from(proj.root_path.clone())),
                ),
        );
    }

    // 3. Auto-Discovered Scenarios Across Active Session's Project Roots
    let mut scenario_rows = div().flex().flex_col().gap(px(tokens.space_1));
    for sc in view.state.discovered_scenarios.iter().take(12) {
        let abs = sc.absolute_path.clone();
        scenario_rows = scenario_rows.child(
            glass_row(&tokens, false)
                .id(SharedString::from(format!(
                    "scenario-row-{}",
                    sc.absolute_path
                )))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.load_discovered_scenario(&abs);
                    this.state.active_tab = ActiveTab::Workspace;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(tokens.space_1))
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_sm))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(tokens.text_primary)
                                        .child(SharedString::from(sc.relative_path.clone())),
                                )
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_xs))
                                        .text_color(tokens.text_muted)
                                        .child(SharedString::from(format!(
                                            "{} · {}",
                                            sc.project_name, sc.absolute_path
                                        ))),
                                ),
                        )
                        .child(
                            StatusBadge::new("YAML", StatusTone::Primary).size(BadgeSize::Small),
                        ),
                ),
        );
    }

    div()
        .id("workspace-sidebar-scroll")
        .flex()
        .flex_col()
        .w_full()
        .h_full()
        .p(px(tokens.space_3))
        .gap(px(tokens.space_4))
        .overflow_y_scroll()
        .bg(tokens.surface)
        .child(
            // Sessions Section
            GlassSurfaceCard::new()
                .title("Sessions")
                .variant(GlassVariant::Level2)
                .padding(tokens.space_3)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tokens.space_2))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_xs))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(tokens.text_muted)
                                        .child("WORKSPACE SESSIONS"),
                                )
                                .child(
                                    action_pill(&tokens, tokens.primary, tokens.primary_fg)
                                        .id("btn-new-session")
                                        .child("+ New Session")
                                        .on_click(cx.listener(|this, _ev, _win, cx| {
                                            let idx = this.state.workspace_sessions.len() + 1;
                                            let ids: Vec<String> = this
                                                .state
                                                .projects
                                                .iter()
                                                .map(|p| p.id.clone())
                                                .collect();
                                            this.state.create_workspace_session(
                                                format!("Session #{idx}"),
                                                ids,
                                            );
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(session_rows),
                ),
        )
        .child(
            // Projects Section
            GlassSurfaceCard::new()
                .title("Projects")
                .variant(GlassVariant::Level2)
                .padding(tokens.space_3)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tokens.space_2))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_xs))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(tokens.text_muted)
                                        .child("REGISTERED PROJECTS"),
                                )
                                .child(
                                    action_pill(&tokens, tokens.success, tokens.canvas)
                                        .id("btn-add-project")
                                        .child("+ Add Folder")
                                        .on_click(cx.listener(|_this, _ev, _win, cx| {
                                            let receiver = cx.prompt_for_paths(PathPromptOptions {
                                                files: false,
                                                directories: true,
                                                multiple: true,
                                                prompt: Some(SharedString::from(
                                                    "Select Pummel Project Folder(s)",
                                                )),
                                            });
                                            cx.spawn(async move |this, cx| {
                                                if let Ok(Ok(Some(paths))) = receiver.await {
                                                    let _ = this.update(cx, |root, cx| {
                                                        for path in paths {
                                                            root.state.register_project_dir(&path);
                                                        }
                                                        cx.notify();
                                                    });
                                                }
                                            })
                                            .detach();
                                        })),
                                ),
                        )
                        .child(project_rows),
                ),
        )
        .child(
            // Scenarios Section
            GlassSurfaceCard::new()
                .title(format!(
                    "Scenarios ({})",
                    view.state.discovered_scenarios.len()
                ))
                .variant(GlassVariant::Level2)
                .padding(tokens.space_3)
                .child(scenario_rows),
        )
        .into_any_element()
}

/// Render the collapsed sidebar (icons only)
pub fn render_collapsed_sidebar(
    view: &PummelRootView,
    cx: &mut Context<PummelRootView>,
) -> AnyElement {
    let tokens = resolve_from_theme(cx);

    let nav_item =
        |id: &'static str, icon: &'static str, tab: ActiveTab, cx: &mut Context<PummelRootView>| {
            let active = view.state.active_tab == tab;
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .w_full()
                .py(px(tokens.space_2))
                .rounded(px(tokens.radius_md))
                .bg(if active {
                    tokens.primary_container
                } else {
                    tokens.glass_1
                })
                .text_color(if active {
                    tokens.primary
                } else {
                    tokens.text_muted
                })
                .cursor_pointer()
                .child(icon)
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.state.active_tab = tab;
                    cx.notify();
                }))
        };

    div()
        .flex()
        .flex_col()
        .w_full()
        .h_full()
        .p(px(tokens.space_2))
        .gap(px(tokens.space_3))
        .bg(tokens.surface)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(tokens.space_1))
                .child(nav_item(
                    "nav-cluster",
                    "⚡",
                    ActiveTab::ClusterOverview,
                    cx,
                ))
                .child(nav_item("nav-workspace", "📝", ActiveTab::Workspace, cx))
                .child(nav_item("nav-telemetry", "📊", ActiveTab::Telemetry, cx))
                .child(nav_item("nav-ops", "⚙️", ActiveTab::Operations, cx))
                .child(nav_item("nav-compliance", "✅", ActiveTab::Compliance, cx)),
        )
        .into_any_element()
}
