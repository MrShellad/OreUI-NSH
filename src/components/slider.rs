//! `Slider`: OreUI pixel range slider (`ore-slider`) built on `nsh-base`'s `Slider`.
//!
//! Features:
//! - High-frequency drag values are snapped and deduplicated in Rust before emitting `Change`.
//! - Full 5-state reactive loop (`Normal / Hovered / Focused / Pressed / Disabled`) with
//!   directional translucent 3D thumb bevel and outer `2px` white Focus Ring.
//! - Reactive `is_disabled`, `min`, `max`, `step`, `segmented`, `label`, `show_value`,
//!   `ui_scale` scaling, and `Direction::Rtl` mirroring.

use std::{cell::Cell, time::Instant};

use nsh_core::{TransformKind, TransformOrigin, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle,
        motion::{DURATION_FOCUS_MS, DURATION_SLIDER_MS, EASING_SLIDER_OVERSHOOT},
    },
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
    /// Emitted only when the snapped value changes (high-frequency drag converged in Rust).
    #[args(value)]
    Change(f64),
}

/// OreUI pixel slider component.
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
    let state = signal(SliderState::new(
        min_prop.get(),
        max_prop.get(),
        step_prop.get(),
        props.default_value.get(),
    ));
    let current = move || value_prop.get().unwrap_or_else(|| state.get().value);
    // Live drag value mirrors `nsh_base::slider()`'s immediate `on_change` synchronously
    // so segmented track fills & numeric readouts never wait for an async JS/TSX roundtrip.
    let live_override = signal(None::<f64>);
    let display_value = move || live_override.get().unwrap_or_else(current);
    // Clear optimistic live override once controlled `value_prop` catches up or updates externally.
    let last_prop = Cell::new(value_prop.get());
    effect(move || {
        let next_prop = value_prop.get();
        if next_prop != last_prop.get() {
            last_prop.set(next_prop);
            live_override.set(None);
        }
    });

    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let rtl = t.signals.direction == Direction::Rtl;
    let reduced = t.signals.reduced_motion;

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
    let b_dis = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Disabled);
    let thumb_bevel = move || if disabled_prop.get() { b_dis } else { b_rest };

    // Official Bedrock 1.27 (`gameplay-theme`) metrics:
    // track height = `1.2rem` (12pt), visible thumb = `3.2rem × 3.2rem` (32×32pt),
    // wrapped in a flush `1u` (2pt) white Focus Ring (`0px` gap).
    let thumb_w = 32.0_f32 * scale + unit * 2.0;
    let thumb_h = 32.0_f32 * scale + unit * 2.0;
    let total_h = thumb_h;
    let track_h = 12.0_f32 * scale;
    let track_top = (total_h - track_h) * 0.5;

    let ratio = move || {
        let lo = min_prop.get();
        let hi = max_prop.get();
        let span = hi - lo;
        if span <= f64::EPSILON {
            0.0_f32
        } else {
            ((display_value() - lo) / span).clamp(0.0, 1.0) as f32
        }
    };

    // Motion for segmented track overlay only (continuous sliders use `nsh_base::slider()`'s
    // native `range_style`, which moves in exact 0ms same-frame lockstep with the thumb via `ctl.pending`).
    let fill_scale = animated_value(ratio());
    let prev_ratio = Cell::new(ratio());
    let last_change = Cell::new(None::<Instant>);
    effect(move || {
        let next = ratio();
        if (next - prev_ratio.get()).abs() > 0.0005 {
            prev_ratio.set(next);
            let now = Instant::now();
            let is_dragging = last_change
                .get()
                .is_some_and(|prev| now.duration_since(prev).as_millis() <= 250);
            last_change.set(Some(now));
            if reduced || is_dragging || !segmented_prop.get() {
                fill_scale.set(next);
            } else {
                let _ = fill_scale.timing(next, DURATION_SLIDER_MS, EASING_SLIDER_OVERSHOOT);
            }
        }
    });

    // Always render `visual_track` at `z_index(0)` behind `track` (`z_index(5)`) & `thumb` (`z_index(10)`)
    // because NSH paints a container's border after its children (so putting a border directly on
    // `indicator` would draw horizontal stripes across `thumb`).
    let mut track_inner = view()
        .relative()
        .w_full()
        .h_full()
        .bg(move || {
            if disabled_prop.get() {
                disabled_bg
            } else {
                slider_track_bg
            }
        })
        .child(when(
            move || segmented_prop.get(),
            move || {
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
                    .bind_transform(TransformKind::ScaleX, &fill_scale)
                    .bg(move || {
                        if disabled_prop.get() {
                            disabled_bg
                        } else {
                            primary_bg
                        }
                    })
            },
        ))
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
        .left(px(0.0))
        .right(px(0.0))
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

    let mut base = nsh_base::slider()
        .min(move || min_prop.get())
        .max(move || max_prop.get())
        .step(move || step_prop.get())
        .value(move || nsh_base::SliderValue::Single(current()))
        .disabled(move || disabled_prop.get());
    if let Some(lbl) = props.accessibility_label.get() {
        base = base.accessibility_label(lbl);
    }
    let base = base
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .track_style(move |s| s.w_full().h(px(total_h)).px(px(unit)).justify_center().z_index(5))
        // Borderless inner indicator aligned strictly inside `visual_track`'s 2px outer border so
        // `range` renders in 0ms native lockstep with `thumb` and `thumb` cleanly occludes both.
        .indicator_style(move |s| s.w_full().h(px((track_h - unit * 2.0).max(unit * 2.0))))
        .range_style(move |s| {
            let s = s.h_full();
            if segmented_prop.get() {
                s
            } else {
                s.bg(if disabled_prop.get() {
                    disabled_bg
                } else {
                    primary_bg
                })
                .border_t(px(unit))
                .border_color(if disabled_prop.get() {
                    transparent
                } else {
                    track_hl_tl
                })
            }
        })
        .thumb_style(move |s| s.w(px(thumb_w)).h(px(thumb_h)).z_index(10))
        .render_thumb(move |_: &nsh_base::SliderThumbContext| {
            // Official Bedrock 1.27 flush `1u` (2px) white Focus Ring around the opaque 3D Secondary thumb.
            view()
                .flex_col()
                .w_full()
                .h_full()
                .border(px(unit))
                .border_color(move || {
                    if !disabled_prop.get() && focused.get() {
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
                                    } else if hovered.get() {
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
                                            } else if hovered.get() {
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
                                            } else if hovered.get() {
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
                                            } else if hovered.get() {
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
                                            } else if hovered.get() {
                                                thumb_br_hover
                                            } else {
                                                thumb_br_rest
                                            }
                                        }),
                                ),
                        ),
                )
        })
        .on_change(move |sv: &nsh_base::SliderValue| {
            if disabled_prop.get() {
                return;
            }
            let raw = match *sv {
                nsh_base::SliderValue::Single(v) => v,
                nsh_base::SliderValue::Range(v, _) => v,
            };
            let mut s = SliderState::new(min_prop.get(), max_prop.get(), step_prop.get(), display_value());
            if let Some(converged) = s.update_raw(raw) {
                state.set(s);
                live_override.set(Some(converged));
                cx.emit(SliderEvent::Change(converged));
            }
        })
        .on_change_end(move |_: &nsh_base::SliderValue| {
            live_override.set(None);
        })
        .child(visual_track);

    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let sm_font = t.semantic.font_size_sm;

    view()
        .flex_col()
        .w_full()
        .gap(px(unit * 2.0))
        .on_focus(move |_: &()| {
            if !disabled_prop.get() {
                focused.set(true);
            }
        })
        .on_blur(move |_: &()| focused.set(false))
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
        .child(base)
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
