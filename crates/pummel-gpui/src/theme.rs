//! Self-contained Apache-2.0 theme/token module for `pummel-gpui`.
//!
//! Replaces the proprietary `pc_gpui_kit` theming layer with a clean,
//! first-party implementation. Supports all four PyCentric themes
//! (`Light`, `Dark`, `WarmPaper`, `HighContrastAaa`) + Calm Mode + WCAG
//! AA/AAA contrast checks, all backed by Zed GPUI's Apache-2.0 `gpui` crate.

use gpui::{App, Global, Rgba};
use std::sync::Arc;

use crate::design_tokens::{PummelDesignTokens, PummelThemeMode};

/// Complete theme state: mode, calm mode, and whimsical injection flag.
///
/// This is the single source of truth for theming in `pummel-gpui`. It is
/// stored as GPUI global state and can be read/mutated from any view context
/// through the [`ActivePummelTheme`] trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PummelTheme {
    pub mode: PummelThemeMode,
    pub calm_mode: bool,
    pub whimsical_injection: bool,
}

impl Default for PummelTheme {
    fn default() -> Self {
        Self {
            mode: PummelThemeMode::Dark,
            calm_mode: false,
            whimsical_injection: false,
        }
    }
}

impl PummelTheme {
    /// Resolve the full [`PummelDesignTokens`] for this theme.
    #[must_use]
    pub fn resolve(self) -> PummelDesignTokens {
        PummelDesignTokens::resolve(self.mode, self.calm_mode, self.whimsical_injection)
    }

    /// Whether whimsy motion is currently effective (respects Calm Mode and
    /// High Contrast AAA precedence).
    #[must_use]
    pub fn whimsy_effective(self) -> bool {
        self.whimsical_injection && !self.calm_mode && self.mode != PummelThemeMode::HighContrastAaa
    }

    /// Human-readable label for the theme mode (e.g. "Dark", "Warm Paper").
    #[must_use]
    pub fn label(self) -> &'static str {
        match self.mode {
            PummelThemeMode::Dark => "Dark",
            PummelThemeMode::Light => "Light",
            PummelThemeMode::WarmPaper => "Warm Paper",
            PummelThemeMode::HighContrastAaa => "High Contrast AAA",
        }
    }

    /// Cycle to the next theme mode, preserving calm and whimsy flags.
    #[must_use]
    pub fn next_mode(self) -> Self {
        Self {
            mode: self.mode.next(),
            calm_mode: self.calm_mode,
            whimsical_injection: self.whimsical_injection,
        }
    }
}

/// Wrapper implementing `gpui::Global` for the active [`PummelTheme`].
#[derive(Clone, Debug)]
pub struct GlobalPummelTheme(pub Arc<PummelTheme>);

impl Global for GlobalPummelTheme {}

/// Extension trait for ergonomic `cx.theme()` and theme mutations inside GPUI
/// views. Implemented for `gpui::App`, so it is available on `Context` (which
/// derefs to `App`) everywhere.
pub trait ActivePummelTheme {
    /// Read the active theme.
    fn theme(&self) -> &Arc<PummelTheme>;

    /// Switch active theme mode, preserving calm and whimsy flags.
    fn set_theme_mode(&mut self, mode: PummelThemeMode);

    /// Switch active theme mode, calm mode, and whimsical injection flags.
    fn set_theme_options(
        &mut self,
        mode: PummelThemeMode,
        calm_mode: bool,
        whimsical_injection: bool,
    );

    /// Enable or disable whimsical injection globally.
    fn set_whimsical_injection(&mut self, enabled: bool);

    /// Toggle whimsical injection globally.
    fn toggle_whimsical_injection(&mut self);

    /// Toggle calm mode globally.
    fn toggle_calm_mode(&mut self);

    /// Cycle to the next theme mode globally.
    fn cycle_theme_mode(&mut self);
}

impl ActivePummelTheme for App {
    fn theme(&self) -> &Arc<PummelTheme> {
        &self.global::<GlobalPummelTheme>().0
    }

    fn set_theme_mode(&mut self, mode: PummelThemeMode) {
        let current = self.theme();
        self.set_theme_options(mode, current.calm_mode, current.whimsical_injection);
    }

    fn set_theme_options(
        &mut self,
        mode: PummelThemeMode,
        calm_mode: bool,
        whimsical_injection: bool,
    ) {
        self.set_global(GlobalPummelTheme(Arc::new(PummelTheme {
            mode,
            calm_mode,
            whimsical_injection,
        })));
    }

    fn set_whimsical_injection(&mut self, enabled: bool) {
        let current = self.theme();
        self.set_theme_options(current.mode, current.calm_mode, enabled);
    }

    fn toggle_whimsical_injection(&mut self) {
        let current = self.theme();
        self.set_theme_options(
            current.mode,
            current.calm_mode,
            !current.whimsical_injection,
        );
    }

    fn toggle_calm_mode(&mut self) {
        let current = self.theme();
        self.set_theme_options(
            current.mode,
            !current.calm_mode,
            current.whimsical_injection,
        );
    }

    fn cycle_theme_mode(&mut self) {
        let current = self.theme();
        self.set_theme_options(
            current.mode.next(),
            current.calm_mode,
            current.whimsical_injection,
        );
    }
}

/// Initialize the default theme on an `App` during bootstrap.
pub fn init_pummel_theme(cx: &mut App) {
    cx.set_global(GlobalPummelTheme(Arc::new(PummelTheme::default())));
}

/// Resolve [`PummelDesignTokens`] from an [`App`] context.
pub fn resolve_from_theme(app: &App) -> PummelDesignTokens {
    app.theme().resolve()
}

/// Contrast ratio between two colors (WCAG definition).
/// Returns the ratio `L1 / L2` where `L1` is the lighter relative luminance.
#[must_use]
pub fn contrast_ratio(fg: Rgba, bg: Rgba) -> f32 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (light, dark) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (light + 0.05) / (dark + 0.05)
}

/// Relative luminance per WCAG 2.1 (sRGB). Channels are expected in 0..=1 range.
fn relative_luminance(c: Rgba) -> f32 {
    let srgb = |channel: f32| {
        if channel <= 0.03928 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * srgb(c.r) + 0.7152 * srgb(c.g) + 0.0722 * srgb(c.b)
}

/// WCAG contrast grade for a foreground/background pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastGrade {
    /// Passes WCAG AAA for normal text (>= 7:1).
    Aaa,
    /// Passes WCAG AA for normal text (>= 4.5:1) but not AAA.
    Aa,
    /// Passes WCAG AA for large text only (>= 3:1).
    LargeText,
    /// Fails WCAG minimums.
    Fail,
}

/// Assess the WCAG contrast grade of a foreground/background color pair.
#[must_use]
pub fn contrast_grade(fg: Rgba, bg: Rgba) -> ContrastGrade {
    let ratio = contrast_ratio(fg, bg);
    if ratio >= 7.0 {
        ContrastGrade::Aaa
    } else if ratio >= 4.5 {
        ContrastGrade::Aa
    } else if ratio >= 3.0 {
        ContrastGrade::LargeText
    } else {
        ContrastGrade::Fail
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_is_dark() {
        let theme = PummelTheme::default();
        assert_eq!(theme.mode, PummelThemeMode::Dark);
        assert!(!theme.calm_mode);
        assert!(!theme.whimsical_injection);
    }

    #[test]
    fn every_theme_resolves_complete_tokens() {
        for mode in [
            PummelThemeMode::Dark,
            PummelThemeMode::Light,
            PummelThemeMode::WarmPaper,
            PummelThemeMode::HighContrastAaa,
        ] {
            let tokens = PummelTheme {
                mode,
                calm_mode: false,
                whimsical_injection: false,
            }
            .resolve();
            assert_eq!(tokens.mode, mode);
            assert!(tokens.canvas != tokens.text_primary);
            assert!(tokens.space_1 < tokens.space_2);
        }
    }

    #[test]
    fn calm_mode_disables_whimsy() {
        let theme = PummelTheme {
            mode: PummelThemeMode::Dark,
            calm_mode: true,
            whimsical_injection: true,
        };
        assert!(!theme.whimsy_effective());
        let tokens = theme.resolve();
        assert!(!tokens.whimsy.effective);
        assert_eq!(tokens.whimsy.pulse_duration_ms, 0);
    }

    #[test]
    fn high_contrast_forces_calm_motion() {
        let theme = PummelTheme {
            mode: PummelThemeMode::HighContrastAaa,
            calm_mode: false,
            whimsical_injection: true,
        };
        assert!(!theme.whimsy_effective());
        let tokens = theme.resolve();
        assert_eq!(tokens.motion_duration_short, 0);
    }

    #[test]
    fn next_mode_cycles() {
        let t = PummelTheme {
            mode: PummelThemeMode::Dark,
            calm_mode: false,
            whimsical_injection: false,
        };
        assert_eq!(t.next_mode().mode, PummelThemeMode::Light);
        assert_eq!(t.next_mode().next_mode().mode, PummelThemeMode::WarmPaper);
        assert_eq!(
            t.next_mode().next_mode().next_mode().mode,
            PummelThemeMode::HighContrastAaa
        );
        assert_eq!(
            t.next_mode().next_mode().next_mode().next_mode().mode,
            PummelThemeMode::Dark
        );
    }

    #[test]
    fn contrast_ratio_white_on_black_is_max() {
        let ratio = contrast_ratio(
            Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            },
        );
        assert!((ratio - 21.0).abs() < 0.01);
    }

    #[test]
    fn contrast_grade_white_on_black_is_aaa() {
        assert_eq!(
            contrast_grade(
                Rgba {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 1.0,
                },
                Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 1.0,
                },
            ),
            ContrastGrade::Aaa
        );
    }
}
