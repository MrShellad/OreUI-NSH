//! `RangeSlider`: Minecraft Bedrock OreUI dual-thumb pixel range slider (`ore-range-slider`).
//!
//! Features:
//! - Two independent 3D beveled square pixel thumbs (`low` and `high`) sharing one track so
//!   `min <= low <= high <= max` (with optional `min_gap`) is enforced structurally at all times.
//! - Smooth 1:1 native-frame-rate pointer dragging with zero edge dead zones (full thumb hit box)
//!   and intelligent overlap/track thumb picking.
//! - Two-tone Bedrock emerald fill: deep forest green (`[min .. low]`) for the committed minimum
//!   floor and vibrant OreUI emerald (`[low .. high]`) for the active range span.
//! - Crisp `2px` black discrete segment dividers (auto-decimated to `<= 24` clean marks) +
//!   keyboard/gamepad thumb switching (`ArrowUp`/`ArrowDown` or controlled `active_thumb`).

use std::cell::Cell;

use nsh_core::{AccessibilityValue, TransformOrigin, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle,
        motion::{DURATION_FOCUS_MS, DURATION_PRESS_MS},
    },
    theme::{Direction, OreVariant, theme},
};

/// Which thumb of [`RangeSlider`] is currently being dragged or targeted by keyboard/gamepad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RangeThumb {
    /// Lower bound thumb (left in LTR).
    Low,
    /// Upper bound thumb (right in LTR, default keyboard target).
    #[default]
    High,
}

impl RangeThumb {
    fn parse(raw: Option<&str>) -> Option<Self> {
        match raw.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
            Some("low" | "min" | "left" | "start") => Some(Self::Low),
            Some("high" | "max" | "right" | "end") => Some(Self::High),
            _ => None,
        }
    }
}

/// Pure Rust state machine for [`RangeSlider`], enforcing `min <= low <= high <= max`
/// and `high - low >= min_gap` with step snapping and drag deduplication.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeSliderState {
    /// Minimum bound.
    pub min: f64,
    /// Maximum bound.
    pub max: f64,
    /// Step increment.
    pub step: f64,
    /// Minimum required gap between `low` and `high` (`>= 0.0`).
    pub min_gap: f64,
    /// Current snapped lower value.
    pub low: f64,
    /// Current snapped upper value.
    pub high: f64,
}

impl RangeSliderState {
    /// Creates a validated [`RangeSliderState`] snapped cleanly to `step`.
    #[must_use]
    pub fn new(min: f64, max: f64, step: f64, min_gap: f64, low: f64, high: f64) -> Self {
        let safe_max = max.max(min);
        let safe_step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        let safe_gap = if min_gap.is_finite() && min_gap > 0.0 {
            min_gap.min(safe_max - min)
        } else {
            0.0
        };
        let mut s = Self {
            min,
            max: safe_max,
            step: safe_step,
            min_gap: safe_gap,
            low: min,
            high: safe_max,
        };
        let snapped_high = s.snap(high).clamp(min + safe_gap, safe_max);
        let snapped_low = s.snap(low).clamp(min, (snapped_high - safe_gap).max(min));
        s.low = snapped_low;
        s.high = snapped_high.max(snapped_low + safe_gap).min(safe_max);
        s
    }

    /// Snaps `raw` onto the nearest step grid point within `[min, max]`.
    #[must_use]
    pub fn snap(&self, raw: f64) -> f64 {
        let clamped = raw.clamp(self.min, self.max);
        let steps = ((clamped - self.min) / self.step).round();
        (self.min + steps * self.step).clamp(self.min, self.max)
    }

    /// Updates the lower thumb, clamped strictly to `[min, high - min_gap]`.
    pub fn update_low_raw(&mut self, raw: f64) -> Option<(f64, f64)> {
        let upper_limit = (self.high - self.min_gap).max(self.min);
        let next = self.snap(raw).clamp(self.min, upper_limit);
        if (next - self.low).abs() > f64::EPSILON {
            self.low = next;
            Some((self.low, self.high))
        } else {
            None
        }
    }

    /// Updates the upper thumb, clamped strictly to `[low + min_gap, max]`.
    pub fn update_high_raw(&mut self, raw: f64) -> Option<(f64, f64)> {
        let lower_limit = (self.low + self.min_gap).min(self.max);
        let next = self.snap(raw).clamp(lower_limit, self.max);
        if (next - self.high).abs() > f64::EPSILON {
            self.high = next;
            Some((self.low, self.high))
        } else {
            None
        }
    }

    /// Steps the specified thumb by `delta * step` while enforcing non-crossing bounds.
    pub fn step_thumb(&mut self, thumb: RangeThumb, delta: i32) -> Option<(f64, f64)> {
        match thumb {
            RangeThumb::Low => self.update_low_raw(self.low + f64::from(delta) * self.step),
            RangeThumb::High => self.update_high_raw(self.high + f64::from(delta) * self.step),
        }
    }

    /// Normalized `(low_ratio, high_ratio)` pair in `0.0..=1.0`.
    #[must_use]
    pub fn ratios(&self) -> (f64, f64) {
        let span = self.max - self.min;
        if span <= f64::EPSILON {
            (0.0, 1.0)
        } else {
            (
                ((self.low - self.min) / span).clamp(0.0, 1.0),
                ((self.high - self.min) / span).clamp(0.0, 1.0),
            )
        }
    }
}

/// Props for [`RangeSlider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RangeSliderProps {
    /// Minimum slider bound.
    #[prop(default = 0.0)]
    pub min: Prop<f64>,
    /// Maximum slider bound.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step size.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Minimum required distance between `low` and `high` (`0.0` permits `low == high`).
    #[prop(default = 0.0)]
    pub min_gap: Prop<f64>,
    /// Controlled lower bound value.
    pub low: Prop<Option<f64>>,
    /// Controlled upper bound value.
    pub high: Prop<Option<f64>>,
    /// Uncontrolled initial lower bound.
    #[prop(default = 0.0)]
    pub default_low: Prop<f64>,
    /// Uncontrolled initial upper bound.
    #[prop(default = 100.0)]
    pub default_high: Prop<f64>,
    /// Optional controlled active thumb (`"low"` | `"high"`) highlighted when keyboard/gamepad focused.
    pub active_thumb: Prop<Option<SharedString>>,
    /// Whether to render discrete `2px` black segment dividers across the track.
    #[prop(default)]
    pub segmented: Prop<bool>,
    /// Disables dragging and keyboard stepping.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Accessible name for the range slider.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`RangeSlider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RangeSliderEvent {
    /// Emitted when either snapped bound changes during dragging or keyboard stepping.
    #[args(low, high)]
    Change(f64, f64),
    /// Emitted once when a drag gesture finishes or a discrete keyboard step commits.
    #[args(low, high)]
    ChangeEnd(f64, f64),
}

#[derive(Debug, Clone, Copy)]
struct ActiveRangeDrag {
    thumb: RangeThumb,
    grab_offset: f32,
    last_low: f64,
    last_high: f64,
    changed: bool,
}

fn value_to_ratio(val: f64, lo: f64, hi: f64) -> f32 {
    let span = hi - lo;
    if span <= f64::EPSILON {
        0.0
    } else {
        ((val - lo) / span).clamp(0.0, 1.0) as f32
    }
}

/// Computes major segment divider fractional positions in `(0.0, 1.0)`, capped at `<= 24` segments
/// so dense step sizes (e.g. 512 MiB across 21 GiB) still render crisp, uncluttered OreUI ticks.
fn compute_segment_fractions(min: f64, max: f64, step: f64) -> Vec<f32> {
    let span = max - min;
    if !step.is_finite() || step <= 0.0 || !span.is_finite() || span <= f64::EPSILON {
        return Vec::new();
    }
    let mut tick_step = step;
    while (span / tick_step).round() > 24.0 {
        tick_step *= 2.0;
    }
    let first_tick = ((min / tick_step).floor() + 1.0) * tick_step;
    let mut out = Vec::new();
    let mut cur = first_tick;
    while cur < max - tick_step * 0.25 && out.len() < 24 {
        let frac = ((cur - min) / span) as f32;
        if frac > 0.01 && frac < 0.99 {
            out.push(frac);
        }
        cur += tick_step;
    }
    out
}

/// OreUI dual-thumb pixel range slider with non-crossing bounds and full-thumb hit testing.
#[component]
pub fn RangeSlider(props: RangeSliderProps, cx: Scope<RangeSliderEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let min_prop = props.min;
    let max_prop = props.max;
    let step_prop = props.step;
    let min_gap_prop = props.min_gap;
    let low_prop = props.low;
    let high_prop = props.high;
    let active_thumb_prop = props.active_thumb;
    let disabled_prop = props.is_disabled;
    let segmented_prop = props.segmented;

    let focused = signal(false);
    let hovered = signal(false);
    let dragging_thumb = signal(None::<RangeThumb>);
    let local_active_thumb = signal(RangeThumb::High);
    let rail_width = signal(0.0_f32);
    let drag_ratio = signal(None::<(RangeThumb, f32)>);
    let drag_session = stored(None::<ActiveRangeDrag>);

    let state = signal(RangeSliderState::new(
        min_prop.get(),
        max_prop.get(),
        step_prop.get(),
        min_gap_prop.get(),
        props.default_low.get(),
        props.default_high.get(),
    ));

    let current_pair = move || {
        let fallback = state.get();
        let lo_bound = min_prop.get();
        let hi_bound = max_prop.get();
        let step = step_prop.get();
        let gap = min_gap_prop.get();
        let raw_low = low_prop.get().unwrap_or(fallback.low);
        let raw_high = high_prop.get().unwrap_or(fallback.high);
        let s = RangeSliderState::new(lo_bound, hi_bound, step, gap, raw_low, raw_high);
        (s.low, s.high)
    };
    let live_override = signal(None::<(f64, f64)>);
    let display_pair = move || live_override.get().unwrap_or_else(current_pair);

    let active_thumb = move || {
        if let Some(dragging) = dragging_thumb.get() {
            return dragging;
        }
        if let Some(controlled) = RangeThumb::parse(active_thumb_prop.get().as_deref()) {
            return controlled;
        }
        local_active_thumb.get()
    };

    let last_controlled = Cell::new((low_prop.get(), high_prop.get()));
    effect(move || {
        let next = (low_prop.get(), high_prop.get());
        if next != last_controlled.get() {
            last_controlled.set(next);
            if dragging_thumb.get_untracked().is_none() {
                live_override.set(None);
            }
        }
    });

    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let rtl = t.signals.direction == Direction::Rtl;

    let disabled_bg = t.semantic.disabled_bg;
    let primary_bg = t.semantic.primary.bg;
    let floor_fill_bg = t.semantic.primary.bg_pressed;
    let slider_track_bg = it.slider_track_bg;
    let track_hl_tl = it.track_highlight_overlay;
    let track_hl_br = it.track_highlight_overlay_br;
    let thumb_tl_rest = it.bevel_highlight_tl;
    let thumb_br_rest = it.bevel_highlight_br;
    let thumb_tl_hover = it.bevel_highlight_tl_hover;
    let thumb_br_hover = it.bevel_highlight_br_hover;
    let thumb_rest_active = it.slider_thumb_bg;
    let thumb_hover_active = it.slider_thumb_hover_bg;
    let border_disabled = t.semantic.border_disabled;
    let border_active = it.border;
    let focus_ring_col = t.semantic.border_focus;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let b_rest = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Rest);
    let b_press = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Pressed);
    let b_dis = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Disabled);

    // Official Bedrock 1.27 (`gameplay-theme`) metrics matched 1:1 with `Slider`:
    let thumb_w = 32.0_f32 * scale + unit * 2.0;
    let thumb_h = 32.0_f32 * scale + unit * 2.0;
    let half_thumb = thumb_w * 0.5;
    let total_h = thumb_h;
    let track_h = 12.0_f32 * scale;
    let track_top = (total_h - track_h) * 0.5;
    let track_inset = (half_thumb - unit).max(0.0);

    let snapped_ratios = move || {
        let (lo_val, hi_val) = display_pair();
        let lo = min_prop.get();
        let hi = max_prop.get();
        (
            value_to_ratio(lo_val, lo, hi),
            value_to_ratio(hi_val, lo, hi),
        )
    };

    let visual_ratios = move || {
        let (mut r_lo, mut r_hi) = snapped_ratios();
        if let Some((thumb, drag_r)) = drag_ratio.get() {
            match thumb {
                RangeThumb::Low => r_lo = drag_r.min(r_hi),
                RangeThumb::High => r_hi = drag_r.max(r_lo),
            }
        }
        (r_lo, r_hi)
    };

    let apply_drag_thumb_left = move |thumb: RangeThumb, thumb_left: f32, travel: f32| {
        let clamped_left = thumb_left.clamp(0.0, travel);
        let raw_frac = if travel <= 0.5 {
            0.0
        } else if rtl {
            1.0 - (clamped_left / travel)
        } else {
            clamped_left / travel
        };

        let lo = min_prop.get_untracked();
        let hi = max_prop.get_untracked();
        let step = step_prop.get_untracked();
        let gap = min_gap_prop.get_untracked();
        let Some(mut session) = drag_session.get() else {
            return;
        };

        let mut s = RangeSliderState::new(lo, hi, step, gap, session.last_low, session.last_high);
        let (min_frac, max_frac) = match thumb {
            RangeThumb::Low => (
                0.0_f32,
                value_to_ratio((s.high - s.min_gap).max(lo), lo, hi),
            ),
            RangeThumb::High => (value_to_ratio((s.low + s.min_gap).min(hi), lo, hi), 1.0_f32),
        };
        let bounded_frac = raw_frac.clamp(min_frac, max_frac);
        drag_ratio.set(Some((thumb, bounded_frac)));

        let raw_val = lo + (hi - lo) * f64::from(bounded_frac);
        let updated = match thumb {
            RangeThumb::Low => s.update_low_raw(raw_val),
            RangeThumb::High => s.update_high_raw(raw_val),
        };
        if let Some((next_lo, next_hi)) = updated {
            session.last_low = next_lo;
            session.last_high = next_hi;
            session.changed = true;
            drag_session.replace(Some(session));

            state.set(s);
            live_override.set(Some((next_lo, next_hi)));
            cx.emit(RangeSliderEvent::Change(next_lo, next_hi));
        }
    };

    let finish_drag = move || {
        dragging_thumb.set(None);
        drag_ratio.set(None);
        if let Some(session) = drag_session.replace(None) {
            if session.changed {
                cx.emit(RangeSliderEvent::ChangeEnd(
                    session.last_low,
                    session.last_high,
                ));
            }
            let controlled_matches = low_prop
                .get_untracked()
                .is_none_or(|v| (v - session.last_low).abs() <= f64::EPSILON)
                && high_prop
                    .get_untracked()
                    .is_none_or(|v| (v - session.last_high).abs() <= f64::EPSILON);
            if controlled_matches {
                live_override.set(None);
            }
        }
    };

    let commit_discrete = move |thumb: RangeThumb, target: f64| {
        let lo = min_prop.get_untracked();
        let hi = max_prop.get_untracked();
        let step = step_prop.get_untracked();
        let gap = min_gap_prop.get_untracked();
        let (cur_lo, cur_hi) = untracked(display_pair);
        let mut s = RangeSliderState::new(lo, hi, step, gap, cur_lo, cur_hi);
        let updated = match thumb {
            RangeThumb::Low => s.update_low_raw(target),
            RangeThumb::High => s.update_high_raw(target),
        };
        if let Some((next_lo, next_hi)) = updated {
            state.set(s);
            live_override.set(Some((next_lo, next_hi)));
            cx.emit(RangeSliderEvent::Change(next_lo, next_hi));
            cx.emit(RangeSliderEvent::ChangeEnd(next_lo, next_hi));
        }
    };

    // Cancel any active drag if the range slider becomes disabled mid-gesture.
    effect(move || {
        if disabled_prop.get() {
            untracked(|| {
                if drag_session.replace(None).is_some() {
                    dragging_thumb.set(None);
                    drag_ratio.set(None);
                    live_override.set(None);
                }
            });
        }
    });

    // Inner track bar spans `[half_thumb, rail_w - half_thumb]` (exact width = `travel`).
    let mut track_inner = view()
        .relative()
        .w_full()
        .h_full()
        .overflow_hidden()
        .bg(move || {
            if disabled_prop.get() {
                disabled_bg
            } else {
                slider_track_bg
            }
        })
        // Deep forest emerald floor (`[min .. low]`) showing guaranteed startup minimum heap.
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .transform_origin(TransformOrigin {
                    x: relative(if rtl { 1.0 } else { 0.0 }),
                    y: relative(0.5),
                    z: px(0.0),
                })
                .style_with(move |s| s.scale_x(visual_ratios().0))
                .bg(move || {
                    if disabled_prop.get() {
                        disabled_bg
                    } else {
                        floor_fill_bg
                    }
                }),
        )
        // Vibrant OreUI emerald active range span (`[low .. high]`).
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .style_with(move |s| {
                    let (r_lo, r_hi) = visual_ratios();
                    let span = (r_hi - r_lo).max(0.0);
                    let start = if rtl { 1.0 - r_hi } else { r_lo };
                    s.left(relative(start)).w(relative(span))
                })
                .bg(move || {
                    if disabled_prop.get() {
                        disabled_bg
                    } else {
                        primary_bg
                    }
                }),
        )
        // Top/left recessed highlight strip
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hl_tl
                    }
                }),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(px(unit))
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hl_tl
                    }
                }),
        )
        // Bottom/right recessed shadow strip
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hl_br
                    }
                }),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(px(unit))
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hl_br
                    }
                }),
        );

    let tick_fracs = compute_segment_fractions(min_prop.get(), max_prop.get(), step_prop.get());
    for frac in tick_fracs {
        track_inner = track_inner.child(when(
            move || segmented_prop.get(),
            move || {
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .left(relative(frac))
                    .ml(px(-unit * 0.5))
                    .w(px(unit))
                    .bg(move || {
                        if disabled_prop.get() {
                            border_disabled
                        } else {
                            border_active
                        }
                    })
            },
        ));
    }

    let visual_track = view()
        .absolute()
        .top(px(track_top))
        .left(px(track_inset))
        .right(px(track_inset))
        .h(px(track_h))
        .z_index(0)
        .pointer_events(PointerEvents::None)
        .border(px(unit))
        .border_color(move || {
            if disabled_prop.get() {
                border_disabled
            } else {
                border_active
            }
        })
        .child(track_inner);

    let build_thumb_view = |which: RangeThumb| {
        let is_this_dragging = move || dragging_thumb.get() == Some(which);
        let is_this_active = move || active_thumb() == which;
        let thumb_bevel = move || {
            if disabled_prop.get() {
                b_dis
            } else if is_this_dragging() {
                b_press
            } else {
                b_rest
            }
        };

        // Subtle centered pixel accent inside each thumb (`#2A641C` on Low, `#3C8527` on High)
        // so both handles are immediately distinguishable while keeping the Bedrock 3D stone look.
        let pip_w = (4.0_f32 * scale).max(unit * 2.0);
        let pip_h = (10.0_f32 * scale).max(unit * 4.0);
        let pip_color = match which {
            RangeThumb::Low => floor_fill_bg,
            RangeThumb::High => primary_bg,
        };

        view()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w(px(thumb_w))
            .h(px(thumb_h))
            .z_index(move || {
                if is_this_dragging() {
                    14
                } else if is_this_active() {
                    12
                } else {
                    10
                }
            })
            .pointer_events(PointerEvents::None)
            .style_with(move |s| {
                let (r_lo, r_hi) = visual_ratios();
                let f = match which {
                    RangeThumb::Low => r_lo,
                    RangeThumb::High => r_hi,
                };
                let rw = rail_width.get();
                if rw > thumb_w {
                    let travel = rw - thumb_w;
                    let tx = if rtl { (1.0 - f) * travel } else { f * travel };
                    s.translate_x(px(tx))
                } else {
                    s.translate_x(px(0.0))
                }
            })
            .flex_col()
            .border(px(unit))
            .border_color(move || {
                if !disabled_prop.get()
                    && is_this_active()
                    && crate::foundation::is_focus_ring_visible(focused)
                {
                    focus_ring_col
                } else {
                    transparent
                }
            })
            .transition_colors()
            .duration(DURATION_FOCUS_MS)
            .ease_out()
            .child(
                view()
                    .flex_1()
                    .flex_col()
                    .w_full()
                    .border(move || px(thumb_bevel().border_width))
                    .border_color(move || thumb_bevel().outer_border)
                    .bg(move || thumb_bevel().shadow_lip)
                    .pb(move || px(thumb_bevel().lip_height))
                    .child(
                        view()
                            .relative()
                            .flex_1()
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .w_full()
                            .bg(move || {
                                if disabled_prop.get() {
                                    disabled_bg
                                } else if hovered.get() || is_this_dragging() {
                                    thumb_hover_active
                                } else {
                                    thumb_rest_active
                                }
                            })
                            .transition_colors()
                            .duration(DURATION_PRESS_MS)
                            .ease_out()
                            .child(view().w(px(pip_w)).h(px(pip_h)).bg(move || {
                                if disabled_prop.get() {
                                    border_disabled
                                } else {
                                    pip_color
                                }
                            }))
                            .child(
                                view()
                                    .absolute()
                                    .top(px(0.0))
                                    .left(px(0.0))
                                    .right(px(0.0))
                                    .h(px(unit))
                                    .bg(move || {
                                        if disabled_prop.get() {
                                            transparent
                                        } else if hovered.get() || is_this_dragging() {
                                            thumb_tl_hover
                                        } else {
                                            thumb_tl_rest
                                        }
                                    }),
                            )
                            .child(
                                view()
                                    .absolute()
                                    .top(px(0.0))
                                    .bottom(px(0.0))
                                    .left(px(0.0))
                                    .w(px(unit))
                                    .bg(move || {
                                        if disabled_prop.get() {
                                            transparent
                                        } else if hovered.get() || is_this_dragging() {
                                            thumb_tl_hover
                                        } else {
                                            thumb_tl_rest
                                        }
                                    }),
                            )
                            .child(
                                view()
                                    .absolute()
                                    .bottom(px(0.0))
                                    .left(px(0.0))
                                    .right(px(0.0))
                                    .h(px(unit))
                                    .bg(move || {
                                        if disabled_prop.get() {
                                            transparent
                                        } else if hovered.get() || is_this_dragging() {
                                            thumb_br_hover
                                        } else {
                                            thumb_br_rest
                                        }
                                    }),
                            )
                            .child(
                                view()
                                    .absolute()
                                    .top(px(0.0))
                                    .bottom(px(0.0))
                                    .right(px(0.0))
                                    .w(px(unit))
                                    .bg(move || {
                                        if disabled_prop.get() {
                                            transparent
                                        } else if hovered.get() || is_this_dragging() {
                                            thumb_br_hover
                                        } else {
                                            thumb_br_rest
                                        }
                                    }),
                            ),
                    ),
            )
    };

    let low_thumb_view = build_thumb_view(RangeThumb::Low);
    let high_thumb_view = build_thumb_view(RangeThumb::High);

    let rail = view()
        .relative()
        .w_full()
        .h(px(total_h))
        .on_layout(move |frame: &Bounds<Points>| {
            let w = frame.size.width.0;
            if (rail_width.get_untracked() - w).abs() > 0.25 {
                rail_width.set(w);
            }
        })
        .disabled(move || disabled_prop.get())
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .optional_label(move || props.accessibility_label.get())
        .accessibility_value(move || {
            let lo = min_prop.get();
            let hi = max_prop.get();
            let (cur_lo, cur_hi) = display_pair();
            Some(AccessibilityValue {
                min: Some(lo as f32),
                max: Some(hi as f32),
                now: Some(cur_hi as f32),
                text: Some(format!("{cur_lo} - {cur_hi}").into()),
                ..Default::default()
            })
        })
        .on_press(|| {})
        .focusable(false)
        .claim_touches(TouchClaim::on_start().ask(move |request: &ClaimRequest| {
            if !disabled_prop.get_untracked() {
                request.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| {
            crate::foundation::set_external_focus_visible(false);
            focused.set(false);
            if disabled_prop.get_untracked() {
                return;
            }
            let rw = rail_width.get_untracked();
            let travel = (rw - thumb_w).max(1.0);
            let (r_lo, r_hi) = untracked(snapped_ratios);
            let low_left = if rtl {
                (1.0 - r_lo) * travel
            } else {
                r_lo * travel
            };
            let high_left = if rtl {
                (1.0 - r_hi) * travel
            } else {
                r_hi * travel
            };
            let low_center = low_left + half_thumb;
            let high_center = high_left + half_thumb;
            let local_x = e.location.x.0;

            let hit_low = local_x >= low_left && local_x <= low_left + thumb_w;
            let hit_high = local_x >= high_left && local_x <= high_left + thumb_w;

            let (chosen, hit_direct, chosen_left, chosen_frac) = if hit_low && hit_high {
                // Overlapped thumbs: clicking left half grabs Low (unless stuck at min); right half grabs High.
                let dist_lo = (local_x - low_center).abs();
                let dist_hi = (local_x - high_center).abs();
                let prefer_low = if (low_center - high_center).abs() < 1.0 {
                    let at_min = r_lo <= 0.001;
                    let at_max = r_hi >= 0.999;
                    if at_min && !at_max {
                        false
                    } else if at_max && !at_min {
                        true
                    } else if rtl {
                        local_x > low_center
                    } else {
                        local_x < low_center
                    }
                } else {
                    dist_lo <= dist_hi
                };
                if prefer_low {
                    (RangeThumb::Low, true, low_left, r_lo)
                } else {
                    (RangeThumb::High, true, high_left, r_hi)
                }
            } else if hit_low {
                (RangeThumb::Low, true, low_left, r_lo)
            } else if hit_high {
                (RangeThumb::High, true, high_left, r_hi)
            } else {
                let dist_lo = (local_x - low_center).abs();
                let dist_hi = (local_x - high_center).abs();
                let pick_low = if (dist_lo - dist_hi).abs() < 0.5 {
                    if rtl {
                        local_x > low_center
                    } else {
                        local_x < low_center
                    }
                } else {
                    dist_lo < dist_hi
                };
                if pick_low {
                    (RangeThumb::Low, false, low_left, r_lo)
                } else {
                    (RangeThumb::High, false, high_left, r_hi)
                }
            };

            let (grab_offset, start_left) = if hit_direct {
                (local_x - chosen_left, chosen_left)
            } else {
                (half_thumb, (local_x - half_thumb).clamp(0.0, travel))
            };

            let (cur_lo, cur_hi) = untracked(display_pair);
            local_active_thumb.set(chosen);
            drag_session.replace(Some(ActiveRangeDrag {
                thumb: chosen,
                grab_offset,
                last_low: cur_lo,
                last_high: cur_hi,
                changed: false,
            }));
            dragging_thumb.set(Some(chosen));
            if hit_direct {
                drag_ratio.set(Some((chosen, chosen_frac)));
            } else {
                apply_drag_thumb_left(chosen, start_left, travel);
            }
        })
        .on_responder_move(move |e: &ResponderEvent| {
            if disabled_prop.get_untracked() {
                return;
            }
            let Some(session) = drag_session.get() else {
                return;
            };
            let rw = rail_width.get_untracked();
            let travel = (rw - thumb_w).max(1.0);
            apply_drag_thumb_left(session.thumb, e.location.x.0 - session.grab_offset, travel);
        })
        .on_responder_release(move |_: &ResponderEvent| finish_drag())
        .on_responder_terminate(move |_: &ResponderEvent| finish_drag())
        .child(visual_track)
        .child(low_thumb_view)
        .child(high_thumb_view);

    view()
        .flex_col()
        .w_full()
        .focusable(move || !disabled_prop.get())
        .on_focus(move |_: &()| {
            if !disabled_prop.get_untracked() && crate::foundation::focus_ring_allowed() {
                focused.set(true);
            }
        })
        .on_blur(move |_: &()| focused.set(false))
        .on_key_down(move |ev: &KeyEvent| {
            if disabled_prop.get_untracked() {
                return;
            }
            let lo = min_prop.get_untracked();
            let hi = max_prop.get_untracked();
            let step = step_prop.get_untracked();
            let thumb = untracked(active_thumb);
            let (cur_lo, cur_hi) = untracked(display_pair);
            let cur = match thumb {
                RangeThumb::Low => cur_lo,
                RangeThumb::High => cur_hi,
            };
            match ev.key.as_str() {
                "ArrowRight" => commit_discrete(thumb, cur + if rtl { -step } else { step }),
                "ArrowLeft" => commit_discrete(thumb, cur + if rtl { step } else { -step }),
                "PageUp" => local_active_thumb.set(RangeThumb::Low),
                "PageDown" => local_active_thumb.set(RangeThumb::High),
                "Home" => commit_discrete(thumb, lo),
                "End" => commit_discrete(thumb, hi),
                _ => {}
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled_prop.get() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(rail)
}

/// Terminal (Cells) representation of [`RangeSlider`] (`[---●===●---]`).
pub fn terminal_range_slider_snapshot(state: &RangeSliderState, track_width: usize) -> String {
    let w = track_width.max(4);
    let (r_lo, r_hi) = state.ratios();
    let p_lo = (r_lo * ((w - 1) as f64)).round() as usize;
    let p_hi = (r_hi * ((w - 1) as f64)).round() as usize;
    let mut bar = String::with_capacity(w + 2);
    bar.push('[');
    for i in 0..w {
        if i == p_lo || i == p_hi {
            bar.push('●');
        } else if i > p_lo && i < p_hi {
            bar.push('=');
        } else {
            bar.push('-');
        }
    }
    bar.push(']');
    bar
}
