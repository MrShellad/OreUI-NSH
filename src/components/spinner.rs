//! `Spinner`: Tier 2 OreUI 8-block pixel loading spinner (`ore-spinner`).
//!
//! Renders Minecraft Bedrock's signature 8-block radial pixel ring with graduated
//! opacity trail (and switches to uniform static blocks under `ReducedMotion`),
//! scaled by `ui_scale`, with built-in Braille Terminal fallback + `terminal_fallback` slot.

use nsh_base::terminal::is_terminal;
use nsh_core::prelude::*;

use crate::{
    foundation::motion::{SPINNER_TRAIL_ALPHA, play_spinner_block_stepped},
    theme::theme,
};

/// Standard Braille spinner frames for Terminal degradation.
pub const TERMINAL_SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Normalized `(x, y)` positions (`0.0..=1.0`) for the 8 radial pixel blocks (clockwise from top).
const PIXEL_RING_8: &[(f32, f32)] = &[
    (0.50, 0.08),
    (0.80, 0.20),
    (0.92, 0.50),
    (0.80, 0.80),
    (0.50, 0.92),
    (0.20, 0.80),
    (0.08, 0.50),
    (0.20, 0.20),
];

/// Props for [`Spinner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// Spinner diameter in points (scaled by `ui_scale`).
    #[prop(default = 28.0)]
    pub size: Prop<f32>,
    /// Optional custom Terminal fallback slot (Tier 2 contract).
    pub terminal_fallback: Prop<Option<Slot>>,
    /// Accessible status label (default `"Loading"`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Tier 2 OreUI 8-block pixel spinner with `ReducedMotion`, `ui_scale`, & Terminal fallback.
#[component]
pub fn Spinner(props: SpinnerProps) -> impl IntoElement {
    let t = theme();
    let reduced = t.signals.reduced_motion;
    let scale = t.semantic.ui_scale;
    let label_prop = props.accessibility_label;
    let size_prop = props.size;

    if is_terminal() {
        if let Some(slot) = props.terminal_fallback.get() {
            return view().child(slot.element()).into_element();
        }
        return text(terminal_spinner_snapshot(0, reduced))
            .text_color(t.semantic.text_primary)
            .into_element();
    }

    let side = size_prop.get() * scale;
    let block = (side * 0.20).max(t.semantic.unit * 2.0);
    let base_col = t.semantic.text_primary;

    let mut ring = view().relative().w(px(side)).h(px(side)).label(move || {
        label_prop
            .get()
            .unwrap_or_else(|| SharedString::from("Loading"))
    });

    for (idx, &(nx, ny)) in PIXEL_RING_8.iter().enumerate() {
        let init_alpha = if reduced {
            0.75
        } else {
            SPINNER_TRAIL_ALPHA[(8 - idx) % 8]
        };
        let block_opacity = animated_value(init_alpha);
        play_spinner_block_stepped(&block_opacity, idx, reduced);
        let x = nx * side - block * 0.5;
        let y = ny * side - block * 0.5;
        ring = ring.child(
            view()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(block))
                .h(px(block))
                .bg(base_col)
                .bind_opacity(&block_opacity),
        );
    }

    ring.into_element()
}

/// Terminal (Cells) snapshot for a given animation frame (static `●` under `ReducedMotion`).
pub fn terminal_spinner_snapshot(frame: usize, reduced_motion: bool) -> String {
    if reduced_motion {
        "● Loading".to_owned()
    } else {
        let ch = TERMINAL_SPINNER_FRAMES[frame % TERMINAL_SPINNER_FRAMES.len()];
        format!("{ch} Loading")
    }
}
