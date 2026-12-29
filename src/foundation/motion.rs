//! Official Minecraft Bedrock 1.27 OreUI motion tokens & UI-thread animation helpers.
//!
//! All durations, cubic-Bézier curves, and stepped keyframes are calibrated mathematically
//! to the official Bedrock 1.27 `index.css` & `gameplay-theme.css` motion specs and run on
//! `nsh-core`'s native UI-thread animation graph (`AnimatedValue` + `Transition`) with zero
//! per-frame reactive graph overhead.
//!
//! Accessibility: Every helper respects `reduced_motion` (`HostSignals::reduced_motion`),
//! snapping immediately (`0ms`) when reduced motion is active.

use nsh_core::{
    animation::{Easing, Keyframe, KeyframeTiming, StepPosition},
    element::AnimatedValue,
};

// ---------------------------------------------------------------------------
// Official Bedrock 1.27 Motion Durations (ms)
// ---------------------------------------------------------------------------

/// Button / Tab / Card tactile press depression (`transition: transform 50ms ease-out`).
pub const DURATION_PRESS_MS: f32 = 50.0;
/// Focus ring / highlight indicator movement (`--floatingFocusIndicatorMoveDuration: 80ms`).
pub const DURATION_FOCUS_MS: f32 = 80.0;
/// Accordion collapse (`transition: height 100ms linear`).
pub const DURATION_COLLAPSE_MS: f32 = 100.0;
/// Validation error horizontal shake (`@keyframes`: 0 -> +4 -> -4 -> 0, `200ms`).
pub const DURATION_SHAKE_MS: f32 = 200.0;
/// Accordion expand (`transition-duration: 225ms`).
pub const DURATION_EXPAND_MS: f32 = 225.0;
/// Switch thumb pixel-stepped squash-stretch + rebound (`250ms step-start`).
pub const DURATION_SWITCH_MS: f32 = 250.0;
/// Modal / overlay scrim fade (`transition: opacity 275ms ease-out`).
pub const DURATION_OVERLAY_MS: f32 = 275.0;
/// Modal centered scale-down & scrim fade-out exit (`160ms ease-in`).
pub const DURATION_MODAL_EXIT_MS: f32 = 160.0;
/// Slider track click / keyboard step overshoot (`transition-duration: 300ms`).
pub const DURATION_SLIDER_MS: f32 = 300.0;
/// Toast notification entrance (`transition-duration: 300ms`).
pub const DURATION_TOAST_MS: f32 = 300.0;
/// Bubble / popover spring pop-in (`animation-duration: 350ms`).
pub const DURATION_BUBBLE_MS: f32 = 350.0;
/// Drawer slide-in (`animation: ... 0.4s forwards`).
pub const DURATION_DRAWER_MS: f32 = 400.0;
/// Drawer slide-out exit (`220ms` crisp ease-in departure).
pub const DURATION_DRAWER_EXIT_MS: f32 = 220.0;
/// OreUI 8-block pixel Spinner stepped chase loop (`8 × 110ms = 880ms`).
pub const DURATION_SPINNER_MS: f32 = 880.0;
/// Pixel Skeleton stepped pulse loop duration (`1200ms` 4-step loop).
pub const DURATION_SKELETON_MS: f32 = 1200.0;

// ---------------------------------------------------------------------------
// Official Bedrock 1.27 Easing Curves
// ---------------------------------------------------------------------------

/// Official `Switch` pixel-stepped timing (`animation-timing-function: step-start`).
pub const EASING_STEP_START: Easing = Easing::Steps(1, StepPosition::JumpStart);
/// Pixel-stepped hold timing (`steps(1, end)` — holds each frame cleanly until next tick).
pub const EASING_STEP_END: Easing = Easing::Steps(1, StepPosition::JumpEnd);
/// Official spring bounce curve (`cubic-bezier(0.34, 1.56, 0.64, 1)` — Accordion expand & Bubble pop).
pub const EASING_SPRING_BOUNCE: Easing = Easing::Bezier(0.34, 1.56, 0.64, 1.0);
/// Official Slider overshoot curve (`cubic-bezier(0.39, 1.34, 0.66, 1.02)`).
pub const EASING_SLIDER_OVERSHOOT: Easing = Easing::Bezier(0.39, 1.34, 0.66, 1.02);
/// Official Drawer slide overshoot curve (`cubic-bezier(0.11, 1.2, 0.32, 1)`).
pub const EASING_DRAWER_SLIDE: Easing = Easing::Bezier(0.11, 1.2, 0.32, 1.0);
/// Official ease-out cubic curve (`cubic-bezier(0.215, 0.61, 0.355, 1)` — Toast / Drawer enter).
pub const EASING_EASE_OUT_CUBIC: Easing = Easing::Bezier(0.215, 0.61, 0.355, 1.0);
/// Snappy ease-in cubic curve (`cubic-bezier(0.55, 0.055, 0.675, 0.19)` — Drawer exit).
pub const EASING_EASE_IN_CUBIC: Easing = Easing::Bezier(0.55, 0.055, 0.675, 0.19);

/// Official Bedrock 1.27 spring bounce Bézier control points for declarative `.ease_bezier(...)`.
pub const BEZIER_SPRING_BOUNCE: (f32, f32, f32, f32) = (0.34, 1.56, 0.64, 1.0);
/// Official Bedrock 1.27 slider overshoot Bézier control points for declarative `.ease_bezier(...)`.
pub const BEZIER_SLIDER_OVERSHOOT: (f32, f32, f32, f32) = (0.39, 1.34, 0.66, 1.02);

// ---------------------------------------------------------------------------
// Pure-Rust Frame Specs (testable without GPU runtime)
// ---------------------------------------------------------------------------

/// Single keyframe sample `(offset_0_to_1, translate_x_pt, scale_x)` for the 1:1 Bedrock `Switch`
/// pixel-stepped squash-and-stretch + overshoot rebound animation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwitchKeyframe {
    /// Normalized offset in `0.0..=1.0`.
    pub offset: f32,
    /// Horizontal translation in points from track start.
    pub translate_x: f32,
    /// Horizontal squash/stretch multiplier (`1.25` at 25% stretch frame).
    pub scale_x: f32,
}

/// Compute the exact 5-point 1:1 official Bedrock 1.27 `Switch` pixel-stepped keyframe sequence
/// (`switch-toggle-top-animation-on` / `switch-toggle-top-animation-off`):
/// - `0%`: resting start (`scale_x = 1.0`)
/// - `25%`: mid-flight horizontal stretch (`scale_x = 1.25`, `4.0rem / 3.2rem`)
/// - `50%`: hits target end (`scale_x = 1.0`)
/// - `75%`: rebounds back by `1u` (`2pt * ui_scale`, matching `2.8rem -> 2.6rem`)
/// - `100%`: settles cleanly at target end
pub fn switch_stepped_keyframes(
    on: bool,
    travel: f32,
    unit: f32,
    rtl: bool,
) -> [SwitchKeyframe; 5] {
    let at_end = if rtl { !on } else { on };
    if at_end {
        [
            SwitchKeyframe {
                offset: 0.0,
                translate_x: 0.0,
                scale_x: 1.0,
            },
            SwitchKeyframe {
                offset: 0.25,
                translate_x: travel * 0.35,
                scale_x: 1.25,
            },
            SwitchKeyframe {
                offset: 0.50,
                translate_x: travel,
                scale_x: 1.0,
            },
            SwitchKeyframe {
                offset: 0.75,
                translate_x: (travel - unit).max(0.0),
                scale_x: 1.0,
            },
            SwitchKeyframe {
                offset: 1.0,
                translate_x: travel,
                scale_x: 1.0,
            },
        ]
    } else {
        [
            SwitchKeyframe {
                offset: 0.0,
                translate_x: travel,
                scale_x: 1.0,
            },
            SwitchKeyframe {
                offset: 0.25,
                translate_x: travel * 0.65,
                scale_x: 1.25,
            },
            SwitchKeyframe {
                offset: 0.50,
                translate_x: 0.0,
                scale_x: 1.0,
            },
            SwitchKeyframe {
                offset: 0.75,
                translate_x: unit.min(travel),
                scale_x: 1.0,
            },
            SwitchKeyframe {
                offset: 1.0,
                translate_x: 0.0,
                scale_x: 1.0,
            },
        ]
    }
}

/// Play the 1:1 official Bedrock 1.27 `Switch` pixel-stepped animation (`250ms step-start`)
/// on the UI thread, or snap immediately when `reduced_motion` is true.
pub fn play_switch_stepped(
    x: &AnimatedValue,
    scale_x: &AnimatedValue,
    on: bool,
    travel: f32,
    unit: f32,
    rtl: bool,
    reduced_motion: bool,
) {
    let frames = switch_stepped_keyframes(on, travel, unit, rtl);
    if reduced_motion {
        x.set(frames[4].translate_x);
        scale_x.set(1.0);
        return;
    }

    let timing = KeyframeTiming::new(DURATION_SWITCH_MS).easing(EASING_STEP_START);
    let x_frames = frames.map(|f| Keyframe::at(f.offset, f.translate_x).ease(EASING_STEP_START));
    let sx_frames = frames.map(|f| Keyframe::at(f.offset, f.scale_x).ease(EASING_STEP_START));

    let _ = x.keyframes(x_frames, timing);
    let _ = scale_x.keyframes(sx_frames, timing);
}

/// Play the official Bedrock 1.27 validation error shake (`200ms`: `0 -> +4pt -> -4pt -> 0`).
pub fn play_error_shake(x: &AnimatedValue, amplitude: f32, reduced_motion: bool) {
    if reduced_motion {
        x.set(0.0);
        return;
    }
    let timing = KeyframeTiming::new(DURATION_SHAKE_MS).easing(Easing::Linear);
    let frames = [
        Keyframe::at(0.0, 0.0),
        Keyframe::at(0.25, amplitude),
        Keyframe::at(0.75, -amplitude),
        Keyframe::at(1.0, 0.0),
    ];
    let _ = x.keyframes(frames, timing);
}

/// Play the official Bedrock 1.27 overlay/dialog backdrop opacity fade-in (`275ms ease-out`).
pub fn play_fade_in(opacity: &AnimatedValue, duration_ms: f32, reduced_motion: bool) {
    if reduced_motion {
        opacity.set(1.0);
        return;
    }
    opacity.set(0.0);
    let _ = opacity.timing(1.0, duration_ms, Easing::EaseOut);
}

/// Play centered Modal (`Dialog`) entrance strictly from the window center (`scale: 0.90 -> 1.0`
/// + `opacity: 0.0 -> 1.0`, zero vertical/horizontal drift).
pub fn play_modal_center_pop(opacity: &AnimatedValue, scale: &AnimatedValue, reduced_motion: bool) {
    if reduced_motion {
        opacity.set(1.0);
        scale.set(1.0);
        return;
    }
    opacity.set(0.0);
    scale.set(0.90);
    let _ = opacity.timing(1.0, DURATION_EXPAND_MS, Easing::EaseOut);
    let _ = scale.timing(1.0, DURATION_OVERLAY_MS, EASING_SPRING_BOUNCE);
}

/// Play centered Modal (`Dialog`) reverse exit (`scale: -> 0.94` + `opacity: -> 0.0`, `160ms ease-in`).
pub fn play_modal_center_exit(
    scrim_opacity: &AnimatedValue,
    panel_opacity: &AnimatedValue,
    panel_scale: &AnimatedValue,
    reduced_motion: bool,
) {
    if reduced_motion {
        scrim_opacity.set(0.0);
        panel_opacity.set(0.0);
        panel_scale.set(0.94);
        return;
    }
    let _ = scrim_opacity.timing(0.0, DURATION_MODAL_EXIT_MS, Easing::EaseIn);
    let _ = panel_opacity.timing(0.0, DURATION_MODAL_EXIT_MS, Easing::EaseIn);
    let _ = panel_scale.timing(0.94, DURATION_MODAL_EXIT_MS, EASING_EASE_IN_CUBIC);
}

/// Play the official Bedrock 1.27 `Bubble` pop-in (`350ms cubic-bezier(0.34, 1.56, 0.64, 1)`).
pub fn play_bubble_pop(opacity: &AnimatedValue, scale: &AnimatedValue, reduced_motion: bool) {
    if reduced_motion {
        opacity.set(1.0);
        scale.set(1.0);
        return;
    }
    opacity.set(0.0);
    scale.set(0.7);
    let _ = opacity.timing(1.0, DURATION_BUBBLE_MS, Easing::EaseOut);
    let _ = scale.timing(1.0, DURATION_BUBBLE_MS, EASING_SPRING_BOUNCE);
}

/// Play the official Bedrock 1.27 `Drawer` slide-in (`400ms` from edge offset to `0`).
pub fn play_drawer_slide(
    offset: &AnimatedValue,
    from: f32,
    bottom_sheet: bool,
    reduced_motion: bool,
) {
    if reduced_motion {
        offset.set(0.0);
        return;
    }
    offset.set(from);
    let easing = if bottom_sheet {
        EASING_DRAWER_SLIDE
    } else {
        EASING_EASE_OUT_CUBIC
    };
    let _ = offset.timing(0.0, DURATION_DRAWER_MS, easing);
}

/// Play the `Drawer` reverse slide-out and backdrop fade-out (`220ms ease-in`).
pub fn play_drawer_exit(
    scrim_opacity: &AnimatedValue,
    offset: &AnimatedValue,
    to: f32,
    reduced_motion: bool,
) {
    if reduced_motion {
        scrim_opacity.set(0.0);
        offset.set(to);
        return;
    }
    let _ = scrim_opacity.timing(0.0, DURATION_DRAWER_EXIT_MS, Easing::EaseIn);
    let _ = offset.timing(to, DURATION_DRAWER_EXIT_MS, EASING_EASE_IN_CUBIC);
}

/// Play the official Bedrock 1.27 `Toast` entrance (`300ms easeOutCubic` slide + fade).
pub fn play_toast_enter(
    opacity: &AnimatedValue,
    translate_y: &AnimatedValue,
    from_y: f32,
    reduced_motion: bool,
) {
    if reduced_motion {
        opacity.set(1.0);
        translate_y.set(0.0);
        return;
    }
    opacity.set(0.0);
    translate_y.set(from_y);
    let _ = opacity.timing(1.0, DURATION_TOAST_MS, EASING_EASE_OUT_CUBIC);
    let _ = translate_y.timing(0.0, DURATION_TOAST_MS, EASING_EASE_OUT_CUBIC);
}

/// Play the official Bedrock 1.27 `Accordion` body reveal (`225ms spring-bounce` open,
/// `100ms linear` collapse).
pub fn play_accordion_motion(
    opacity: &AnimatedValue,
    translate_y: &AnimatedValue,
    open: bool,
    offset_y: f32,
    reduced_motion: bool,
) {
    if reduced_motion {
        opacity.set(if open { 1.0 } else { 0.0 });
        translate_y.set(0.0);
        return;
    }
    if open {
        opacity.set(0.0);
        translate_y.set(-offset_y);
        let _ = opacity.timing(1.0, DURATION_EXPAND_MS, Easing::EaseOut);
        let _ = translate_y.timing(0.0, DURATION_EXPAND_MS, EASING_SPRING_BOUNCE);
    } else {
        let _ = opacity.timing(0.0, DURATION_COLLAPSE_MS, Easing::Linear);
        let _ = translate_y.timing(-offset_y, DURATION_COLLAPSE_MS, Easing::Linear);
    }
}

/// Graduated opacity trail for the 8-block clockwise pixel [`crate::Spinner`].
pub const SPINNER_TRAIL_ALPHA: [f32; 8] = [1.00, 0.85, 0.70, 0.55, 0.40, 0.28, 0.18, 0.12];

/// Compute the 8-step clockwise opacity sequence for pixel block `block_index` (`0..8`)
/// so the bright head advances one block clockwise every `110ms` while keeping all blocks
/// strictly axis-aligned (zero diagonal aliasing).
pub fn spinner_block_trail(block_index: usize) -> [f32; 8] {
    let mut seq = [0.0_f32; 8];
    for (step, slot) in seq.iter_mut().enumerate() {
        let dist_behind_head = (step + 8 - (block_index % 8)) % 8;
        *slot = SPINNER_TRAIL_ALPHA[dist_behind_head];
    }
    seq
}

/// Start an infinite UI-thread 8-step clockwise pixel chase on one [`crate::Spinner`] block.
/// Snaps to static `0.75` opacity when `reduced_motion` is active.
pub fn play_spinner_block_stepped(
    opacity: &AnimatedValue,
    block_index: usize,
    reduced_motion: bool,
) {
    if reduced_motion {
        opacity.set(0.75);
        return;
    }
    let seq = spinner_block_trail(block_index);
    let timing = KeyframeTiming::new(DURATION_SPINNER_MS)
        .easing(EASING_STEP_END)
        .infinite();
    let frames = [
        Keyframe::at(0.0 / 8.0, seq[0]).ease(EASING_STEP_END),
        Keyframe::at(1.0 / 8.0, seq[1]).ease(EASING_STEP_END),
        Keyframe::at(2.0 / 8.0, seq[2]).ease(EASING_STEP_END),
        Keyframe::at(3.0 / 8.0, seq[3]).ease(EASING_STEP_END),
        Keyframe::at(4.0 / 8.0, seq[4]).ease(EASING_STEP_END),
        Keyframe::at(5.0 / 8.0, seq[5]).ease(EASING_STEP_END),
        Keyframe::at(6.0 / 8.0, seq[6]).ease(EASING_STEP_END),
        Keyframe::at(7.0 / 8.0, seq[7]).ease(EASING_STEP_END),
        Keyframe::at(1.0, seq[0]).ease(EASING_STEP_END),
    ];
    let _ = opacity.keyframes(frames, timing);
}

/// Start an infinite UI-thread 4-step pixel-art opacity pulse for `Skeleton` placeholders
/// (`0.50 -> 0.78 -> 1.0 -> 0.78 -> 0.50`, `1200ms`). Snaps to static `0.75` under `ReducedMotion`.
pub fn play_skeleton_pulse(opacity: &AnimatedValue, animated: bool, reduced_motion: bool) {
    if !animated || reduced_motion {
        opacity.set(0.75);
        return;
    }
    let timing = KeyframeTiming::new(DURATION_SKELETON_MS)
        .easing(EASING_STEP_START)
        .infinite();
    let frames = [
        Keyframe::at(0.0, 0.50).ease(EASING_STEP_START),
        Keyframe::at(0.25, 0.78).ease(EASING_STEP_START),
        Keyframe::at(0.50, 1.00).ease(EASING_STEP_START),
        Keyframe::at(0.75, 0.78).ease(EASING_STEP_START),
        Keyframe::at(1.0, 0.50).ease(EASING_STEP_START),
    ];
    let _ = opacity.keyframes(frames, timing);
}
