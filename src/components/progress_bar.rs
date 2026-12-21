//! `ProgressBar`: OreUI pixel progress bar (`ore-progress-bar`).
//!
//! Renders crisp bordered fill track on graphical backends (supporting optional `label`,
//! `show_percentage`, and `Direction::Rtl` mirroring) and `████░░░░` on Terminal.

use nsh_core::prelude::*;

use crate::theme::{Direction, theme};

/// Props for [`ProgressBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    /// Current progress value (reactive).
    #[prop(default = 0.0)]
    pub value: Prop<f64>,
    /// Maximum value (default `100.0`, reactive).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Optional label displayed above the progress bar.
    pub label: Prop<Option<SharedString>>,
    /// Whether to display the centered numeric percentage below the bar (default `true`).
    #[prop(default = true)]
    pub show_percentage: Prop<bool>,
    /// Accessible label describing the operation in progress.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// OreUI pixel progress bar with reactive `value`/`max` and RTL support.
#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let t = theme();
    let s = &t.semantic;
    let value_prop = props.value;
    let max_prop = props.max;
    let label_prop = props.label;
    let show_pct = props.show_percentage;
    let rtl = t.signals.direction == Direction::Rtl;

    let ratio = move || {
        let max = max_prop.get().max(f64::EPSILON);
        (value_prop.get() / max).clamp(0.0, 1.0) as f32
    };

    let bar_color = s.text_primary;
    let text_primary = s.text_primary;
    let font_sm = s.font_size_sm;

    let mut track = view()
        .flex_row()
        .w_full()
        .h(px(s.unit * 8.0))
        .p(px(s.unit))
        .border(px(s.unit))
        .border_color(bar_color)
        .optional_label(props.accessibility_label);
    if rtl {
        track = track.justify_end();
    }
    track = track.child(view().h_full().w(move || relative(ratio())).bg(bar_color));

    view()
        .flex_col()
        .items_center()
        .gap(px(s.unit * 2.0))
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
