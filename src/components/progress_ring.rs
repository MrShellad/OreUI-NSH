//! `ProgressRing`: Tier 2 OreUI 12-segment pixel circular progress indicator (`ore-progress-ring`).
//!
//! Renders 12 radial pixel blocks around a live percentage readout (reactive to `value` / `max`
//! and scaled by `ui_scale`), plus a built-in Braille Terminal fallback and `terminal_fallback` slot.

use nsh_base::terminal::is_terminal;
use nsh_core::prelude::*;

use crate::theme::theme;

/// Braille ring glyphs from 0% to 100%.
const BRAILLE_RING: &[char] = &['⠀', '⡀', '⡄', '⡆', '⡇', '⡏', '⡟', '⡿', '⣿'];

/// Normalized `(x, y)` positions (`0.0..=1.0`) for 12 clockwise pixel blocks starting at 12 o'clock.
const PIXEL_RING_12: &[(f32, f32)] = &[
    (0.50, 0.07),
    (0.715, 0.128),
    (0.872, 0.285),
    (0.93, 0.50),
    (0.872, 0.715),
    (0.715, 0.872),
    (0.50, 0.93),
    (0.285, 0.872),
    (0.128, 0.715),
    (0.07, 0.50),
    (0.128, 0.285),
    (0.285, 0.128),
];

/// Props for [`ProgressRing`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressRingProps {
    /// Current progress value (reactive).
    #[prop(default = 0.0)]
    pub value: Prop<f64>,
    /// Maximum progress value (reactive).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Ring diameter in points (scaled by `ui_scale`).
    #[prop(default = 48.0)]
    pub size: Prop<f32>,
    /// Optional custom Terminal fallback slot (Tier 2 contract).
    pub terminal_fallback: Prop<Option<Slot>>,
    /// Accessible label describing progress.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Tier 2 OreUI 12-segment pixel circular progress indicator with reactive `value`/`max` and `ui_scale`.
#[component]
pub fn ProgressRing(props: ProgressRingProps) -> impl IntoElement {
    let t = theme();
    let value_prop = props.value;
    let max_prop = props.max;
    let size_prop = props.size;
    let scale = t.semantic.ui_scale;

    let ratio = move || {
        let m = max_prop.get().max(f64::EPSILON);
        (value_prop.get() / m).clamp(0.0, 1.0)
    };

    if is_terminal() {
        if let Some(slot) = props.terminal_fallback.get() {
            return view().child(slot.element()).into_element();
        }
        return text(move || terminal_progress_ring_snapshot(value_prop.get(), max_prop.get()))
            .text_color(t.semantic.text_primary)
            .into_element();
    }

    let side = size_prop.get() * scale;
    let block = (side * 0.13).max(t.semantic.unit * 2.0);
    let active_col = t.semantic.primary.bg;
    let inactive_col = t.component.input.slider_track_bg;
    let border_col = t.semantic.border_default;
    let unit = t.semantic.unit;

    let mut ring = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .w(px(side))
        .h(px(side))
        .optional_label(props.accessibility_label)
        .child(
            text(move || format!("{}%", (ratio() * 100.0).round() as u32))
                .text_color(t.semantic.text_primary)
                .text_size(px((side * 0.22).max(10.0 * scale)))
                .font_weight(FontWeight::BOLD),
        );

    let total_segs = PIXEL_RING_12.len();
    for (idx, &(nx, ny)) in PIXEL_RING_12.iter().enumerate() {
        let x = nx * side - block * 0.5;
        let y = ny * side - block * 0.5;
        ring = ring.child(
            view()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(block))
                .h(px(block))
                .border(px((unit * 0.5).max(1.0)))
                .border_color(border_col)
                .bg(move || {
                    let filled = (ratio() * (total_segs as f64)).round() as usize;
                    if idx < filled {
                        active_col
                    } else {
                        inactive_col
                    }
                }),
        );
    }

    ring.into_element()
}

/// Built-in Terminal (Cells) Braille + percentage snapshot of [`ProgressRing`].
pub fn terminal_progress_ring_snapshot(value: f64, max: f64) -> String {
    let ratio = if max <= f64::EPSILON {
        0.0
    } else {
        (value / max).clamp(0.0, 1.0)
    };
    let idx = (ratio * ((BRAILLE_RING.len() - 1) as f64)).round() as usize;
    let pct = (ratio * 100.0).round() as u32;
    format!("{} {pct}%", BRAILLE_RING[idx])
}
