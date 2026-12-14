//! Native Rust GPUI desktop dashboard for Pummel load-test clusters and projects.

/// Reusable native components (GlassSurfaceCard, MetricCard, ProjectSwitcher, etc.).
pub mod components;
/// Material 3 Expressive + Liquid Glass design tokens.
pub mod design_tokens;
/// Application state, active tabs, and theme mode definitions.
pub mod state;
/// Self-contained Apache-2.0 theme/token module (replaces proprietary pc_gpui_kit).
pub mod theme;
/// Modular GPUI tab views for clusters, projects, scenarios, and telemetry.
pub mod views;

use gpui::{
    App, AppContext, Bounds, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions,
    div, px, rgb,
};
use pummel::engine::storage::PummelStore;
use state::{ActiveTab, PummelAppState};

use crate::theme::{PummelTheme, init_pummel_theme};

/// Root GPUI window view hosting Pummel navigation tabs and control-plane dashboards.
pub struct PummelRootView {
    /// Mutable desktop application state.
    pub state: PummelAppState,
}

impl PummelRootView {
    /// Creates a new [`PummelRootView`] backed by `store` and connected to `control_plane_port`.
    #[must_use]
    pub fn new(store: PummelStore, control_plane_port: u16) -> Self {
        Self {
            state: PummelAppState::new(store, control_plane_port),
        }
    }

    fn tab_button(
        &self,
        id: &'static str,
        label: &'static str,
        tab: ActiveTab,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.state.active_tab == tab;
        let bg = if active { rgb(0x2563eb) } else { rgb(0x1e293b) };
        div()
            .id(id)
            .px_3()
            .py_1()
            .rounded_md()
            .bg(bg)
            .text_color(rgb(0xf8fafc))
            .cursor_pointer()
            .child(SharedString::from(label))
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.state.active_tab = tab;
                cx.notify();
            }))
    }
}

impl Render for PummelRootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Resolved M3E + Liquid Glass tokens shared by the root chrome.
        let theme = PummelTheme {
            mode: self.state.theme,
            calm_mode: self.state.calm_mode,
            whimsical_injection: self.state.whimsical_injection,
        };
        let tokens = theme.resolve();
        // Entity handle so component callbacks can mutate root state from `&mut App`.
        let entity = cx.entity();

        // Build project switcher items from ProjectEntry list
        let project_items: Vec<components::ProjectSwitcherItem> = self
            .state
            .projects
            .iter()
            .map(|p| components::ProjectSwitcherItem {
                id: SharedString::from(p.id.clone()),
                name: SharedString::from(p.name.clone()),
                slug: SharedString::from(p.root_path.clone()),
                scenario_count: self
                    .state
                    .discovered_scenarios
                    .iter()
                    .filter(|s| s.project_id == p.id)
                    .count(),
                run_count: self
                    .state
                    .workspace_sessions
                    .iter()
                    .filter(|s| s.project_ids.contains(&p.id))
                    .count(),
                is_active: self.state.active_project_id.as_ref() == Some(&p.id),
            })
            .collect();

        let active_project_id = self.state.active_project_id.clone().unwrap_or_else(|| {
            project_items
                .first()
                .map(|p| p.id.to_string())
                .unwrap_or_default()
        });

        let active_body = match self.state.active_tab {
            ActiveTab::ClusterOverview => views::cluster::render_cluster_view(self, cx),
            ActiveTab::Workspace => views::workspace::render_workspace_view(self, cx),
            ActiveTab::Telemetry => views::telemetry::render_telemetry_view(self, cx),
            ActiveTab::Operations => views::operations::render_operations_view(self, cx),
            ActiveTab::Compliance => views::compliance::render_compliance_view(self, cx),
        };

        let sidebar_width = if self.state.sidebar_collapsed {
            px(64.0)
        } else {
            px(290.0)
        };

        let make_palette_item = |label: &'static str, description: &'static str, tab: ActiveTab| {
            let entity = entity.clone();
            components::CommandPaletteItem::new(label)
                .description(description)
                .shortcut("↵")
                .on_select(move |_ev, _win, app| {
                    entity.update(app, |this, cx| {
                        this.state.active_tab = tab;
                        this.state.command_palette_open = false;
                        cx.notify();
                    });
                })
        };

        let palette_panel = if self.state.command_palette_open {
            let close_entity = entity.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .mx(px(24.0))
                .mt(px(12.0))
                .p(px(16.0))
                .rounded(px(24.0))
                .bg(tokens.glass_3)
                .border_1()
                .border_color(tokens.primary)
                .child(
                    div()
                        .text_size(px(tokens.text_size_xs))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens.text_muted)
                        .child("COMMAND PALETTE · JUMP TO"),
                )
                .child(make_palette_item(
                    "Cluster Overview",
                    "Workers, quorum, auto-scale policy",
                    ActiveTab::ClusterOverview,
                ))
                .child(make_palette_item(
                    "Scenario Workspace",
                    "Edit YAML, validate, export, snapshots",
                    ActiveTab::Workspace,
                ))
                .child(make_palette_item(
                    "Telemetry",
                    "Grades, latency percentiles, anomalies",
                    ActiveTab::Telemetry,
                ))
                .child(make_palette_item(
                    "Operations",
                    "Schedules, webhooks, delivery health",
                    ActiveTab::Operations,
                ))
                .child(make_palette_item(
                    "Compliance",
                    "FR/NFR matrix and audit groups",
                    ActiveTab::Compliance,
                ))
                .child(
                    components::CommandPaletteItem::new("Close palette")
                        .description("Dismiss without changing tab")
                        .shortcut("esc")
                        .on_select(move |_ev, _win, app| {
                            close_entity.update(app, |this, cx| {
                                this.state.command_palette_open = false;
                                cx.notify();
                            });
                        }),
                )
        } else {
            div()
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(tokens.canvas)
            .text_color(tokens.text_primary)
            .child(
                // Top Bar: Brand + Project Switcher + Tabs + Theme/Controls
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .px_4()
                    .py_3()
                    .bg(tokens.surface)
                    .border_b_1()
                    .border_color(tokens.border_hairline)
                    .child(
                        // Left: Brand + Project Switcher
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .w(px(32.0))
                                            .h(px(32.0))
                                            .rounded_md()
                                            .bg(tokens.primary)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_color(tokens.primary_fg)
                                            .text_size(px(14.0))
                                            .font_weight(FontWeight::BOLD)
                                            .child("P"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(18.0))
                                            .font_weight(FontWeight::BOLD)
                                            .child("Pummel"),
                                    ),
                            )
                            .child(
                                components::ProjectSwitcher::new(project_items, active_project_id)
                                    .open(self.state.project_picker_open)
                                    .on_toggle(cx.listener(|this, _ev, _win, cx| {
                                        this.state.project_picker_open =
                                            !this.state.project_picker_open;
                                        cx.notify();
                                    }))
                                    .on_select({
                                        let entity = entity.clone();
                                        move |id, _event, _window, app| {
                                            entity.update(app, |this, cx| {
                                                let id = id.to_string();
                                                this.state.active_project_id = Some(id.clone());
                                                this.state.attach_project_to_active_session(&id);
                                                this.state.active_tab = ActiveTab::Workspace;
                                                this.state.status_banner =
                                                    format!("Switched to workspace '{id}'");
                                                this.state.project_picker_open = false;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .on_new({
                                        let entity = entity.clone();
                                        move |_event, _window, app| {
                                            entity.update(app, |this, cx| {
                                                this.state.status_banner =
                                                    "Create new project - not yet implemented"
                                                        .to_string();
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(
                        // Center: Tab Bar
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(self.tab_button(
                                "tab-cluster",
                                "Cluster",
                                ActiveTab::ClusterOverview,
                                cx,
                            ))
                            .child(self.tab_button(
                                "tab-workspace",
                                "Workspace",
                                ActiveTab::Workspace,
                                cx,
                            ))
                            .child(self.tab_button(
                                "tab-telemetry",
                                "Telemetry",
                                ActiveTab::Telemetry,
                                cx,
                            ))
                            .child(self.tab_button(
                                "tab-ops",
                                "Operations",
                                ActiveTab::Operations,
                                cx,
                            ))
                            .child(self.tab_button(
                                "tab-compliance",
                                "Compliance",
                                ActiveTab::Compliance,
                                cx,
                            )),
                    )
                    .child(
                        // Right: Control Plane Status + Theme Cycle + Command Palette
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_1()
                                    .rounded_lg()
                                    .bg(tokens.surface_alt)
                                    .border_1()
                                    .border_color(tokens.border_hairline)
                                    .text_color(tokens.text_muted)
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("⚡")
                                    .child(format!(
                                        "Control Plane: 127.0.0.1:{}",
                                        self.state.control_plane_port
                                    )),
                            )
                            .child(
                                div()
                                    .id("btn-theme-cycle")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_1()
                                    .rounded_lg()
                                    .bg(tokens.surface_alt)
                                    .border_1()
                                    .border_color(tokens.border_hairline)
                                    .text_color(tokens.text_primary)
                                    .cursor_pointer()
                                    .child(theme.label())
                                    .child(components::WhimsyPulseDot::new("theme-btn-whimsy"))
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        this.state.theme = this.state.theme.next();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("btn-calm-mode")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_1()
                                    .rounded_lg()
                                    .bg(if self.state.calm_mode {
                                        tokens.primary_container
                                    } else {
                                        tokens.surface_alt
                                    })
                                    .border_1()
                                    .border_color(if self.state.calm_mode {
                                        tokens.primary
                                    } else {
                                        tokens.border_hairline
                                    })
                                    .text_color(if self.state.calm_mode {
                                        tokens.primary
                                    } else {
                                        tokens.text_primary
                                    })
                                    .cursor_pointer()
                                    .child(if self.state.calm_mode {
                                        "🌙 Calm"
                                    } else {
                                        "✨ Calm"
                                    })
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        this.state.calm_mode = !this.state.calm_mode;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("btn-whimsy")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_1()
                                    .rounded_lg()
                                    .bg(if self.state.whimsical_injection {
                                        tokens.accent_container
                                    } else {
                                        tokens.surface_alt
                                    })
                                    .border_1()
                                    .border_color(if self.state.whimsical_injection {
                                        tokens.accent
                                    } else {
                                        tokens.border_hairline
                                    })
                                    .text_color(if self.state.whimsical_injection {
                                        tokens.accent
                                    } else {
                                        tokens.text_primary
                                    })
                                    .cursor_pointer()
                                    .child(if self.state.whimsical_injection {
                                        "✨ Whimsy ON"
                                    } else {
                                        "✨ Whimsy OFF"
                                    })
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        this.state.whimsical_injection =
                                            !this.state.whimsical_injection;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("btn-command-palette")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_1()
                                    .rounded_lg()
                                    .bg(tokens.primary)
                                    .text_color(tokens.primary_fg)
                                    .cursor_pointer()
                                    .child("⌘K")
                                    .child("Command Palette")
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        this.state.command_palette_open =
                                            !this.state.command_palette_open;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("btn-sidebar-toggle")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_1()
                                    .rounded_lg()
                                    .bg(tokens.surface_alt)
                                    .border_1()
                                    .border_color(tokens.border_hairline)
                                    .text_color(tokens.text_primary)
                                    .cursor_pointer()
                                    .child(if self.state.sidebar_collapsed {
                                        "◀"
                                    } else {
                                        "▶"
                                    })
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        this.state.sidebar_collapsed =
                                            !this.state.sidebar_collapsed;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(palette_panel)
            .child(
                // Main Content Area
                div()
                    .flex()
                    .flex_1()
                    .size_full()
                    .overflow_hidden()
                    .child(
                        // Sidebar
                        div()
                            .w(sidebar_width)
                            .h_full()
                            .flex()
                            .flex_col()
                            .bg(tokens.surface)
                            .border_r_1()
                            .border_color(tokens.border_hairline)
                            .child(if self.state.sidebar_collapsed {
                                views::sidebar::render_collapsed_sidebar(self, cx)
                            } else {
                                views::sidebar::render_workspace_sidebar(self, cx)
                            }),
                    )
                    .child(
                        // Main View
                        div()
                            .id("main-content-scroll")
                            .flex_1()
                            .flex()
                            .flex_col()
                            .h_full()
                            .overflow_y_scroll()
                            .child(active_body),
                    ),
            )
            .child(
                // Bottom Status Bar
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_2()
                    .bg(tokens.surface)
                    .border_t_1()
                    .border_color(tokens.border_hairline)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .text_color(tokens.text_muted)
                            .text_size(px(11.0))
                            .child(SharedString::from(self.state.status_banner.clone()))
                            .child(
                                components::StatusBadge::new(
                                    format!("{} projects", self.state.projects.len()),
                                    components::StatusTone::Neutral,
                                )
                                .size(components::BadgeSize::Small),
                            )
                            .child(
                                components::StatusBadge::new(
                                    format!("{} sessions", self.state.workspace_sessions.len()),
                                    components::StatusTone::Primary,
                                )
                                .size(components::BadgeSize::Small),
                            )
                            .child(
                                components::StatusBadge::new(
                                    format!("{} workers", self.state.workers().len()),
                                    components::StatusTone::Success,
                                )
                                .size(components::BadgeSize::Small),
                            ),
                    )
                    .child(components::BrandFooter::new(
                        "Pummel",
                        env!("CARGO_PKG_VERSION"),
                    )),
            )
    }
}

/// Launches the native GPUI desktop application alongside the localhost-only Axum Control Plane.
pub fn run_gpui_app(control_plane_port: u16, initial_projects: Vec<std::path::PathBuf>) {
    let db_path = PummelStore::default_db_path();
    let store = PummelStore::open(&db_path).unwrap_or_else(|_| {
        PummelStore::open_in_memory().expect("in-memory SQLite store fallback")
    });
    let mut bootstrap = PummelRootView::new(store, control_plane_port);
    for proj_dir in &initial_projects {
        bootstrap.state.register_project_dir(proj_dir);
    }
    let cp_state = bootstrap.state.control_plane.clone();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime for control plane");
        rt.block_on(async move {
            if let Err(err) = pummel::control_plane::serve(control_plane_port, cp_state).await {
                eprintln!("Control plane error: {err}");
            }
        });
    });

    gpui_platform::application().run(move |cx: &mut App| {
        init_pummel_theme(cx);
        let bounds = Bounds::centered(None, gpui::size(px(1380.0), px(860.0)), cx);
        let initial_projects_clone = initial_projects.clone();
        let _ = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                let store =
                    PummelStore::open(PummelStore::default_db_path()).unwrap_or_else(|_| {
                        PummelStore::open_in_memory().expect("in-memory SQLite store fallback")
                    });
                let mut root = PummelRootView::new(store, control_plane_port);
                for proj_dir in &initial_projects_clone {
                    root.state.register_project_dir(proj_dir);
                }
                cx.new(|_| root)
            },
        );
    });
}
