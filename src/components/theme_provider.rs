//! `ThemeProvider`: OreUI theme scope component for Rust & TSX apps.
//!
//! Resolves `color_scheme`, `contrast`, `ui_scale`, and `reduced_motion` into an
//! [`OreTheme`] provided via NSH context to all descendant `nsh-oreui` components,
//! while cascading `font_family` reactively to all text and input descendants
//! without remounting the subtree when only the UI font changes.

use nsh_core::prelude::*;

use crate::theme::{ColorScheme, Contrast, Direction, HostSignals, OreTheme, provide_theme};

/// Props for [`ThemeProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThemeProviderProps {
    /// Color scheme preference (`"dark"` | `"light"` | `"system"`, default `"dark"`).
    pub color_scheme: Prop<Option<SharedString>>,
    /// Contrast preference (`"normal"` | `"high"`, default `"normal"`).
    pub contrast: Prop<Option<SharedString>>,
    /// Global Bedrock OreUI scale multiplier (`0.5..=4.0`, default `1.0`).
    #[prop(default = 1.0)]
    pub ui_scale: Prop<f32>,
    /// Reduced-motion accessibility flag (`true` collapses OreUI motion durations to `0ms`).
    #[prop(default)]
    pub reduced_motion: Prop<bool>,
    /// Optional global CSS font family stack inherited by all descendant text and inputs.
    pub font_family: Prop<Option<SharedString>>,
    /// Subtree evaluated under the resolved [`OreTheme`] context.
    pub children: Prop<Children>,
}

fn resolve_signals(
    scheme_raw: Option<&str>,
    contrast_raw: Option<&str>,
    ui_scale: f32,
    reduced_motion: bool,
) -> HostSignals {
    let color_scheme = match scheme_raw
        .map(str::trim)
        .unwrap_or("dark")
        .to_ascii_lowercase()
        .as_str()
    {
        "light" => ColorScheme::Light,
        "system" => {
            if nsh_core::element::dark() {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            }
        }
        _ => ColorScheme::Dark,
    };

    let contrast = match contrast_raw
        .map(str::trim)
        .unwrap_or("normal")
        .to_ascii_lowercase()
        .as_str()
    {
        "high" => Contrast::High,
        _ => Contrast::Normal,
    };

    let direction = if nsh_core::element::layout_rtl() {
        Direction::Rtl
    } else {
        Direction::Ltr
    };

    let system_reduced = nsh_core::element::reduce_motion();

    HostSignals {
        color_scheme,
        contrast,
        font_scale: 1.0,
        ui_scale: if ui_scale.is_finite() {
            ui_scale.clamp(0.5, 4.0)
        } else {
            1.0
        },
        reduced_motion: reduced_motion || system_reduced,
        direction,
    }
}

/// Provides a resolved [`OreTheme`] context and reactive inherited UI `font_family` to its subtree.
#[component]
pub fn ThemeProvider(props: ThemeProviderProps) -> impl IntoElement {
    let scheme = props.color_scheme.get_untracked();
    let contrast = props.contrast.get_untracked();
    let signals = resolve_signals(
        scheme.as_deref(),
        contrast.as_deref(),
        props.ui_scale.get_untracked(),
        props.reduced_motion.get_untracked(),
    );
    provide_theme(OreTheme::resolve(signals, None, None));

    let font_prop = props.font_family;

    view()
        .flex_1()
        .w_full()
        .h_full()
        .flex_col()
        .font_family(move || {
            font_prop
                .get()
                .filter(|f| !f.trim().is_empty())
                .unwrap_or_else(|| SharedString::from("system-ui"))
        })
        .child(props.children)
}
