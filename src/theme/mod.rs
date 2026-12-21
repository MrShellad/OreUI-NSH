//! Three-layer OreUI design token system:
//! `primitive` (Layer 1) -> `semantic` (Layer 2) -> `component` (Layer 3).

pub mod component;
pub mod primitive;
pub mod semantic;

use std::sync::Arc;

use nsh_core::prelude::*;

pub use component::{
    ButtonTokens, ComponentTokens, InputTokens, OreVariant, OverlayTokens, SurfaceTokens,
};
pub use semantic::{AccentRamp, ColorScheme, Contrast, Direction, HostSignals, SemanticTokens};

/// Resolved OreUI theme snapshot containing host signals, semantic tokens, and component tokens.
#[derive(Debug, Clone, PartialEq)]
pub struct OreTheme {
    /// Active host environment signals.
    pub signals: HostSignals,
    /// Layer 2 semantic tokens.
    pub semantic: SemanticTokens,
    /// Layer 3 component tokens.
    pub component: ComponentTokens,
}

impl Default for OreTheme {
    fn default() -> Self {
        Self::resolve(HostSignals::default(), None, None)
    }
}

impl OreTheme {
    /// Resolve a complete `OreTheme` from host signals and optional font overrides.
    pub fn resolve(
        signals: HostSignals,
        font_body_override: Option<&str>,
        font_display_override: Option<&str>,
    ) -> Self {
        let semantic =
            SemanticTokens::resolve(signals, font_body_override, font_display_override);
        let component = ComponentTokens::from_semantic(&semantic);
        Self {
            signals,
            semantic,
            component,
        }
    }

    /// Export semantic & component tokens as JSON for external tooling / theme files.
    pub fn to_json_pretty(&self) -> String {
        let hex = |c: nsh_core::Color| format!("#{:08x}", c.0);
        serde_json::to_string_pretty(&serde_json::json!({
            "colorScheme": match self.signals.color_scheme {
                ColorScheme::Dark => "dark",
                ColorScheme::Light => "light",
            },
            "contrast": match self.signals.contrast {
                Contrast::Normal => "normal",
                Contrast::High => "high",
            },
            "fontScale": self.signals.font_scale,
            "reducedMotion": self.signals.reduced_motion,
            "direction": match self.signals.direction {
                Direction::Ltr => "ltr",
                Direction::Rtl => "rtl",
            },
            "semantic": {
                "bg.surface": hex(self.semantic.bg_surface),
                "bg.surface.raised": hex(self.semantic.bg_surface_raised),
                "bg.surface.sunken": hex(self.semantic.bg_surface_sunken),
                "bg.surface.deep": hex(self.semantic.bg_surface_deep),
                "bg.overlay": hex(self.semantic.bg_overlay),
                "text.primary": hex(self.semantic.text_primary),
                "text.secondary": hex(self.semantic.text_secondary),
                "text.muted": hex(self.semantic.text_muted),
                "text.disabled": hex(self.semantic.text_disabled),
                "border.default": hex(self.semantic.border_default),
                "border.focus": hex(self.semantic.border_focus),
                "border.disabled": hex(self.semantic.border_disabled),
                "border.divider": hex(self.semantic.border_divider),
                "bevel.highlight": hex(self.semantic.bevel_highlight),
                "bevel.shadow": hex(self.semantic.bevel_shadow),
                "selection.bg": hex(self.semantic.selection_bg),
                "status.success": hex(self.semantic.status_success_bg),
                "status.info": hex(self.semantic.status_info_bg),
                "status.warning": hex(self.semantic.status_warning_bg),
                "status.danger": hex(self.semantic.status_danger_bg),
                "font.body": self.semantic.font_body,
                "font.display": self.semantic.font_display,
                "font.mono": self.semantic.font_mono,
                "unit": self.semantic.unit,
                "spaceStep": self.semantic.space_step,
                "motionFastMs": self.semantic.motion_fast_ms,
            }
        }))
        .unwrap_or_default()
    }
}

/// Context wrapper holding the active reactive `OreTheme`.
#[derive(Clone)]
struct ThemeContext(Arc<OreTheme>);

/// Provide an `OreTheme` to the current component subtree.
pub fn provide_theme(theme: OreTheme) {
    provide_context(ThemeContext(Arc::new(theme)));
}

/// Read the active `OreTheme` from the nearest `provide_theme` / `ThemeScope`,
/// or fall back to the default Bedrock Dark OreUI theme.
pub fn theme() -> Arc<OreTheme> {
    use_context::<ThemeContext>()
        .map(|ctx| ctx.0)
        .unwrap_or_else(|| Arc::new(OreTheme::default()))
}

/// Default OreUI dark theme JSON.
pub fn default_theme_json() -> String {
    OreTheme::default().to_json_pretty()
}

/// High-contrast OreUI theme JSON.
pub fn high_contrast_theme_json() -> String {
    OreTheme::resolve(
        HostSignals {
            contrast: Contrast::High,
            ..HostSignals::default()
        },
        None,
        None,
    )
    .to_json_pretty()
}
