//! `Stepper`: Minecraft Bedrock OreUI numeric stepper (`[-] [ value ] [+]`).
//!
//! Combines two 3D beveled Secondary step buttons seamlessly joined (`ml(-unit)`) to a
//! recessed `#313233` numeric readout with `4px` top recessed inner shadow:
//! - Clamps values cleanly to `[min, max]` snapped by `step`.
//! - Locks the center value cell width via `min_value_width` (Zero Layout Shift when digits grow).
//! - Supports keyboard `ArrowUp` / `ArrowRight` (+step), `ArrowDown` / `ArrowLeft` (-step),
//!   `Home` (`min`), `End` (`max`), and `200ms` validation error shake when `is_invalid` flips true.

use std::cell::Cell;

use nsh_core::{Color, element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, Size,
        motion::{DURATION_FOCUS_MS, play_error_shake},
        ore_bevel_box_reactive,
    },
    theme::{OreVariant, theme},
};

/// Pure Rust state machine for [`Stepper`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepperState {
    /// Minimum allowed value.
    pub min: f32,
    /// Maximum allowed value.
    pub max: f32,
    /// Step increment (`> 0.0`).
    pub step: f32,
    /// Current snapped value.
    pub value: f32,
}

impl StepperState {
    /// Create a new [`StepperState`] snapped & clamped into `[min, max]`.
    pub fn new(min: f32, max: f32, step: f32, value: f32) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let step = if step > 0.0 { step } else { 1.0 };
        let mut s = Self {
            min: lo,
            max: hi,
            step,
            value: lo,
        };
        s.value = s.snap(value);
        s
    }

    fn snap(&self, raw: f32) -> f32 {
        let clamped = raw.clamp(self.min, self.max);
        let steps = ((clamped - self.min) / self.step).round();
        let snapped = (self.min + steps * self.step).clamp(self.min, self.max);
        // Clean floating-point epsilon noise (e.g. 0.30000001 -> 0.3).
        (snapped * 10_000.0).round() / 10_000.0
    }

    /// Whether decrementing is possible.
    pub fn can_decrement(&self) -> bool {
        self.value > self.min + 1e-5
    }

    /// Whether incrementing is possible.
    pub fn can_increment(&self) -> bool {
        self.value < self.max - 1e-5
    }

    /// Increment by `step`; returns `Some(new_value)` if changed.
    pub fn increment(&mut self) -> Option<f32> {
        self.set_clamped(self.value + self.step)
    }

    /// Decrement by `step`; returns `Some(new_value)` if changed.
    pub fn decrement(&mut self) -> Option<f32> {
        self.set_clamped(self.value - self.step)
    }

    /// Clamp & snap to `target`; returns `Some(new_value)` if changed.
    pub fn set_clamped(&mut self, target: f32) -> Option<f32> {
        let next = self.snap(target);
        if (next - self.value).abs() < 1e-5 {
            None
        } else {
            self.value = next;
            Some(next)
        }
    }
}

/// Format a numeric stepper value cleanly without trailing `.0` for integers.
pub fn format_stepper_value(value: f32, unit_label: Option<&str>) -> String {
    let num = if (value - value.round()).abs() < 1e-4 {
        format!("{}", value.round() as i64)
    } else {
        let s = format!("{value:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    };
    match unit_label {
        Some(u) if !u.is_empty() => format!("{num} {u}"),
        _ => num,
    }
}

/// Props for [`Stepper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepperProps {
    /// Optional visible label rendered above the stepper.
    pub label: Prop<Option<SharedString>>,
    /// Optional helper description rendered below the stepper.
    pub description: Prop<Option<SharedString>>,
    /// Optional validation error message displayed when `is_invalid` is `true`.
    pub error_message: Prop<Option<SharedString>>,
    /// Controlled numeric value.
    pub value: Prop<Option<f32>>,
    /// Uncontrolled initial value (default `0.0`).
    #[prop(default)]
    pub default_value: Prop<f32>,
    /// Minimum allowed value (default `0.0`).
    #[prop(default)]
    pub min: Prop<f32>,
    /// Maximum allowed value (default `100.0`).
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    /// Step increment per click/key press (default `1.0`).
    #[prop(default = 1.0)]
    pub step: Prop<f32>,
    /// Optional unit suffix displayed inside the readout (e.g. `"人"`, `"区块"`, `"%"`).
    pub unit_label: Prop<Option<SharedString>>,
    /// Control height preset (`sm` | `md` | `lg`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Minimum width of the center value readout in points (scaled by `ui_scale`, prevents width jitter).
    #[prop(default = 96.0)]
    pub min_value_width: Prop<f32>,
    /// Disables both step buttons and keyboard stepping.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Marks the control as invalid (danger border + error shake + error message).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Marks the field as required (`*` beside label).
    #[prop(default)]
    pub is_required: Prop<bool>,
    /// Optional accessibility label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Stepper`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepperEvent {
    /// Emitted when the numeric value changes.
    #[args(value)]
    Change(f32),
}

fn pixel_minus(color: impl Fn() -> Color + Copy + 'static, unit: f32) -> View {
    view().w(px(unit * 5.0)).h(px(unit)).bg(color)
}

fn pixel_plus(color: impl Fn() -> Color + Copy + 'static, unit: f32) -> View {
    view()
        .relative()
        .w(px(unit * 5.0))
        .h(px(unit * 5.0))
        .child(
            view()
                .absolute()
                .top(px(unit * 2.0))
                .left(px(0.0))
                .w(px(unit * 5.0))
                .h(px(unit))
                .bg(color),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(unit * 2.0))
                .w(px(unit))
                .h(px(unit * 5.0))
                .bg(color),
        )
}

/// OreUI 3D beveled numeric stepper with recessed value box and Zero Layout Shift.
#[component]
pub fn Stepper(props: StepperProps, cx: Scope<StepperEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let reduced = t.signals.reduced_motion;
    let space_step = t.semantic.space_step;
    let desktop = is_desktop();

    let label_prop = props.label;
    let desc_prop = props.description;
    let err_prop = props.error_message;
    let value_prop = props.value;
    let min_prop = props.min;
    let max_prop = props.max;
    let step_prop = props.step;
    let unit_label_prop = props.unit_label;
    let size_prop = props.size;
    let min_val_w_prop = props.min_value_width;
    let disabled_prop = props.is_disabled;
    let invalid_prop = props.is_invalid;
    let required_prop = props.is_required;

    let init_state = StepperState::new(
        min_prop.get(),
        max_prop.get(),
        step_prop.get(),
        props.default_value.get(),
    );
    let internal = signal(init_state.value);
    let focused = signal(false);

    let current_state = move || {
        let raw = value_prop.get().unwrap_or_else(|| internal.get());
        StepperState::new(min_prop.get(), max_prop.get(), step_prop.get(), raw)
    };

    let apply_next = move |next: f32| {
        internal.set(next);
        cx.emit(StepperEvent::Change(next));
    };

    let dec_disabled = move || disabled_prop.get() || !current_state().can_decrement();
    let inc_disabled = move || disabled_prop.get() || !current_state().can_increment();

    let s_rest = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Rest);
    let s_hover = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Hover);
    let s_press = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Pressed);
    let s_disabled = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Disabled);

    let focus_ring = t.semantic.border_focus;
    let disabled_bg = t.semantic.disabled_bg;
    let active_bg = it.bg;
    let active_shadow = it.inner_shadow;
    let disabled_shadow = it.disabled_inner_shadow;
    let border_default = it.border;
    let border_disabled = t.semantic.border_disabled;
    let border_invalid = it.border_invalid;
    let fg_active = it.fg;
    let fg_disabled = t.semantic.text_disabled;
    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let ctrl_h = move || size_prop.get().scaled_height(desktop, scale);

    let dec_hov = signal(false);
    let dec_prs = signal(false);
    let dec_foc = signal(false);
    let dec_bevel = move || {
        if dec_disabled() {
            s_disabled
        } else if dec_prs.get() {
            s_press
        } else if dec_hov.get() {
            s_hover
        } else {
            s_rest
        }
    };
    let dec_btn =
        crate::foundation::bind_component_focus(nsh_base::button(), dec_foc, dec_disabled)
            .disabled(dec_disabled)
            .cursor(move || {
                if dec_disabled() {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                }
            })
            .accessibility_label(SharedString::from("Decrease"))
            .on_mouse_enter(move |_: &MouseEvent| {
                if !dec_disabled() {
                    dec_hov.set(true);
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                dec_hov.set(false);
                dec_prs.set(false);
            })
            .on_press_down(move |_: &()| {
                if !dec_disabled() {
                    dec_prs.set(true);
                }
            })
            .on_press_up(move |_: &()| dec_prs.set(false))
            .on_press(move |_: &()| {
                dec_prs.set(false);
                if !dec_disabled()
                    && let Some(next) = current_state().decrement()
                {
                    apply_next(next);
                }
            })
            .child(
                view()
                    .w(move || px(ctrl_h()))
                    .h(move || px(ctrl_h()))
                    .flex_col()
                    .child(ore_bevel_box_reactive(
                        dec_bevel,
                        move || crate::foundation::is_focus_ring_visible(dec_foc),
                        focus_ring,
                        unit,
                        pixel_minus(
                            move || {
                                if dec_disabled() {
                                    s_disabled.foreground
                                } else {
                                    s_rest.foreground
                                }
                            },
                            unit,
                        ),
                    )),
            );

    let inc_hov = signal(false);
    let inc_prs = signal(false);
    let inc_foc = signal(false);
    let inc_bevel = move || {
        if inc_disabled() {
            s_disabled
        } else if inc_prs.get() {
            s_press
        } else if inc_hov.get() {
            s_hover
        } else {
            s_rest
        }
    };
    let inc_btn =
        crate::foundation::bind_component_focus(nsh_base::button(), inc_foc, inc_disabled)
            .disabled(inc_disabled)
            .cursor(move || {
                if inc_disabled() {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                }
            })
            .accessibility_label(SharedString::from("Increase"))
            .on_mouse_enter(move |_: &MouseEvent| {
                if !inc_disabled() {
                    inc_hov.set(true);
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                inc_hov.set(false);
                inc_prs.set(false);
            })
            .on_press_down(move |_: &()| {
                if !inc_disabled() {
                    inc_prs.set(true);
                }
            })
            .on_press_up(move |_: &()| inc_prs.set(false))
            .on_press(move |_: &()| {
                inc_prs.set(false);
                if !inc_disabled()
                    && let Some(next) = current_state().increment()
                {
                    apply_next(next);
                }
            })
            .child(
                view()
                    .w(move || px(ctrl_h()))
                    .h(move || px(ctrl_h()))
                    .flex_col()
                    .child(ore_bevel_box_reactive(
                        inc_bevel,
                        move || crate::foundation::is_focus_ring_visible(inc_foc),
                        focus_ring,
                        unit,
                        pixel_plus(
                            move || {
                                if inc_disabled() {
                                    s_disabled.foreground
                                } else {
                                    s_rest.foreground
                                }
                            },
                            unit,
                        ),
                    )),
            );

    // Recessed center value readout aligned with outer button inner frame (subtracts 1u focus ring top/bottom).
    let readout = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .min_w(move || px(min_val_w_prop.get() * scale))
        .h(move || px((ctrl_h() - unit * 2.0).max(36.0 * scale)))
        .px(px(space_step * 3.0))
        .pt(px(unit * 2.0))
        .bg(move || {
            if disabled_prop.get() {
                disabled_bg
            } else {
                active_bg
            }
        })
        .border(px(it.border_width))
        .border_color(move || {
            if disabled_prop.get() {
                border_disabled
            } else if invalid_prop.get() {
                border_invalid
            } else {
                border_default
            }
        })
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit * 2.0))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        disabled_shadow
                    } else {
                        active_shadow
                    }
                }),
        )
        .child(
            text(move || {
                let u = unit_label_prop.get();
                format_stepper_value(current_state().value, u.as_deref())
            })
            .text_color(move || {
                if disabled_prop.get() {
                    fg_disabled
                } else {
                    fg_active
                }
            })
            .text_size(move || px(size_prop.get().font_size(body_font, sm_font)))
            .font_weight(FontWeight::BOLD),
        );

    let shake_x = animated_value(0.0);
    let prev_invalid = Cell::new(invalid_prop.get());
    effect(move || {
        let inv = invalid_prop.get();
        if inv && !prev_invalid.get() {
            play_error_shake(&shake_x, 4.0 * scale, reduced);
        }
        prev_invalid.set(inv);
    });

    let control_row = view()
        .flex_row()
        .items_center()
        .self_start()
        .focusable(true)
        .border(px(unit))
        .border_color(move || {
            if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
                focus_ring
            } else {
                transparent
            }
        })
        .transition_colors()
        .duration(if reduced { 0.0 } else { DURATION_FOCUS_MS })
        .ease_out()
        .bind_translate_x(&shake_x)
        .optional_label(props.accessibility_label)
        .on_focus(move |_: &()| {
            if !disabled_prop.get() && crate::foundation::focus_ring_allowed() {
                focused.set(true);
            }
        })
        .on_blur(move |_: &()| focused.set(false))
        .on_key_down(move |ev: &KeyEvent| {
            if disabled_prop.get() {
                return;
            }
            let mut st = current_state();
            let changed = match ev.key.as_str() {
                "ArrowUp" | "ArrowRight" => st.increment(),
                "ArrowDown" | "ArrowLeft" => st.decrement(),
                "Home" => st.set_clamped(st.min),
                "End" => st.set_clamped(st.max),
                _ => None,
            };
            if let Some(next) = changed {
                apply_next(next);
            }
        })
        .child(dec_btn)
        .child(readout)
        .child(inc_btn);

    view()
        .flex_col()
        .gap(px(space_step))
        .child(when(
            move || label_prop.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(unit))
                    .child(
                        text(move || label_prop.get().unwrap_or_default())
                            .text_color(move || {
                                if disabled_prop.get() {
                                    text_muted
                                } else {
                                    text_primary
                                }
                            })
                            .text_size(px(body_font))
                            .line_height(px(20.0 * scale)),
                    )
                    .child(when(
                        move || required_prop.get(),
                        move || {
                            text("*")
                                .text_color(border_invalid)
                                .text_size(px(body_font))
                                .line_height(px(20.0 * scale))
                        },
                    ))
            },
        ))
        .child(control_row)
        .child(when(
            move || desc_prop.get().is_some(),
            move || {
                text(move || desc_prop.get().unwrap_or_default())
                    .text_color(text_muted)
                    .text_size(px(sm_font))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(when(
            move || invalid_prop.get() && err_prop.get().is_some(),
            move || {
                text(move || err_prop.get().unwrap_or_default())
                    .text_color(border_invalid)
                    .text_size(px(sm_font))
                    .line_height(px(20.0 * scale))
            },
        ))
}

/// Terminal (Cells) representation of [`Stepper`].
pub fn terminal_stepper_snapshot(value: f32, unit_label: Option<&str>) -> String {
    let formatted = format_stepper_value(value, unit_label);
    format!("[-] [ {formatted} ] [+]")
}
