//! `Slider`: OreUI pixel range slider (`ore-slider`) with zero-dead-zone edge geometry
//! and native silky-smooth 1:1 pointer dragging.
//!
//! Features:
//! - **Zero edge dead zone**: track rail is inset by `half_thumb` so at `min` (`0%`) and
//!   `max` (`100%`) the entire `32×32pt` thumb sits 100% inside the interactive hit container.
//! - **Silky-smooth dragging**: thumb and active fill track pointer movement 1:1 at native
//!   frame rate (preserving grab offset when pressing anywhere on the thumb so it never jumps),
//!   while snapping & deduplicating emitted [`SliderEvent::Change`] values in Rust and
//!   settling cleanly onto the exact step tick with [`SliderEvent::ChangeEnd`] on release.
//! - Full 5-state reactive loop (`Normal / Hovered / Focused / Pressed / Disabled`) with
//!   directional 3D thumb bevel, `2px` white Focus Ring, keyboard/gamepad stepping,
//!   `ui_scale` scaling, and `Direction::Rtl` mirroring.

use std::cell::Cell;

use nsh_core::{AccessibilityActionDef, AccessibilityValue, KeyEvent, TransformOrigin, prelude::*};

use crate::{
    foundation::{BevelState, BevelStyle, motion::DURATION_FOCUS_MS},
    theme::{Direction, OreVariant, theme},
};

/// Pure Rust state machine with step snapping & bridge-throttling deduplication.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderState {
    /// Minimum bound.
    pub min: f64,
    /// Maximum bound.
    pub max: f64,
    /// Discrete step increment (`> 0.0`).
    pub step: f64,
    /// Current snapped value.
    pub value: f64,
}

impl SliderState {
    /// Create a clamped & snapped slider state.
    pub fn new(min: f64, max: f64, step: f64, initial: f64) -> Self {
        let mut s = Self {
            min,
            max: max.max(min),
            step: if step > 0.0 { step } else { 1.0 },
            value: min,
        };
        s.value = s.snap(initial);
        s
    }

    /// Snap and clamp a raw coordinate/value to `[min, max]` in increments of `step`.
    pub fn snap(&self, raw: f64) -> f64 {
        let clamped = raw.clamp(self.min, self.max);
        let steps = ((clamped - self.min) / self.step).round();
        (self.min + steps * self.step).clamp(self.min, self.max)
    }

    /// Apply a raw drag value; returns `Some(new_value)` ONLY if the snapped value changed
    /// (converging high-frequency drag events in Rust before crossing the TSX bridge).
    pub fn update_raw(&mut self, raw: f64) -> Option<f64> {
        let next = self.snap(raw);
        if (next - self.value).abs() > f64::EPSILON {
            self.value = next;
            Some(next)
        } else {
            None
        }
    }

    /// Step via keyboard Left/Right/Up/Down arrows (`delta = -1 | +1`).
    pub fn step_by(&mut self, delta: i32) -> Option<f64> {
        self.update_raw(self.value + (delta as f64) * self.step)
    }

    /// Normalized progress in `0.0..=1.0`.
    pub fn ratio(&self) -> f64 {
        let span = self.max - self.min;
        if span <= f64::EPSILON {
            0.0
        } else {
            ((self.value - self.min) / span).clamp(0.0, 1.0)
        }
    }
}

/// Props for [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// Optional header label rendered above the start of the slider track.
    pub label: Prop<Option<SharedString>>,
    /// Whether to display the current numeric value above the end of the track.
    #[prop(default)]
    pub show_value: Prop<bool>,
    /// Minimum slider value.
    #[prop(default = 0.0)]
    pub min: Prop<f64>,
    /// Maximum slider value.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step size.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Controlled value.
    pub value: Prop<Option<f64>>,
    /// Uncontrolled initial value.
    #[prop(default = 0.0)]
    pub default_value: Prop<f64>,
    /// Whether to render discrete `2px` black segment dividers across the track.
    #[prop(default)]
    pub segmented: Prop<bool>,
    /// Disables dragging and keyboard stepping.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Accessible name for the slider.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// Emitted when the snapped value changes during dragging or keyboard stepping.
    #[args(value)]
    Change(f64),
    /// Emitted once when a drag gesture finishes or a keyboard step commits.
    #[args(value)]
    ChangeEnd(f64),
}

#[derive(Debug, Clone, Copy)]
struct ActiveDrag {
    /// Distance from thumb left edge to pointer X when the drag began (`0..=thumb_w`).
    grab_offset: f32,
    /// Last snapped value observed during this drag.
    last_snapped: f64,
    /// Whether the gesture updated or jumped the value.
    changed: bool,
}

/// OreUI pixel slider component with smooth pointer tracking and full-thumb edge hit testing.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let min_prop = props.min;
    let max_prop = props.max;
    let step_prop = props.step;
    let disabled_prop = props.is_disabled;
    let segmented_prop = props.segmented;
    let label_prop = props.label;
    let show_val_prop = props.show_value;
    let value_prop = props.value;

    let focused = signal(false);
    let hovered = signal(false);
    let dragging = signal(false);
    let rail_width = signal(0.0_f32);
    // Continuous normalized ratio (`0.0..=1.0`) while dragging so thumb & fill glide 1:1
    // at native frame rate without coarse-step freezing.
    let drag_ratio = signal(None::<f32>);
    let drag_session = stored(None::<ActiveDrag>);

    let state = signal(SliderState::new(
        min_prop.get(),
        max_prop.get(),
        step_prop.get(),
        props.default_value.get(),
    ));
    let current = move || value_prop.get().unwrap_or_else(|| state.get().value);
    let live_override = signal(None::<f64>);
    let display_value = move || live_override.get().unwrap_or_else(current);

    let last_prop = Cell::new(value_prop.get());
    effect(move || {
        let next_prop = value_prop.get();
        if next_prop != last_prop.get() {
            last_prop.set(next_prop);
            if !dragging.get_untracked() {
                live_override.set(None);
            }
        }
    });

    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let rtl = t.signals.direction == Direction::Rtl;

    let disabled_bg = t.semantic.disabled_bg;
    let primary_bg = t.semantic.primary.bg;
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
    let thumb_bevel = move || {
        if disabled_prop.get() {
            b_dis
        } else if dragging.get() {
            b_press
        } else {
            b_rest
        }
    };

    // Official Bedrock 1.27 (`gameplay-theme`) metrics:
    // track height = `1.2rem` (12pt), visible thumb = `3.2rem × 3.2rem` (32×32pt),
    // wrapped in a flush `1u` (2pt) white Focus Ring (`0px` gap).
    let thumb_w = 32.0_f32 * scale + unit * 2.0;
    let thumb_h = 32.0_f32 * scale + unit * 2.0;
    let half_thumb = thumb_w * 0.5;
    let total_h = thumb_h;
    let track_h = 12.0_f32 * scale;
    let track_top = (total_h - track_h) * 0.5;
    let track_inset = (half_thumb - unit).max(0.0);

    let snapped_ratio = move || {
        let lo = min_prop.get();
        let hi = max_prop.get();
        let span = hi - lo;
        if span <= f64::EPSILON {
            0.0_f32
        } else {
            ((display_value() - lo) / span).clamp(0.0, 1.0) as f32
        }
    };

    // Visual ratio follows pointer continuously while dragging and snaps cleanly on release.
    let visual_ratio = move || drag_ratio.get().unwrap_or_else(snapped_ratio);

    let snap_ratio_to_value = move |frac: f32| -> f64 {
        let lo = min_prop.get_untracked();
        let hi = max_prop.get_untracked();
        let step = step_prop.get_untracked();
        let raw = lo + (hi - lo) * f64::from(frac.clamp(0.0, 1.0));
        SliderState::new(lo, hi, step, raw).value
    };

    let apply_drag_thumb_left = move |thumb_left: f32, travel: f32| {
        let clamped_left = thumb_left.clamp(0.0, travel);
        let raw_frac = if travel <= 0.5 {
            0.0
        } else if rtl {
            1.0 - (clamped_left / travel)
        } else {
            clamped_left / travel
        };
        drag_ratio.set(Some(raw_frac));

        let next_val = snap_ratio_to_value(raw_frac);
        if let Some(mut session) = drag_session.get()
            && (next_val - session.last_snapped).abs() > f64::EPSILON
        {
            session.last_snapped = next_val;
            session.changed = true;
            drag_session.replace(Some(session));

            let next_state = SliderState::new(
                min_prop.get_untracked(),
                max_prop.get_untracked(),
                step_prop.get_untracked(),
                next_val,
            );
            state.set(next_state);
            live_override.set(Some(next_val));
            cx.emit(SliderEvent::Change(next_val));
        }
    };

    let finish_drag = move || {
        dragging.set(false);
        drag_ratio.set(None);
        if let Some(session) = drag_session.replace(None) {
            let final_val = session.last_snapped;
            if session.changed {
                cx.emit(SliderEvent::ChangeEnd(final_val));
            }
            // Release optimistic override when controlled prop already matches (or after ChangeEnd).
            if value_prop
                .get_untracked()
                .is_some_and(|v| (v - final_val).abs() <= f64::EPSILON)
            {
                live_override.set(None);
            }
        }
    };

    let commit_discrete = move |target: f64| {
        let lo = min_prop.get_untracked();
        let hi = max_prop.get_untracked();
        let step = step_prop.get_untracked();
        let cur = display_value();
        let mut s = SliderState::new(lo, hi, step, cur);
        if let Some(next_val) = s.update_raw(target) {
            state.set(s);
            live_override.set(Some(next_val));
            cx.emit(SliderEvent::Change(next_val));
            cx.emit(SliderEvent::ChangeEnd(next_val));
        }
    };

    // Cancel any active drag if the slider becomes disabled mid-gesture.
    effect(move || {
        if disabled_prop.get() {
            untracked(|| {
                if drag_session.replace(None).is_some() {
                    dragging.set(false);
                    drag_ratio.set(None);
                    live_override.set(None);
                }
            });
        }
    });

    // Inner track bar spans `[half_thumb, rail_w - half_thumb]` (exact width = `travel`),
    // so the filled region and discrete tick marks align 1:1 with the thumb center at every value.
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
        // Continuous 0ms same-frame GPU-accelerated fill locked directly to `visual_ratio()`.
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
                .style_with(move |s| s.scale_x(visual_ratio()))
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

    let init_min = min_prop.get();
    let init_max = max_prop.get();
    let init_step = step_prop.get();
    if init_step > 0.0 && init_max > init_min {
        let count = ((init_max - init_min) / init_step).round() as usize;
        if (2..=24).contains(&count) {
            for i in 1..count {
                let frac = i as f32 / count as f32;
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
        }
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

    // 3D Square Bedrock Thumb positioned via pure GPU `translate_x` (`0..=travel`)
    // so dragging never triggers Taffy layout passes and never overflows the hit container.
    let thumb_view = view()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .w(px(thumb_w))
        .h(px(thumb_h))
        .z_index(10)
        .pointer_events(PointerEvents::None)
        .style_with(move |s| {
            let f = visual_ratio();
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
            if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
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
                        .w_full()
                        .bg(move || {
                            if disabled_prop.get() {
                                disabled_bg
                            } else if hovered.get() || dragging.get() {
                                thumb_hover_active
                            } else {
                                thumb_rest_active
                            }
                        })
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
                                    } else if hovered.get() || dragging.get() {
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
                                    } else if hovered.get() || dragging.get() {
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
                                    } else if hovered.get() || dragging.get() {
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
                                    } else if hovered.get() || dragging.get() {
                                        thumb_br_hover
                                    } else {
                                        thumb_br_rest
                                    }
                                }),
                        ),
                ),
        );

    let a11y_action = |name: &str| AccessibilityActionDef {
        name: name.into(),
        label: None,
    };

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
        .optional_label(move || props.accessibility_label.get().or_else(|| label_prop.get()))
        .accessibility_value(move || {
            let lo = min_prop.get();
            let hi = max_prop.get();
            let now = display_value();
            Some(AccessibilityValue {
                min: Some(lo as f32),
                max: Some(hi as f32),
                now: Some(now as f32),
                text: Some(format!("{now}").into()),
                ..Default::default()
            })
        })
        .accessibility_actions(vec![a11y_action("increment"), a11y_action("decrement")])
        .on_accessibility_action(move |name: &str| {
            if disabled_prop.get_untracked() {
                return;
            }
            let step = step_prop.get_untracked();
            let cur = display_value();
            match name {
                "increment" => commit_discrete(cur + step),
                "decrement" => commit_discrete(cur - step),
                _ => {}
            }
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
            let cur_frac = untracked(snapped_ratio);
            let cur_thumb_left = if rtl {
                (1.0 - cur_frac) * travel
            } else {
                cur_frac * travel
            };
            let local_x = e.location.x.0;
            let hit_thumb = local_x >= cur_thumb_left && local_x <= cur_thumb_left + thumb_w;
            let (grab_offset, start_thumb_left) = if hit_thumb {
                // Pressing anywhere on the thumb preserves grab offset (zero jump, zero dead zone).
                (local_x - cur_thumb_left, cur_thumb_left)
            } else {
                // Pressing outside the thumb centers the thumb directly under the pointer.
                (half_thumb, (local_x - half_thumb).clamp(0.0, travel))
            };

            let cur_val = untracked(display_value);
            drag_session.replace(Some(ActiveDrag {
                grab_offset,
                last_snapped: cur_val,
                changed: false,
            }));
            dragging.set(true);
            if hit_thumb {
                drag_ratio.set(Some(cur_frac));
            } else {
                apply_drag_thumb_left(start_thumb_left, travel);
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
            // Track absolute rail-local pointer coordinate directly (zero delta/timestamp drift).
            apply_drag_thumb_left(e.location.x.0 - session.grab_offset, travel);
        })
        .on_responder_release(move |_: &ResponderEvent| finish_drag())
        .on_responder_terminate(move |_: &ResponderEvent| finish_drag())
        .child(visual_track)
        .child(thumb_view);

    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let sm_font = t.semantic.font_size_sm;

    view()
        .flex_col()
        .w_full()
        .gap(px(unit * 2.0))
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
            let cur = display_value();
            let delta = match ev.key.as_str() {
                "ArrowRight" => Some(if rtl { -step } else { step }),
                "ArrowLeft" => Some(if rtl { step } else { -step }),
                "PageUp" => Some(step * 2.0),
                "PageDown" => Some(-step * 2.0),
                "Home" => {
                    commit_discrete(lo);
                    None
                }
                "End" => {
                    commit_discrete(hi);
                    None
                }
                _ => None,
            };
            if let Some(d) = delta {
                commit_discrete(cur + d);
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled_prop.get() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
        })
        .child(when(
            move || label_prop.get().is_some() || show_val_prop.get(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .child(when(
                        move || label_prop.get().is_some(),
                        move || {
                            text(move || label_prop.get().unwrap_or_default())
                                .text_color(move || {
                                    if disabled_prop.get() {
                                        text_muted
                                    } else {
                                        text_primary
                                    }
                                })
                                .text_size(px(sm_font))
                        },
                    ))
                    .child(when(
                        move || show_val_prop.get(),
                        move || {
                            text(move || format!("{}", display_value()))
                                .text_color(move || {
                                    if disabled_prop.get() {
                                        text_muted
                                    } else {
                                        text_primary
                                    }
                                })
                                .text_size(px(sm_font))
                        },
                    ))
            },
        ))
        .child(rail)
}

/// Terminal (Cells) representation of [`Slider`] (`[===●---]`).
pub fn terminal_slider_snapshot(state: &SliderState, track_width: usize) -> String {
    let w = track_width.max(3);
    let pos = (state.ratio() * ((w - 1) as f64)).round() as usize;
    let mut bar = String::with_capacity(w + 2);
    bar.push('[');
    for i in 0..w {
        if i == pos {
            bar.push('●');
        } else if i < pos {
            bar.push('=');
        } else {
            bar.push('-');
        }
    }
    bar.push(']');
    bar
}
