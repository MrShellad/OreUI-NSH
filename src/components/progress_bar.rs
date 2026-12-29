//! `ProgressBar`: OreUI pixel progress bar (`ore-progress-bar`).
//!
//! Renders crisp bordered fill track on graphical backends (supporting optional `label`,
//! `show_percentage`, semantic `tone`, `compact` height, and `Direction::Rtl` mirroring)
//! and `████░░░░` on Terminal.

use nsh_core::prelude::*;

use crate::theme::{Direction, theme};

/// Semantic color tone for [`ProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ProgressBarTone {
    /// Classic Bedrock loading-screen crisp white frame & fill (default).
    #[default]
    Neutral,
    /// Bedrock primary green fill inside a dark recessed pixel trough.
    Primary,
    /// Informative blue fill inside a dark recessed pixel trough.
    Info,
    /// Warning amber fill inside a dark recessed pixel trough.
    Warning,
    /// Danger / error red fill inside a dark recessed pixel trough.
    Danger,
}

/// Props for [`ProgressBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    /// Current progress value (reactive).
    #[prop(default = 0.0)]
    pub value: Prop<f64>,
    /// Maximum value (default `100.0`, reactive).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Semantic color tone (default `Neutral`).
    #[prop(default)]
    pub tone: Prop<ProgressBarTone>,
    /// Uses a sleeker `6u` (`12pt`) height suited for dense task rows (default `false` = `8u` / `16pt`).
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Optional label displayed above the progress bar.
    pub label: Prop<Option<SharedString>>,
    /// Whether to display the centered numeric percentage below the bar (default `true`).
    #[prop(default = true)]
    pub show_percentage: Prop<bool>,
    /// Accessible label describing the operation in progress.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// OreUI pixel progress bar with reactive `value`/`max`, semantic `tone`, and RTL support.
#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let t = theme();
    let s = &t.semantic;
    let value_prop = props.value;
    let max_prop = props.max;
    let tone_prop = props.tone;
    let compact_prop = props.compact;
    let label_prop = props.label;
    let show_pct = props.show_percentage;
    let rtl = t.signals.direction == Direction::Rtl;

    let ratio = move || {
        let max = max_prop.get().max(f64::EPSILON);
        (value_prop.get() / max).clamp(0.0, 1.0) as f32
    };

    let unit = s.unit;
    let text_primary = s.text_primary;
    let font_sm = s.font_size_sm;
    let border_default = s.border_default;
    let trough_deep = s.bg_surface_deep;
    let status_success = s.status_success_bg;
    let status_info = s.status_info_bg;
    let status_warning = s.status_warning_bg;
    let status_danger = s.status_danger_bg;

    let fill_color = move || match tone_prop.get() {
        ProgressBarTone::Neutral => text_primary,
        ProgressBarTone::Primary => status_success,
        ProgressBarTone::Info => status_info,
        ProgressBarTone::Warning => status_warning,
        ProgressBarTone::Danger => status_danger,
    };

    let border_color = move || match tone_prop.get() {
        ProgressBarTone::Neutral => text_primary,
        ProgressBarTone::Primary
        | ProgressBarTone::Info
        | ProgressBarTone::Warning
        | ProgressBarTone::Danger => border_default,
    };

    let track_bg = move || match tone_prop.get() {
        ProgressBarTone::Neutral => nsh_core::Color::TRANSPARENT,
        ProgressBarTone::Primary
        | ProgressBarTone::Info
        | ProgressBarTone::Warning
        | ProgressBarTone::Danger => trough_deep,
    };

    let mut track = view()
        .flex_row()
        .w_full()
        .h(move || px(unit * if compact_prop.get() { 6.0 } else { 8.0 }))
        .p(px(unit))
        .bg(track_bg)
        .border(px(unit))
        .border_color(border_color)
        .optional_label(props.accessibility_label);
    if rtl {
        track = track.justify_end();
    }
    track = track.child(view().h_full().w(move || relative(ratio())).bg(fill_color));

    view()
        .flex_col()
        .items_center()
        .gap(px(unit * 2.0))
        .w_full()
        .child(when(
            move || label_prop.get().is_some(),
            move || {
                text(move || label_prop.get().unwrap_or_default())
                    .self_start()
                    .text_color(text_primary)
                    .text_size(px(font_sm))
            },
        ))
        .child(track)
        .child(when(
            move || show_pct.get(),
            move || {
                text(move || format!("{}%", (ratio() * 100.0).round() as u32))
                    .text_color(text_primary)
                    .text_size(px(font_sm))
            },
        ))
}

/// Terminal (Cells) representation of [`ProgressBar`] (`████░░░░ 50%`).
pub fn terminal_progress_bar_snapshot(value: f64, max: f64, bar_width: usize) -> String {
    let ratio = if max <= f64::EPSILON {
        0.0
    } else {
        (value / max).clamp(0.0, 1.0)
    };
    let filled = (ratio * (bar_width as f64)).round() as usize;
    let empty = bar_width.saturating_sub(filled);
    let pct = (ratio * 100.0).round() as u32;
    format!("{}{} {pct}%", "█".repeat(filled), "░".repeat(empty))
}
