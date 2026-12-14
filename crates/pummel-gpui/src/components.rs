//! Pummel GPUI Components  -  Material 3 Expressive + Liquid Glass
//!
//! Reusable native components built on Zed GPUI primitives with pc_gpui_kit theming.
//! All length values are emitted through `px(...)` to satisfy GPUI's `AbsoluteLength`
//! conversion requirements.

#![forbid(unsafe_code)]

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ClickEvent, Div, FontWeight, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Rgba, SharedString, StatefulInteractiveElement, Styled,
    Window, bounce, div, ease_in_out, px,
};

use crate::design_tokens::PummelDesignTokens;
use crate::theme::{ActivePummelTheme, PummelTheme, resolve_from_theme};

/// Shared click handler signature for interactive components.
pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
/// Shared project-selection handler signature.
pub type ProjectSelectHandler =
    std::sync::Arc<dyn Fn(SharedString, &ClickEvent, &mut Window, &mut App) + 'static>;

/// Fully transparent color helper.
fn transparent() -> gpui::Rgba {
    gpui::Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    }
}

/// Semantic status tone for badges, chips, and indicators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    Success,
    Warning,
    Danger,
    Primary,
    Neutral,
}

/// Glass surface variant for Liquid Glass depth layering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassVariant {
    /// Heavy frost, subtle content  -  background panels.
    Level1,
    /// Medium frost  -  cards, sidebars.
    Level2,
    /// Light frost  -  elevated surfaces, modals.
    Level3,
}

/// Metric card size variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricCardSize {
    /// Compact  -  single value + label.
    Compact,
    /// Standard  -  value + trend + label.
    Standard,
    /// Large  -  value + trend + sparkline + label.
    Large,
}

/// Liquid Glass Surface Card  -  frosted backdrop with hairline border.
#[derive(IntoElement)]
pub struct GlassSurfaceCard {
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    variant: GlassVariant,
    children: Vec<AnyElement>,
    padding: Option<f32>,
}

impl GlassSurfaceCard {
    pub fn new() -> Self {
        Self {
            title: None,
            subtitle: None,
            variant: GlassVariant::Level2,
            children: Vec::new(),
            padding: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn variant(mut self, variant: GlassVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    pub fn child(mut self, element: impl IntoElement) -> Self {
        self.children.push(element.into_any_element());
        self
    }
}

impl Default for GlassSurfaceCard {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for GlassSurfaceCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);
        let (bg, border) = match self.variant {
            GlassVariant::Level1 => (tokens.glass_1, tokens.glass_border),
            GlassVariant::Level2 => (tokens.glass_2, tokens.glass_border),
            GlassVariant::Level3 => (tokens.glass_3, tokens.glass_border),
        };
        let pad = self.padding.unwrap_or(tokens.space_4);

        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(tokens.space_2))
            .p(px(pad))
            .rounded(px(tokens.radius_xl))
            .bg(bg)
            .border_1()
            .border_color(border)
            .text_color(tokens.text_primary);

        if let Some(title) = self.title {
            root = root.child(
                div()
                    .text_size(px(tokens.text_size_lg))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            );
        }
        if let Some(subtitle) = self.subtitle {
            root = root.child(
                div()
                    .text_size(px(tokens.text_size_sm))
                    .text_color(tokens.text_muted)
                    .child(subtitle),
            );
        }
        for child in self.children {
            root = root.child(child);
        }
        root
    }
}

/// Metric Card  -  KPI display with value, trend, optional sparkline.
#[derive(IntoElement)]
pub struct MetricCard {
    label: SharedString,
    value: SharedString,
    unit: Option<SharedString>,
    trend: Option<f32>,
    trend_label: Option<SharedString>,
    sparkline_data: Option<Vec<f32>>,
    size: MetricCardSize,
    tone: StatusTone,
    icon: Option<SharedString>,
}

impl MetricCard {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            unit: None,
            trend: None,
            trend_label: None,
            sparkline_data: None,
            size: MetricCardSize::Standard,
            tone: StatusTone::Neutral,
            icon: None,
        }
    }

    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn trend(mut self, delta: f32, label: impl Into<SharedString>) -> Self {
        self.trend = Some(delta);
        self.trend_label = Some(label.into());
        self
    }

    pub fn sparkline(mut self, data: Vec<f32>) -> Self {
        self.sparkline_data = Some(data);
        self
    }

    pub fn size(mut self, size: MetricCardSize) -> Self {
        self.size = size;
        self
    }

    pub fn tone(mut self, tone: StatusTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl RenderOnce for MetricCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);

        let (width, height, value_size, label_size, gap) = match self.size {
            MetricCardSize::Compact => (
                128.0,
                96.0,
                tokens.text_size_xl,
                tokens.text_size_xs,
                tokens.space_1,
            ),
            MetricCardSize::Standard => (
                210.0,
                112.0,
                tokens.text_size_3xl,
                tokens.text_size_sm,
                tokens.space_2,
            ),
            MetricCardSize::Large => (
                300.0,
                160.0,
                tokens.text_size_4xl,
                tokens.text_size_base,
                tokens.space_3,
            ),
        };

        let trend_color = match self.tone {
            StatusTone::Success => tokens.success,
            StatusTone::Warning => tokens.warning,
            StatusTone::Danger => tokens.error,
            StatusTone::Primary => tokens.primary,
            StatusTone::Neutral => tokens.text_muted,
        };

        let mut root = div()
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(gap))
            .p(px(tokens.space_4))
            .rounded(px(tokens.radius_xl))
            .bg(tokens.glass_2)
            .border_1()
            .border_color(tokens.glass_border);

        if self.icon.is_some() || self.trend.is_some() {
            let mut header = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(tokens.space_2));
            if let Some(icon) = self.icon.clone() {
                header = header.child(
                    div()
                        .text_size(px(tokens.text_size_lg))
                        .text_color(tokens.text_muted)
                        .child(icon),
                );
            }
            header = header.child(
                div()
                    .text_size(px(label_size))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.text_secondary)
                    .child(self.label.clone()),
            );
            if let Some(trend) = self.trend {
                let trend_text = if trend >= 0.0 {
                    format!("▲ {:.1}%", trend)
                } else {
                    format!("▼ {:.1}%", trend.abs())
                };
                let mut trend_el = div()
                    .flex()
                    .items_center()
                    .gap(px(tokens.space_1))
                    .text_size(px(tokens.text_size_xs))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(trend_color)
                    .child(trend_text);
                if let Some(label) = self.trend_label.clone() {
                    trend_el = trend_el.child(div().text_color(tokens.text_muted).child(label));
                }
                header = header.child(trend_el);
            }
            root = root.child(header);
        } else {
            root = root.child(
                div()
                    .text_size(px(label_size))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.text_secondary)
                    .child(self.label.clone()),
            );
        }

        let mut value_row = div().flex().items_end().gap(px(tokens.space_1)).child(
            div()
                .text_size(px(value_size))
                .font_weight(FontWeight::BOLD)
                .text_color(tokens.text_primary)
                .child(self.value.clone()),
        );
        if let Some(unit) = self.unit.clone() {
            value_row = value_row.child(
                div()
                    .text_size(px(tokens.text_size_lg))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens.text_muted)
                    .child(unit),
            );
        }
        root = root.child(value_row);

        if let Some(data) = self.sparkline_data.clone().filter(|d| d.len() >= 2) {
            let max_bars = ((width - (tokens.space_4 * 2.0)) / 4.0).max(2.0) as usize;
            let data = if data.len() > max_bars {
                data[data.len() - max_bars..].to_vec()
            } else {
                data
            };
            root = root.child(Sparkline::new(data).color(trend_color).height(24.0));
        }
        root
    }
}

/// Lightweight bar Sparkline rendered with clipped columns (`Div`-based, no SVG path API).
#[derive(IntoElement)]
pub struct Sparkline {
    data: Vec<f32>,
    color: gpui::Rgba,
    height: f32,
    bar_width: f32,
}

impl Sparkline {
    pub fn new(data: Vec<f32>) -> Self {
        Self {
            data,
            color: transparent(),
            height: 24.0,
            bar_width: 3.0,
        }
    }

    pub fn color(mut self, color: gpui::Rgba) -> Self {
        self.color = color;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn bar_width(mut self, width: f32) -> Self {
        self.bar_width = width;
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);
        let color = if self.color.a > 0.0 {
            self.color
        } else {
            tokens.accent
        };

        if self.data.len() < 2 {
            return div().h(px(self.height)).into_any_element();
        }

        let min_val = self.data.iter().cloned().fold(f32::INFINITY, f32::min);
        let max_val = self.data.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let range = (max_val - min_val).max(f32::EPSILON);

        let mut bars = div()
            .flex()
            .items_end()
            .gap(px(1.0))
            .h(px(self.height))
            .overflow_hidden();
        for val in &self.data {
            let norm = ((val - min_val) / range).clamp(0.0, 1.0);
            let bar_h = (norm * self.height).max(1.0);
            bars = bars.child(
                div()
                    .w(px(self.bar_width))
                    .h(px(bar_h))
                    .rounded(px(1.0))
                    .bg(color),
            );
        }
        bars.into_any_element()
    }
}

/// Status Badge  -  semantic pill with tone.
#[derive(IntoElement)]
pub struct StatusBadge {
    label: SharedString,
    tone: StatusTone,
    size: BadgeSize,
    dot: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeSize {
    Small,
    Medium,
    Large,
}

impl StatusBadge {
    pub fn new(label: impl Into<SharedString>, tone: StatusTone) -> Self {
        Self {
            label: label.into(),
            tone,
            size: BadgeSize::Medium,
            dot: false,
        }
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }
}

impl RenderOnce for StatusBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);
        let fg = match self.tone {
            StatusTone::Success => tokens.success,
            StatusTone::Warning => tokens.warning,
            StatusTone::Danger => tokens.error,
            StatusTone::Primary => tokens.primary,
            StatusTone::Neutral => tokens.text_muted,
        };
        let (text_size, px_pad, py_pad, gap) = match self.size {
            BadgeSize::Small => (
                tokens.text_size_xs,
                tokens.space_2,
                tokens.space_1,
                tokens.space_1,
            ),
            BadgeSize::Medium => (
                tokens.text_size_sm,
                tokens.space_3,
                tokens.space_1,
                tokens.space_1,
            ),
            BadgeSize::Large => (
                tokens.text_size_base,
                tokens.space_4,
                tokens.space_2,
                tokens.space_2,
            ),
        };

        let mut root = div()
            .flex()
            .items_center()
            .gap(px(gap))
            .px(px(px_pad))
            .py(px(py_pad))
            .rounded(px(tokens.radius_full))
            .bg(tokens.surface_container)
            .border_1()
            .border_color(tokens.border_hairline)
            .text_color(fg)
            .text_size(px(text_size))
            .font_weight(FontWeight::SEMIBOLD);

        if self.dot {
            root = root.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(fg));
        }
        root.child(self.label)
    }
}

/// Tab Button  -  Material 3 Expressive segmented control style.
#[derive(IntoElement)]
pub struct TabButton {
    id: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    active: bool,
    on_click: Option<ClickHandler>,
}

impl TabButton {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            active: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for TabButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);
        let (bg, fg, border) = if self.active {
            (tokens.primary_container, tokens.primary, tokens.primary)
        } else {
            (tokens.glass_2, tokens.text_secondary, tokens.glass_border)
        };

        let mut root = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(tokens.space_2))
            .px(px(tokens.space_3))
            .py(px(tokens.space_2))
            .rounded(px(tokens.radius_lg))
            .bg(bg)
            .border_1()
            .border_color(border)
            .text_color(fg)
            .text_size(px(tokens.text_size_sm))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer();

        if let Some(icon) = self.icon.clone() {
            root = root.child(div().text_size(px(tokens.text_size_base)).child(icon));
        }
        root = root.child(self.label);
        if let Some(handler) = self.on_click {
            root = root.on_click(handler);
        }
        root
    }
}

/// Project Switcher item describing a selectable project workspace.
#[derive(Debug, Clone)]
pub struct ProjectSwitcherItem {
    pub id: SharedString,
    pub name: SharedString,
    pub slug: SharedString,
    pub scenario_count: usize,
    pub run_count: usize,
    pub is_active: bool,
}

/// Project Switcher  -  Tenant selector (Google Antigravity / OpenCode style).
#[derive(IntoElement)]
pub struct ProjectSwitcher {
    projects: Vec<ProjectSwitcherItem>,
    active_id: SharedString,
    open: bool,
    on_select: Option<ProjectSelectHandler>,
    on_toggle: Option<ClickHandler>,
    on_new: Option<ClickHandler>,
}

impl ProjectSwitcher {
    pub fn new(projects: Vec<ProjectSwitcherItem>, active_id: impl Into<SharedString>) -> Self {
        Self {
            projects,
            active_id: active_id.into(),
            open: false,
            on_select: None,
            on_toggle: None,
            on_new: None,
        }
    }

    /// Whether the workspace list is expanded.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(std::sync::Arc::new(handler));
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }

    pub fn on_new(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_new = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ProjectSwitcher {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);
        let ProjectSwitcher {
            projects,
            active_id,
            open,
            on_select,
            on_toggle,
            on_new,
        } = self;

        let mut header = div().flex().items_center().gap(px(tokens.space_2)).child(
            div()
                .text_size(px(tokens.text_size_xs))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens.text_muted)
                .child("WORKSPACE"),
        );

        if let Some(proj) = projects.iter().find(|p| p.id == active_id).cloned() {
            let pid = proj.id.clone();
            let toggle = on_toggle;
            let select = on_select.clone();
            header = header.child(
                div()
                    .id("project-switcher-active")
                    .flex()
                    .items_center()
                    .gap(px(tokens.space_2))
                    .px(px(tokens.space_3))
                    .py(px(tokens.space_2))
                    .rounded(px(tokens.radius_lg))
                    .bg(tokens.surface_container)
                    .border_1()
                    .border_color(if open {
                        tokens.primary
                    } else {
                        tokens.border_hairline
                    })
                    .text_color(tokens.text_primary)
                    .text_size(px(tokens.text_size_sm))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .child(proj.name)
                    .child(
                        div()
                            .text_size(px(tokens.text_size_xs))
                            .text_color(tokens.text_muted)
                            .child(format!(
                                "{} scenarios · {} runs",
                                proj.scenario_count, proj.run_count
                            )),
                    )
                    .child(if open { "▲" } else { "▼" })
                    .on_click(move |event, window, app| {
                        if let Some(handler) = toggle.as_ref() {
                            handler(event, window, app);
                        } else if let Some(handler) = select.as_ref() {
                            handler(pid.clone(), event, window, app);
                        }
                    }),
            );
        } else {
            header = header.child(
                div()
                    .text_size(px(tokens.text_size_sm))
                    .text_color(tokens.text_muted)
                    .child("No workspace selected"),
            );
        }

        if let Some(on_new) = on_new {
            header = header.child(
                div()
                    .id("project-switcher-new")
                    .flex()
                    .items_center()
                    .gap(px(tokens.space_1))
                    .px(px(tokens.space_3))
                    .py(px(tokens.space_2))
                    .rounded(px(tokens.radius_lg))
                    .bg(tokens.primary)
                    .text_color(tokens.primary_fg)
                    .text_size(px(tokens.text_size_sm))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .child("+")
                    .child("New Project")
                    .on_click(on_new),
            );
        }

        let mut root = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(tokens.space_1))
            .p(px(tokens.space_2))
            .rounded(px(tokens.radius_xl))
            .bg(tokens.glass_2)
            .border_1()
            .border_color(tokens.glass_border)
            .child(header);

        if open {
            let mut list = div()
                .flex()
                .flex_col()
                .w_full()
                .gap(px(tokens.space_1))
                .mt(px(tokens.space_1));
            for proj in &projects {
                let pid = proj.id.clone();
                let select = on_select.clone();
                let active = proj.id == active_id;
                list = list.child(
                    div()
                        .id(SharedString::from(format!("project-opt-{}", proj.id)))
                        .flex()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .px(px(tokens.space_3))
                        .py(px(tokens.space_2))
                        .rounded(px(tokens.radius_lg))
                        .bg(if active {
                            tokens.primary_container
                        } else {
                            transparent()
                        })
                        .text_color(if active {
                            tokens.primary
                        } else {
                            tokens.text_secondary
                        })
                        .cursor_pointer()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(tokens.space_1))
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_sm))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(proj.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(tokens.text_size_xs))
                                        .text_color(tokens.text_muted)
                                        .child(format!(
                                            "{} scenarios · {} runs",
                                            proj.scenario_count, proj.run_count
                                        )),
                                ),
                        )
                        .child(if active { "✓" } else { "" })
                        .on_click(move |event, window, app| {
                            if let Some(handler) = select.as_ref() {
                                handler(pid.clone(), event, window, app);
                            }
                        }),
                );
            }
            root = root.child(list);
        }

        root
    }
}

/// Command Palette Item  -  single actionable row in the ⌘K palette.
#[derive(IntoElement)]
pub struct CommandPaletteItem {
    label: SharedString,
    description: Option<SharedString>,
    shortcut: Option<SharedString>,
    icon: Option<SharedString>,
    active: bool,
    on_select: Option<ClickHandler>,
}

impl CommandPaletteItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            description: None,
            shortcut: None,
            icon: None,
            active: false,
            on_select: None,
        }
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for CommandPaletteItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);
        let bg = if self.active {
            tokens.primary_container
        } else {
            transparent()
        };
        let fg = if self.active {
            tokens.primary
        } else {
            tokens.text_primary
        };

        let mut root = div()
            .id(SharedString::from(format!("cmd-{}", self.label)))
            .flex()
            .items_center()
            .gap(px(tokens.space_3))
            .px(px(tokens.space_3))
            .py(px(tokens.space_2))
            .rounded(px(tokens.radius_md))
            .bg(bg)
            .text_color(fg)
            .cursor_pointer();

        if let Some(icon) = self.icon.clone() {
            root = root.child(div().text_size(px(tokens.text_size_lg)).child(icon));
        }

        let mut content = div().flex().flex_col().gap(px(tokens.space_1));
        content = content.child(
            div()
                .text_size(px(tokens.text_size_base))
                .font_weight(FontWeight::MEDIUM)
                .child(self.label.clone()),
        );
        if let Some(desc) = self.description.clone() {
            content = content.child(
                div()
                    .text_size(px(tokens.text_size_xs))
                    .text_color(tokens.text_muted)
                    .child(desc),
            );
        }
        root = root.child(content);

        if let Some(shortcut) = self.shortcut.clone() {
            root = root.child(
                div()
                    .text_size(px(tokens.text_size_xs))
                    .text_color(tokens.text_muted)
                    .font_weight(FontWeight::MEDIUM)
                    .px(px(tokens.space_2))
                    .py(px(2.0))
                    .rounded(px(tokens.radius_sm))
                    .bg(tokens.surface_container)
                    .child(shortcut),
            );
        }

        if let Some(handler) = self.on_select {
            root = root.on_click(handler);
        }
        root
    }
}

/// Whimsy Pulse Dot  -  animated indicator when whimsy is effective.
#[derive(IntoElement)]
pub struct WhimsyPulseDot {
    id: SharedString,
    size: f32,
    color: Option<gpui::Rgba>,
}

impl WhimsyPulseDot {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: 8.0,
            color: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: gpui::Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for WhimsyPulseDot {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);
        let color = self.color.unwrap_or(tokens.accent);
        let dot = div()
            .w(px(self.size))
            .h(px(self.size))
            .rounded_full()
            .bg(color);

        if cx.theme().whimsy_effective() && tokens.whimsy.pulse_duration_ms > 0 {
            let duration = Duration::from_millis(u64::from(tokens.whimsy.pulse_duration_ms));
            dot.with_animation(
                self.id,
                Animation::new(duration)
                    .repeat()
                    .with_easing(bounce(ease_in_out)),
                |el, delta| el.opacity(0.45 + (0.55 * delta)),
            )
            .into_any_element()
        } else {
            dot.into_any_element()
        }
    }
}

/// Brand Footer  -  "Built by PyCentric" attribution.
#[derive(IntoElement)]
pub struct BrandFooter {
    app_name: SharedString,
    version: SharedString,
}

impl BrandFooter {
    pub fn new(app_name: impl Into<SharedString>, version: impl Into<SharedString>) -> Self {
        Self {
            app_name: app_name.into(),
            version: version.into(),
        }
    }
}

impl RenderOnce for BrandFooter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tokens = resolve_from_theme(cx);

        let mut left = div()
            .flex()
            .items_center()
            .gap(px(tokens.space_2))
            .child(format!("Built by PyCentric  -  {}", self.app_name));

        if cx.theme().whimsy_effective() {
            left = left.child(WhimsyPulseDot::new("brand-footer-whimsy"));
        }

        div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px(px(tokens.space_4))
            .py(px(tokens.space_2))
            .border_t_1()
            .border_color(tokens.border_hairline)
            .bg(tokens.surface)
            .text_size(px(tokens.text_size_xs))
            .text_color(tokens.text_muted)
            .child(left)
            .child(self.version)
    }
}

/// Workspace Root Container.
pub fn workspace_root(theme: &PummelTheme) -> Div {
    let tokens = theme.resolve();
    div()
        .flex()
        .flex_col()
        .size_full()
        .min_w(px(1024.0))
        .min_h(px(640.0))
        .bg(tokens.canvas)
        .text_color(tokens.text_primary)
}

/// Convenience helper to fetch the resolved design tokens from an `App`.
pub fn tokens(cx: &App) -> PummelDesignTokens {
    resolve_from_theme(cx)
}

/// Standard page container for a tab body.
pub fn page(tokens: &PummelDesignTokens) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(tokens.space_4))
        .p(px(tokens.space_6))
}

/// Page header with a title, optional subtitle, and optional trailing actions.
pub fn page_header(
    tokens: &PummelDesignTokens,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(tokens.space_2))
        .child(
            div()
                .text_size(px(tokens.text_size_3xl))
                .font_weight(FontWeight::BOLD)
                .text_color(tokens.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .text_size(px(tokens.text_size_sm))
                .text_color(tokens.text_muted)
                .child(subtitle.into()),
        )
}

/// Frosted Liquid Glass panel used to group related content.
pub fn panel(tokens: &PummelDesignTokens, padding: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(tokens.space_3))
        .p(px(padding))
        .rounded(px(tokens.radius_xl))
        .bg(tokens.glass_2)
        .border_1()
        .border_color(tokens.glass_border)
}

/// Horizontally wrapping row of metric cards.
pub fn metric_grid(tokens: &PummelDesignTokens) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_start()
        .gap(px(tokens.space_3))
}

/// Compact inline action button (caller supplies a unique `.id(...)`).
pub fn action_button(tokens: &PummelDesignTokens, bg: Rgba, fg: Rgba) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(tokens.space_1))
        .px(px(tokens.space_3))
        .py(px(tokens.space_2))
        .rounded(px(tokens.radius_lg))
        .bg(bg)
        .text_color(fg)
        .text_size(px(tokens.text_size_sm))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
}

/// Subtle section label used above lists.
pub fn section_label(tokens: &PummelDesignTokens, label: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(tokens.text_size_xs))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(tokens.text_muted)
        .child(label.into())
}

/// Monospaced code / preview surface.
pub fn mono_panel(tokens: &PummelDesignTokens) -> Div {
    div()
        .flex_1()
        .p(px(tokens.space_4))
        .rounded(px(tokens.radius_lg))
        .bg(tokens.surface_container)
        .border_1()
        .border_color(tokens.border_hairline)
        .font_family(tokens.font_mono)
        .text_size(px(tokens.text_size_xs))
        .text_color(tokens.text_secondary)
        .line_height(px(tokens.text_size_lg + 4.0))
        .overflow_hidden()
}

/// Rounded track + fill bar for percentages (0..=100).
pub fn progress_bar(tokens: &PummelDesignTokens, pct: f32, color: Rgba) -> Div {
    let clamp = pct.clamp(0.0, 100.0);
    div()
        .w(px(96.0))
        .h(px(6.0))
        .rounded_full()
        .bg(tokens.surface_container)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(px(96.0 * clamp / 100.0))
                .rounded_full()
                .bg(color),
        )
}
