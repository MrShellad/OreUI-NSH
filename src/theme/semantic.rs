//! Layer 2: Semantic Design Tokens.
//!
//! Resolves Primitive tokens according to the 5 mandatory host environment signals:
//! - `ColorScheme` (Dark / Light)
//! - `Contrast` (Normal / High)
//! - `FontScale` (`f32`)
//! - `ReducedMotion` (`bool`)
//! - `Direction` (LTR / RTL)

use nsh_core::Color;

use super::primitive as p;

/// Host color scheme signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorScheme {
    /// Minecraft Bedrock Ore UI signature dark mode (default).
    #[default]
    Dark,
    /// Light surface adaptation preserving Ore UI contrast and 3D bevels.
    Light,
}

/// Host contrast preference signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Contrast {
    /// Standard Ore UI contrast.
    #[default]
    Normal,
    /// High-contrast accessibility mode (stronger borders, focus rings, and text contrast).
    High,
}

/// Layout writing direction signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    /// Left-to-right.
    #[default]
    Ltr,
    /// Right-to-left.
    Rtl,
}

/// Host environment signals that every `nsh-oreui` component reacts to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostSignals {
    /// Active color scheme (Light / Dark).
    pub color_scheme: ColorScheme,
    /// Active contrast mode (Normal / High).
    pub contrast: Contrast,
    /// Font scaling factor (clamped to `0.75..=2.5`).
    pub font_scale: f32,
    /// MC Bedrock GUI Scale factor (clamped to `0.5..=4.0`), uniformly scaling
    /// `unit`, `space_step`, borders, 3D lips, control heights, and typography together.
    pub ui_scale: f32,
    /// Whether reduced motion is enabled.
    pub reduced_motion: bool,
    /// Layout direction (LTR / RTL).
    pub direction: Direction,
}

impl Default for HostSignals {
    fn default() -> Self {
        Self {
            color_scheme: ColorScheme::Dark,
            contrast: Contrast::Normal,
            font_scale: 1.0,
            ui_scale: 1.0,
            reduced_motion: false,
            direction: Direction::Ltr,
        }
    }
}

/// Interactive accent ramp with rest, hover, pressed, highlight bevel, shadow lip, and foreground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentRamp {
    /// Resting fill color.
    pub bg: Color,
    /// Hover fill color.
    pub bg_hover: Color,
    /// Pressed fill color.
    pub bg_pressed: Color,
    /// Top/left inner specular highlight bevel.
    pub highlight: Color,
    /// Hover inner highlight bevel.
    pub highlight_hover: Color,
    /// Pressed inner highlight bevel.
    pub highlight_pressed: Color,
    /// Bottom 3D lip shadow color.
    pub shadow: Color,
    /// Foreground text / icon color.
    pub fg: Color,
}

/// Semantic Design Tokens derived from Primitive tokens + HostSignals.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticTokens {
    /// Primary surface background (`bg.surface`).
    pub bg_surface: Color,
    /// Raised container/panel surface (`bg.surface.raised`).
    pub bg_surface_raised: Color,
    /// Sunken input/track surface (`bg.surface.sunken`).
    pub bg_surface_sunken: Color,
    /// Deepest backdrop surface (`bg.surface.deep`).
    pub bg_surface_deep: Color,
    /// Modal / drawer scrim overlay (`bg.overlay`).
    pub bg_overlay: Color,

    /// Primary body text (`text.primary`).
    pub text_primary: Color,
    /// Secondary / dim text (`text.secondary`).
    pub text_secondary: Color,
    /// Muted / placeholder text (`text.muted`).
    pub text_muted: Color,
    /// Disabled text (`text.disabled`).
    pub text_disabled: Color,
    /// Subtle text drop shadow (`text.shadow`).
    pub text_shadow: Color,

    /// Default outer pixel border (`border.default`).
    pub border_default: Color,
    /// Keyboard focus ring border (`border.focus`).
    pub border_focus: Color,
    /// Disabled outer border (`border.disabled`).
    pub border_disabled: Color,
    /// Subtle divider line (`border.divider`).
    pub border_divider: Color,

    /// Surface top/left bevel highlight (`bevel.highlight`).
    pub bevel_highlight: Color,
    /// Surface bottom/right bevel shadow (`bevel.shadow`).
    pub bevel_shadow: Color,

    /// Disabled control fill.
    pub disabled_bg: Color,
    /// Disabled control 3D lip shadow.
    pub disabled_shadow: Color,

    /// Text selection highlight fill (`selection.bg`).
    ///
    /// Uses explicit `< 1.0` alpha so `nsh_core::selection::highlight_color` preserves
    /// the tuned opacity across Windows RichEdit, GPUI, macOS, iOS, and Web, guaranteeing
    /// WCAG AAA (>= 7:1) contrast with `text_primary` (which NSH preserves inside selections).
    pub selection_bg: Color,

    /// Primary (Green) accent ramp.
    pub primary: AccentRamp,
    /// Secondary (Light Gray) accent ramp.
    pub secondary: AccentRamp,
    /// Neutral (Dark/Mid Gray) accent ramp.
    pub neutral: AccentRamp,
    /// Destructive (Red) accent ramp.
    pub destructive: AccentRamp,
    /// Legends (Cyan) accent ramp.
    pub legends: AccentRamp,
    /// Dungeons (Warm Orange) accent ramp.
    pub dungeons: AccentRamp,
    /// Gold accent ramp.
    pub gold: AccentRamp,
    /// Realms (Purple) accent ramp.
    pub realms: AccentRamp,

    /// Status: Success fill & foreground.
    pub status_success_bg: Color,
    /// Status: Success foreground.
    pub status_success_fg: Color,
    /// Status: Info fill.
    pub status_info_bg: Color,
    /// Status: Info foreground.
    pub status_info_fg: Color,
    /// Status: Warning / Notice fill.
    pub status_warning_bg: Color,
    /// Status: Warning / Notice foreground.
    pub status_warning_fg: Color,
    /// Status: Danger fill.
    pub status_danger_bg: Color,
    /// Status: Danger foreground.
    pub status_danger_fg: Color,

    /// OreUI Tag tint fills & dark foregrounds (matching `ore-tag` spec).
    pub tag_primary_bg: Color,
    /// Tag primary foreground.
    pub tag_primary_fg: Color,
    /// Tag informative tint fill.
    pub tag_info_bg: Color,
    /// Tag informative foreground.
    pub tag_info_fg: Color,
    /// Tag notice tint fill.
    pub tag_notice_bg: Color,
    /// Tag notice foreground.
    pub tag_notice_fg: Color,
    /// Tag neutral fill.
    pub tag_neutral_bg: Color,
    /// Tag neutral foreground.
    pub tag_neutral_fg: Color,
    /// Tag realms tint fill.
    pub tag_realms_bg: Color,
    /// Tag realms foreground.
    pub tag_realms_fg: Color,
    /// Tag danger tint fill.
    pub tag_danger_bg: Color,
    /// Tag danger foreground.
    pub tag_danger_fg: Color,

    /// Pixel unit (`2.0` pt × `ui_scale`).
    pub unit: f32,
    /// Base spacing step (`4.0` pt × `ui_scale`).
    pub space_step: f32,
    /// Resolved MC Bedrock GUI Scale factor (`0.5..=4.0`).
    pub ui_scale: f32,
    /// Motion duration in milliseconds (`0.0` when `reduced_motion` is true).
    pub motion_fast_ms: f32,
    /// Scaled body font size in points.
    pub font_size_body: f32,
    /// Scaled small font size in points.
    pub font_size_sm: f32,
    /// Scaled heading font size in points.
    pub font_size_heading: f32,
    /// Body font stack (overridable by app to inject open-source pixel fonts).
    pub font_body: String,
    /// Display font stack.
    pub font_display: String,
    /// Monospace font stack.
    pub font_mono: String,
}

impl SemanticTokens {
    /// Resolve semantic tokens for the given host signals and optional custom font overrides.
    pub fn resolve(
        signals: HostSignals,
        font_body_override: Option<&str>,
        font_display_override: Option<&str>,
    ) -> Self {
        let ui_scale = signals.ui_scale.clamp(0.5, 4.0);
        let font_scale = signals.font_scale.clamp(0.75, 2.5) * ui_scale;
        let high = signals.contrast == Contrast::High;

        let (
            bg_surface,
            bg_surface_raised,
            bg_surface_sunken,
            bg_surface_deep,
            text_primary,
            text_secondary,
            text_muted,
            border_default,
            border_focus,
        ) = match signals.color_scheme {
            ColorScheme::Dark => (
                p::GRAY_70,
                p::GRAY_80,
                p::GRAY_90,
                p::GRAY_100,
                p::WHITE,
                if high { p::WHITE } else { p::GRAY_30 },
                if high { p::GRAY_20 } else { p::GRAY_40 },
                if high { p::WHITE } else { p::GRAY_100 },
                if high { p::YELLOW_10 } else { p::WHITE },
            ),
            ColorScheme::Light => (
                p::GRAY_20,
                p::GRAY_10,
                p::GRAY_30,
                p::GRAY_40,
                p::GRAY_100,
                if high { p::BLACK } else { p::GRAY_70 },
                if high { p::GRAY_80 } else { p::GRAY_60 },
                if high { p::BLACK } else { p::GRAY_100 },
                if high { p::BLUE_30 } else { p::BLUE_20 },
            ),
        };

        let bevel_highlight = p::mix_srgb(bg_surface, p::WHITE, if high { 0.35 } else { 0.20 });
        let bevel_shadow = p::mix_srgb(bg_surface, p::BLACK, if high { 0.45 } else { 0.30 });
        let border_divider = p::mix_srgb(bg_surface, p::BLACK, if high { 0.25 } else { 0.08 });

        // Exact official Minecraft Bedrock 1.27 (`menus-theme` / `menus-atlas`) accent ramps:
        // Rest -> 1 full ramp step darker on Hover (except Neutral -> GRAY_60 `#58585a`)
        // combined with doubled white inner-bevel specular highlight in `BevelStyle`.
        let primary = AccentRamp {
            bg: p::GREEN_50,
            bg_hover: p::GREEN_60,
            bg_pressed: p::GREEN_70,
            highlight: p::mix_srgb(p::GREEN_50, p::WHITE, 0.20),
            highlight_hover: p::mix_srgb(p::GREEN_60, p::WHITE, 0.40),
            highlight_pressed: p::mix_srgb(p::GREEN_70, p::WHITE, 0.20),
            shadow: p::GREEN_70,
            fg: p::WHITE,
        };

        let secondary = AccentRamp {
            bg: p::GRAY_30,
            bg_hover: p::GRAY_40,
            bg_pressed: p::GRAY_40,
            highlight: p::mix_srgb(p::GRAY_30, p::WHITE, 0.60),
            highlight_hover: p::mix_srgb(p::GRAY_40, p::WHITE, 0.80),
            highlight_pressed: p::mix_srgb(p::GRAY_40, p::WHITE, 0.20),
            shadow: p::GRAY_60,
            fg: p::GRAY_100,
        };

        let neutral = AccentRamp {
            bg: p::GRAY_70,
            bg_hover: p::GRAY_60,
            bg_pressed: p::GRAY_80,
            highlight: p::mix_srgb(p::GRAY_70, p::WHITE, 0.20),
            highlight_hover: p::mix_srgb(p::GRAY_60, p::WHITE, 0.40),
            highlight_pressed: p::mix_srgb(p::GRAY_80, p::WHITE, 0.20),
            shadow: p::GRAY_80,
            fg: p::WHITE,
        };

        let destructive = AccentRamp {
            bg: p::RED_50,
            bg_hover: p::RED_60,
            bg_pressed: p::RED_80,
            highlight: p::mix_srgb(p::RED_50, p::WHITE, 0.20),
            highlight_hover: p::mix_srgb(p::RED_60, p::WHITE, 0.40),
            highlight_pressed: p::mix_srgb(p::RED_80, p::WHITE, 0.20),
            shadow: p::RED_80,
            fg: p::WHITE,
        };

        let legends = AccentRamp {
            bg: p::LEGENDS_30,
            bg_hover: p::LEGENDS_40,
            bg_pressed: p::LEGENDS_40,
            highlight: p::LEGENDS_10,
            highlight_hover: p::LEGENDS_10,
            highlight_pressed: p::LEGENDS_20,
            shadow: p::LEGENDS_50,
            fg: p::GRAY_100,
        };

        let dungeons = AccentRamp {
            bg: p::DUNGEONS_30,
            bg_hover: p::DUNGEONS_40,
            bg_pressed: p::DUNGEONS_40,
            highlight: p::DUNGEONS_10,
            highlight_hover: p::DUNGEONS_10,
            highlight_pressed: p::DUNGEONS_20,
            shadow: p::DUNGEONS_50,
            fg: p::GRAY_100,
        };

        let gold = AccentRamp {
            bg: p::GOLD_30,
            bg_hover: p::GOLD_40,
            bg_pressed: p::GOLD_40,
            highlight: p::GOLD_20,
            highlight_hover: p::GOLD_10,
            highlight_pressed: p::GOLD_30,
            shadow: p::GOLD_50,
            fg: p::GRAY_100,
        };

        let realms = AccentRamp {
            bg: p::PURPLE_50,
            bg_hover: p::PURPLE_60,
            bg_pressed: p::PURPLE_70,
            highlight: p::mix_srgb(p::PURPLE_50, p::WHITE, 0.20),
            highlight_hover: p::mix_srgb(p::PURPLE_60, p::WHITE, 0.40),
            highlight_pressed: p::mix_srgb(p::PURPLE_70, p::WHITE, 0.20),
            shadow: p::PURPLE_70,
            fg: p::WHITE,
        };

        Self {
            bg_surface,
            bg_surface_raised,
            bg_surface_sunken,
            bg_surface_deep,
            bg_overlay: p::with_alpha(p::BLACK, 0.65),

            text_primary,
            text_secondary,
            text_muted,
            text_disabled: p::GRAY_60,
            text_shadow: p::BLACK_OPACITY_30,

            border_default,
            border_focus,
            border_disabled: p::GRAY_60,
            border_divider,

            bevel_highlight,
            bevel_shadow,

            disabled_bg: p::GRAY_40,
            disabled_shadow: p::GRAY_50,
            selection_bg: match signals.color_scheme {
                ColorScheme::Dark => p::with_alpha(p::BLUE_30, if high { 0.90 } else { 0.80 }),
                ColorScheme::Light => p::with_alpha(p::BLUE_20, if high { 0.42 } else { 0.30 }),
            },

            primary,
            secondary,
            neutral,
            destructive,
            legends,
            dungeons,
            gold,
            realms,

            status_success_bg: p::GREEN_50,
            status_success_fg: p::WHITE,
            status_info_bg: p::BLUE_20,
            status_info_fg: p::WHITE,
            status_warning_bg: p::ORANGE_20,
            status_warning_fg: p::WHITE,
            status_danger_bg: p::RED_50,
            status_danger_fg: p::WHITE,

            tag_primary_bg: p::GREEN_30,
            tag_primary_fg: p::GRAY_100,
            tag_info_bg: p::BLUE_10,
            tag_info_fg: p::GRAY_100,
            tag_notice_bg: p::YELLOW_10,
            tag_notice_fg: p::GRAY_100,
            tag_neutral_bg: p::GRAY_100,
            tag_neutral_fg: p::WHITE,
            tag_realms_bg: p::PURPLE_10,
            tag_realms_fg: p::GRAY_100,
            tag_danger_bg: p::RED_10,
            tag_danger_fg: p::GRAY_100,

            unit: p::UNIT * ui_scale,
            space_step: p::SPACE_STEP * ui_scale,
            ui_scale,
            motion_fast_ms: if signals.reduced_motion {
                0.0
            } else {
                p::MOTION_FAST_MS
            },
            font_size_body: p::FONT_SIZE_BODY_BASE * font_scale,
            font_size_sm: 14.0 * font_scale,
            font_size_heading: 20.0 * font_scale,
            font_body: font_body_override
                .unwrap_or(p::FONT_BODY_DEFAULT)
                .to_owned(),
            font_display: font_display_override
                .unwrap_or(p::FONT_DISPLAY_DEFAULT)
                .to_owned(),
            font_mono: p::FONT_MONO_DEFAULT.to_owned(),
        }
    }
}
