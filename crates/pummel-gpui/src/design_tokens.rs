//! Pummel Design Tokens  -  Material 3 Expressive + Liquid Glass
//!
//! Shared design token definitions for both GPUI Desktop and Web Studio.
//! Single source of truth for colors, spacing, typography, motion, and glass effects.

#![forbid(unsafe_code)]

use gpui::{Rgba, rgb};
use serde::{Deserialize, Serialize};

/// Canonical Pummel theme modes aligned with Material 3 Expressive (M3E)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PummelThemeMode {
    /// Obsidian Dark  -  primary production mode
    #[default]
    Dark,
    /// Clean Light  -  daylight environments
    Light,
    /// Warm Paper  -  long-form analysis comfort
    WarmPaper,
    /// High Contrast AAA  -  accessibility first
    HighContrastAaa,
}

impl PummelThemeMode {
    pub fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::WarmPaper,
            Self::WarmPaper => Self::HighContrastAaa,
            Self::HighContrastAaa => Self::Dark,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::WarmPaper => "warm-paper",
            Self::HighContrastAaa => "high-contrast-aaa",
        }
    }
}

/// Spring configuration for Material 3 Expressive motion
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringConfig {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
    pub duration_ms: u16,
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self {
            stiffness: 170.0,
            damping: 18.0,
            mass: 1.0,
            duration_ms: 180,
        }
    }
}

impl SpringConfig {
    pub fn calm() -> Self {
        Self {
            stiffness: 500.0,
            damping: 45.0,
            mass: 1.0,
            duration_ms: 0,
        }
    }

    pub fn whimsical() -> Self {
        Self {
            stiffness: 220.0,
            damping: 12.0,
            mass: 1.0,
            duration_ms: 240,
        }
    }
}

/// Whimsy profile respecting Calm Mode and WCAG AAA precedence
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct WhimsyProfile {
    pub requested: bool,
    pub effective: bool,
    pub spring: SpringConfig,
    pub pulse_duration_ms: u16,
}

/// Complete M3E + Liquid Glass token set
#[derive(Debug, Clone, PartialEq)]
pub struct PummelDesignTokens {
    pub mode: PummelThemeMode,
    pub calm_mode: bool,
    pub whimsical_injection: bool,
    pub whimsy: WhimsyProfile,

    // Canvas & Surfaces
    pub canvas: Rgba,
    pub surface: Rgba,
    pub surface_alt: Rgba,
    pub surface_container: Rgba,
    pub surface_container_high: Rgba,

    // Glass / Frosted Effects (Liquid Glass)
    pub glass_1: Rgba,      // 8% opacity / heavy blur
    pub glass_2: Rgba,      // 12% opacity / medium blur
    pub glass_3: Rgba,      // 16% opacity / light blur
    pub glass_border: Rgba, // Hairline border on glass

    // Borders
    pub border_hairline: Rgba,
    pub border_subtle: Rgba,
    pub border_outline: Rgba,

    // Text
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub text_on_primary: Rgba,
    pub text_on_surface: Rgba,

    // Brand / Semantic
    pub primary: Rgba,
    pub primary_container: Rgba,
    pub primary_fg: Rgba,
    pub secondary: Rgba,
    pub secondary_container: Rgba,
    pub tertiary: Rgba,
    pub accent: Rgba,
    pub accent_container: Rgba,

    // Status
    pub success: Rgba,
    pub success_container: Rgba,
    pub warning: Rgba,
    pub warning_container: Rgba,
    pub error: Rgba,
    pub error_container: Rgba,

    // Motion
    pub motion_duration_short: u16,
    pub motion_duration_medium: u16,
    pub motion_duration_long: u16,
    pub spring: SpringConfig,

    // Spacing Scale (4px base)
    pub space_1: f32,  // 4px
    pub space_2: f32,  // 8px
    pub space_3: f32,  // 12px
    pub space_4: f32,  // 16px
    pub space_5: f32,  // 20px
    pub space_6: f32,  // 24px
    pub space_8: f32,  // 32px
    pub space_10: f32, // 40px
    pub space_12: f32, // 48px
    pub space_16: f32, // 64px

    // Border Radius
    pub radius_xs: f32,   // 4px
    pub radius_sm: f32,   // 8px
    pub radius_md: f32,   // 12px
    pub radius_lg: f32,   // 16px
    pub radius_xl: f32,   // 24px
    pub radius_2xl: f32,  // 32px
    pub radius_full: f32, // 9999px

    // Elevation / Shadow
    pub elevation_1: Rgba,
    pub elevation_2: Rgba,
    pub elevation_3: Rgba,

    // Typography Scale
    pub font_sans: &'static str,
    pub font_mono: &'static str,
    pub text_size_xs: f32,   // 11px
    pub text_size_sm: f32,   // 12px
    pub text_size_base: f32, // 13px
    pub text_size_lg: f32,   // 14px
    pub text_size_xl: f32,   // 16px
    pub text_size_2xl: f32,  // 20px
    pub text_size_3xl: f32,  // 24px
    pub text_size_4xl: f32,  // 32px
}

impl PummelDesignTokens {
    /// Resolve tokens for a given mode and accessibility flags
    pub fn resolve(mode: PummelThemeMode, calm_mode: bool, whimsical_injection: bool) -> Self {
        let effective_whimsy =
            whimsical_injection && !calm_mode && mode != PummelThemeMode::HighContrastAaa;

        let (spring, motion_short, motion_medium, motion_long, pulse_ms) = if calm_mode {
            (SpringConfig::calm(), 0, 0, 0, 0)
        } else if effective_whimsy {
            (SpringConfig::whimsical(), 120, 240, 360, 1400)
        } else {
            (SpringConfig::default(), 100, 180, 280, 0)
        };

        let whimsy = WhimsyProfile {
            requested: whimsical_injection,
            effective: effective_whimsy,
            spring,
            pulse_duration_ms: pulse_ms,
        };

        // Base 4px spacing scale
        let spacing = |n: u8| f32::from(n) * 4.0;

        match mode {
            PummelThemeMode::Dark => Self {
                mode,
                calm_mode,
                whimsical_injection,
                whimsy,
                // Canvas & Surfaces (Obsidian Dark)
                canvas: rgb(0x0B0E14),
                surface: rgb(0x121722),
                surface_alt: rgb(0x1A2232),
                surface_container: rgb(0x1E2A3E),
                surface_container_high: rgb(0x243046),

                // Liquid Glass  -  Dark mode frosted surfaces
                glass_1: Rgba {
                    r: 0.10,
                    g: 0.12,
                    b: 0.18,
                    a: 0.08,
                }, // Heavy frost
                glass_2: Rgba {
                    r: 0.12,
                    g: 0.15,
                    b: 0.22,
                    a: 0.12,
                }, // Medium frost
                glass_3: Rgba {
                    r: 0.15,
                    g: 0.18,
                    b: 0.28,
                    a: 0.16,
                }, // Light frost
                glass_border: Rgba {
                    r: 0.30,
                    g: 0.35,
                    b: 0.45,
                    a: 0.18,
                },

                // Borders
                border_hairline: rgb(0x28334A),
                border_subtle: rgb(0x334155),
                border_outline: rgb(0x475569),

                // Text
                text_primary: rgb(0xF1F5F9),
                text_secondary: rgb(0xCBD5E1),
                text_muted: rgb(0x94A3B8),
                text_on_primary: rgb(0xFFFFFF),
                text_on_surface: rgb(0xF1F5F9),

                // Brand / Semantic
                primary: rgb(0x7C3AED),
                primary_container: rgb(0x2E1B4E),
                primary_fg: rgb(0xFFFFFF),
                secondary: rgb(0x06B6D4),
                secondary_container: rgb(0x0E2D36),
                tertiary: rgb(0xA855F7),
                accent: rgb(0x06B6D4),
                accent_container: rgb(0x0E2D36),

                // Status
                success: rgb(0x10B981),
                success_container: rgb(0x064E3B),
                warning: rgb(0xF59E0B),
                warning_container: rgb(0x452A0A),
                error: rgb(0xEF4444),
                error_container: rgb(0x450A0A),

                // Motion
                motion_duration_short: motion_short,
                motion_duration_medium: motion_medium,
                motion_duration_long: motion_long,
                spring,

                // Spacing
                space_1: spacing(1),
                space_2: spacing(2),
                space_3: spacing(3),
                space_4: spacing(4),
                space_5: spacing(5),
                space_6: spacing(6),
                space_8: spacing(8),
                space_10: spacing(10),
                space_12: spacing(12),
                space_16: spacing(16),

                // Radius
                radius_xs: 4.0,
                radius_sm: 8.0,
                radius_md: 12.0,
                radius_lg: 16.0,
                radius_xl: 24.0,
                radius_2xl: 32.0,
                radius_full: 9999.0,

                // Elevation
                elevation_1: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.12,
                },
                elevation_2: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.20,
                },
                elevation_3: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.32,
                },

                // Typography
                font_sans: "Plus Jakarta Sans, system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
                font_mono: "JetBrains Mono, ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
                text_size_xs: 11.0,
                text_size_sm: 12.0,
                text_size_base: 13.0,
                text_size_lg: 14.0,
                text_size_xl: 16.0,
                text_size_2xl: 20.0,
                text_size_3xl: 24.0,
                text_size_4xl: 32.0,
            },

            PummelThemeMode::Light => Self {
                mode,
                calm_mode,
                whimsical_injection,
                whimsy,
                // Canvas & Surfaces (Clean Light)
                canvas: rgb(0xF8FAFC),
                surface: rgb(0xFFFFFF),
                surface_alt: rgb(0xF1F5F9),
                surface_container: rgb(0xE2E8F0),
                surface_container_high: rgb(0xCBD5E1),

                // Liquid Glass  -  Light mode frosted surfaces
                glass_1: Rgba {
                    r: 0.95,
                    g: 0.96,
                    b: 0.98,
                    a: 0.72,
                },
                glass_2: Rgba {
                    r: 0.92,
                    g: 0.94,
                    b: 0.96,
                    a: 0.64,
                },
                glass_3: Rgba {
                    r: 0.88,
                    g: 0.91,
                    b: 0.94,
                    a: 0.56,
                },
                glass_border: Rgba {
                    r: 0.60,
                    g: 0.65,
                    b: 0.72,
                    a: 0.24,
                },

                // Borders
                border_hairline: rgb(0xCBD5E1),
                border_subtle: rgb(0x94A3B8),
                border_outline: rgb(0x64748B),

                // Text
                text_primary: rgb(0x0F172A),
                text_secondary: rgb(0x334155),
                text_muted: rgb(0x64748B),
                text_on_primary: rgb(0xFFFFFF),
                text_on_surface: rgb(0x0F172A),

                // Brand / Semantic
                primary: rgb(0x5B2A86),
                primary_container: rgb(0xEDE9FE),
                primary_fg: rgb(0xFFFFFF),
                secondary: rgb(0x0891B2),
                secondary_container: rgb(0xCFFAFE),
                tertiary: rgb(0x7E22CE),
                accent: rgb(0x0891B2),
                accent_container: rgb(0xCFFAFE),

                // Status
                success: rgb(0x059669),
                success_container: rgb(0xD1FAE5),
                warning: rgb(0xD97706),
                warning_container: rgb(0xFEF3C7),
                error: rgb(0xDC2626),
                error_container: rgb(0xFEE2E2),

                // Motion
                motion_duration_short: motion_short,
                motion_duration_medium: motion_medium,
                motion_duration_long: motion_long,
                spring,

                // Spacing
                space_1: spacing(1),
                space_2: spacing(2),
                space_3: spacing(3),
                space_4: spacing(4),
                space_5: spacing(5),
                space_6: spacing(6),
                space_8: spacing(8),
                space_10: spacing(10),
                space_12: spacing(12),
                space_16: spacing(16),

                // Radius
                radius_xs: 4.0,
                radius_sm: 8.0,
                radius_md: 12.0,
                radius_lg: 16.0,
                radius_xl: 24.0,
                radius_2xl: 32.0,
                radius_full: 9999.0,

                // Elevation
                elevation_1: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.08,
                },
                elevation_2: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.12,
                },
                elevation_3: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.18,
                },

                // Typography
                font_sans: "Plus Jakarta Sans, system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
                font_mono: "JetBrains Mono, ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
                text_size_xs: 11.0,
                text_size_sm: 12.0,
                text_size_base: 13.0,
                text_size_lg: 14.0,
                text_size_xl: 16.0,
                text_size_2xl: 20.0,
                text_size_3xl: 24.0,
                text_size_4xl: 32.0,
            },

            PummelThemeMode::WarmPaper => Self {
                mode,
                calm_mode,
                whimsical_injection,
                whimsy,
                // Canvas & Surfaces (Warm Paper)
                canvas: rgb(0xFBF7F0),
                surface: rgb(0xFFFDF9),
                surface_alt: rgb(0xF3ECE0),
                surface_container: rgb(0xE8DFD0),
                surface_container_high: rgb(0xD6CBB8),

                // Liquid Glass  -  Warm Paper frosted surfaces
                glass_1: Rgba {
                    r: 0.98,
                    g: 0.96,
                    b: 0.92,
                    a: 0.68,
                },
                glass_2: Rgba {
                    r: 0.95,
                    g: 0.93,
                    b: 0.88,
                    a: 0.60,
                },
                glass_3: Rgba {
                    r: 0.92,
                    g: 0.89,
                    b: 0.83,
                    a: 0.52,
                },
                glass_border: Rgba {
                    r: 0.70,
                    g: 0.65,
                    b: 0.58,
                    a: 0.28,
                },

                // Borders
                border_hairline: rgb(0xD6CBB8),
                border_subtle: rgb(0xBDB5A6),
                border_outline: rgb(0xA89F90),

                // Text
                text_primary: rgb(0x1C1917),
                text_secondary: rgb(0x44403C),
                text_muted: rgb(0x78716C),
                text_on_primary: rgb(0xFFFFFF),
                text_on_surface: rgb(0x1C1917),

                // Brand / Semantic
                primary: rgb(0x5B2A86),
                primary_container: rgb(0xEDE9FE),
                primary_fg: rgb(0xFFFFFF),
                secondary: rgb(0x0E7490),
                secondary_container: rgb(0xCFFAFE),
                tertiary: rgb(0x7E22CE),
                accent: rgb(0x0E7490),
                accent_container: rgb(0xCFFAFE),

                // Status
                success: rgb(0x047857),
                success_container: rgb(0xD1FAE5),
                warning: rgb(0xB45309),
                warning_container: rgb(0xFEF3C7),
                error: rgb(0xB91C1C),
                error_container: rgb(0xFEE2E2),

                // Motion
                motion_duration_short: motion_short,
                motion_duration_medium: motion_medium,
                motion_duration_long: motion_long,
                spring,

                // Spacing
                space_1: spacing(1),
                space_2: spacing(2),
                space_3: spacing(3),
                space_4: spacing(4),
                space_5: spacing(5),
                space_6: spacing(6),
                space_8: spacing(8),
                space_10: spacing(10),
                space_12: spacing(12),
                space_16: spacing(16),

                // Radius
                radius_xs: 4.0,
                radius_sm: 8.0,
                radius_md: 12.0,
                radius_lg: 16.0,
                radius_xl: 24.0,
                radius_2xl: 32.0,
                radius_full: 9999.0,

                // Elevation
                elevation_1: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.06,
                },
                elevation_2: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.10,
                },
                elevation_3: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.14,
                },

                // Typography
                font_sans: "Plus Jakarta Sans, system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
                font_mono: "JetBrains Mono, ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
                text_size_xs: 11.0,
                text_size_sm: 12.0,
                text_size_base: 13.0,
                text_size_lg: 14.0,
                text_size_xl: 16.0,
                text_size_2xl: 20.0,
                text_size_3xl: 24.0,
                text_size_4xl: 32.0,
            },

            PummelThemeMode::HighContrastAaa => Self {
                mode,
                calm_mode,
                whimsical_injection,
                whimsy,
                // Canvas & Surfaces (High Contrast AAA)
                canvas: rgb(0x000000),
                surface: rgb(0x0A0A0A),
                surface_alt: rgb(0x141414),
                surface_container: rgb(0x1E1E1E),
                surface_container_high: rgb(0x282828),

                // Liquid Glass  -  High Contrast (minimal frost, strong borders)
                glass_1: Rgba {
                    r: 0.05,
                    g: 0.05,
                    b: 0.05,
                    a: 0.90,
                },
                glass_2: Rgba {
                    r: 0.08,
                    g: 0.08,
                    b: 0.08,
                    a: 0.92,
                },
                glass_3: Rgba {
                    r: 0.10,
                    g: 0.10,
                    b: 0.10,
                    a: 0.94,
                },
                glass_border: rgb(0xFFFFFF),

                // Borders
                border_hairline: rgb(0xFFFFFF),
                border_subtle: rgb(0xE2E8F0),
                border_outline: rgb(0xFFFFFF),

                // Text
                text_primary: rgb(0xFFFFFF),
                text_secondary: rgb(0xE2E8F0),
                text_muted: rgb(0xCBD5E1),
                text_on_primary: rgb(0x000000),
                text_on_surface: rgb(0xFFFFFF),

                // Brand / Semantic
                primary: rgb(0xC4B5FD),
                primary_container: rgb(0x2E1B4E),
                primary_fg: rgb(0x000000),
                secondary: rgb(0xFFD54F),
                secondary_container: rgb(0x1A1A0A),
                tertiary: rgb(0xD8B4FE),
                accent: rgb(0xFFD54F),
                accent_container: rgb(0x1A1A0A),

                // Status
                success: rgb(0x6EE7B7),
                success_container: rgb(0x064E3B),
                warning: rgb(0xFDE047),
                warning_container: rgb(0x452A0A),
                error: rgb(0xFCA5A5),
                error_container: rgb(0x450A0A),

                // Motion (Calm mode enforced in High Contrast)
                motion_duration_short: 0,
                motion_duration_medium: 0,
                motion_duration_long: 0,
                spring: SpringConfig::calm(),

                // Spacing
                space_1: spacing(1),
                space_2: spacing(2),
                space_3: spacing(3),
                space_4: spacing(4),
                space_5: spacing(5),
                space_6: spacing(6),
                space_8: spacing(8),
                space_10: spacing(10),
                space_12: spacing(12),
                space_16: spacing(16),

                // Radius
                radius_xs: 4.0,
                radius_sm: 8.0,
                radius_md: 12.0,
                radius_lg: 16.0,
                radius_xl: 24.0,
                radius_2xl: 32.0,
                radius_full: 9999.0,

                // Elevation
                elevation_1: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                },
                elevation_2: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                },
                elevation_3: Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                },

                // Typography
                font_sans: "Plus Jakarta Sans, system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
                font_mono: "JetBrains Mono, ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
                text_size_xs: 12.0,
                text_size_sm: 13.0,
                text_size_base: 14.0,
                text_size_lg: 15.0,
                text_size_xl: 17.0,
                text_size_2xl: 22.0,
                text_size_3xl: 28.0,
                text_size_4xl: 36.0,
            },
        }
    }

    /// Get CSS custom property string for Web Studio integration
    pub fn to_css_vars(&self) -> String {
        let mut css = String::new();
        css.push_str(":root {\n");

        macro_rules! add_color {
            ($name:ident, $val:expr) => {
                css.push_str(&format!(
                    "  --pummel-{}: {};\n",
                    stringify!($name).replace("_", "-"),
                    format_rgba($val)
                ));
            };
        }

        macro_rules! add_float {
            ($name:ident, $val:expr) => {
                css.push_str(&format!(
                    "  --pummel-{}: {}px;\n",
                    stringify!($name).replace("_", "-"),
                    $val
                ));
            };
        }

        macro_rules! add_int {
            ($name:ident, $val:expr) => {
                css.push_str(&format!(
                    "  --pummel-{}: {};\n",
                    stringify!($name).replace("_", "-"),
                    $val
                ));
            };
        }

        fn format_rgba(c: Rgba) -> String {
            let r = (c.r * 255.0).round() as u8;
            let g = (c.g * 255.0).round() as u8;
            let b = (c.b * 255.0).round() as u8;
            let a = c.a;
            if a >= 1.0 {
                format!("#{:02X}{:02X}{:02X}", r, g, b)
            } else {
                format!("rgba({}, {}, {}, {:.2})", r, g, b, a)
            }
        }

        // Colors
        add_color!(canvas, self.canvas);
        add_color!(surface, self.surface);
        add_color!(surface_alt, self.surface_alt);
        add_color!(surface_container, self.surface_container);
        add_color!(surface_container_high, self.surface_container_high);
        add_color!(glass_1, self.glass_1);
        add_color!(glass_2, self.glass_2);
        add_color!(glass_3, self.glass_3);
        add_color!(glass_border, self.glass_border);
        add_color!(border_hairline, self.border_hairline);
        add_color!(border_subtle, self.border_subtle);
        add_color!(border_outline, self.border_outline);
        add_color!(text_primary, self.text_primary);
        add_color!(text_secondary, self.text_secondary);
        add_color!(text_muted, self.text_muted);
        add_color!(text_on_primary, self.text_on_primary);
        add_color!(text_on_surface, self.text_on_surface);
        add_color!(primary, self.primary);
        add_color!(primary_container, self.primary_container);
        add_color!(primary_fg, self.primary_fg);
        add_color!(secondary, self.secondary);
        add_color!(secondary_container, self.secondary_container);
        add_color!(tertiary, self.tertiary);
        add_color!(accent, self.accent);
        add_color!(accent_container, self.accent_container);
        add_color!(success, self.success);
        add_color!(success_container, self.success_container);
        add_color!(warning, self.warning);
        add_color!(warning_container, self.warning_container);
        add_color!(error, self.error);
        add_color!(error_container, self.error_container);
        add_color!(elevation_1, self.elevation_1);
        add_color!(elevation_2, self.elevation_2);
        add_color!(elevation_3, self.elevation_3);

        // Spacing
        add_float!(space_1, self.space_1);
        add_float!(space_2, self.space_2);
        add_float!(space_3, self.space_3);
        add_float!(space_4, self.space_4);
        add_float!(space_5, self.space_5);
        add_float!(space_6, self.space_6);
        add_float!(space_8, self.space_8);
        add_float!(space_10, self.space_10);
        add_float!(space_12, self.space_12);
        add_float!(space_16, self.space_16);

        // Radius
        add_float!(radius_xs, self.radius_xs);
        add_float!(radius_sm, self.radius_sm);
        add_float!(radius_md, self.radius_md);
        add_float!(radius_lg, self.radius_lg);
        add_float!(radius_xl, self.radius_xl);
        add_float!(radius_2xl, self.radius_2xl);
        add_float!(radius_full, self.radius_full);

        // Motion
        add_int!(motion_duration_short, self.motion_duration_short);
        add_int!(motion_duration_medium, self.motion_duration_medium);
        add_int!(motion_duration_long, self.motion_duration_long);

        // Typography
        css.push_str(&format!("  --pummel-font-sans: {};\n", self.font_sans));
        css.push_str(&format!("  --pummel-font-mono: {};\n", self.font_mono));
        add_float!(text_size_xs, self.text_size_xs);
        add_float!(text_size_sm, self.text_size_sm);
        add_float!(text_size_base, self.text_size_base);
        add_float!(text_size_lg, self.text_size_lg);
        add_float!(text_size_xl, self.text_size_xl);
        add_float!(text_size_2xl, self.text_size_2xl);
        add_float!(text_size_3xl, self.text_size_3xl);
        add_float!(text_size_4xl, self.text_size_4xl);

        // Mode & flags
        css.push_str(&format!("  --pummel-mode: {};\n", self.mode.as_str()));
        css.push_str(&format!("  --pummel-calm-mode: {};\n", self.calm_mode));
        css.push_str(&format!(
            "  --pummel-whimsy-effective: {};\n",
            self.whimsy.effective
        ));

        css.push_str("}\n");
        css
    }
}

impl Default for PummelDesignTokens {
    fn default() -> Self {
        Self::resolve(PummelThemeMode::Dark, false, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [PummelThemeMode; 4] = [
        PummelThemeMode::Dark,
        PummelThemeMode::Light,
        PummelThemeMode::WarmPaper,
        PummelThemeMode::HighContrastAaa,
    ];

    #[test]
    fn every_mode_resolves_a_complete_token_set() {
        for mode in MODES {
            let tokens = PummelDesignTokens::resolve(mode, false, false);
            assert_eq!(tokens.mode, mode);
            assert!(tokens.space_1 < tokens.space_2);
            assert!(tokens.radius_sm < tokens.radius_lg);
            assert!(tokens.text_size_xs < tokens.text_size_4xl);
            assert_ne!(tokens.canvas, tokens.text_primary);
            assert!(tokens.glass_2.a > 0.0);
        }
    }

    #[test]
    fn calm_mode_disables_whimsy_motion() {
        let tokens = PummelDesignTokens::resolve(PummelThemeMode::Dark, true, true);
        assert!(tokens.calm_mode);
        assert!(tokens.whimsical_injection);
        assert!(!tokens.whimsy.effective);
        assert_eq!(tokens.whimsy.pulse_duration_ms, 0);
        assert_eq!(tokens.motion_duration_medium, 0);
    }

    #[test]
    fn high_contrast_forces_calm_motion_and_strong_borders() {
        let tokens = PummelDesignTokens::resolve(PummelThemeMode::HighContrastAaa, false, true);
        assert!(!tokens.whimsy.effective);
        assert_eq!(tokens.motion_duration_short, 0);
        assert_eq!(tokens.glass_border, rgb(0xFFFFFF));
        assert_eq!(tokens.text_primary, rgb(0xFFFFFF));
    }

    #[test]
    fn whimsy_is_effective_only_when_all_conditions_hold() {
        let effective = PummelDesignTokens::resolve(PummelThemeMode::Dark, false, true);
        assert!(effective.whimsy.effective);
        assert!(effective.whimsy.pulse_duration_ms > 0);

        let not_requested = PummelDesignTokens::resolve(PummelThemeMode::Dark, false, false);
        assert!(!not_requested.whimsy.effective);
    }

    #[test]
    fn css_vars_expose_glass_mode_and_spacing() {
        let css =
            PummelDesignTokens::resolve(PummelThemeMode::WarmPaper, false, false).to_css_vars();
        assert!(css.starts_with(":root {\n"));
        assert!(css.contains("--pummel-glass-2:"));
        assert!(css.contains("--pummel-mode: warm-paper;"));
        assert!(css.contains("--pummel-space-4: 16px;"));
        assert!(css.contains("--pummel-radius-xl: 24px;"));
        assert!(css.contains("--pummel-calm-mode: false;"));
    }
}
