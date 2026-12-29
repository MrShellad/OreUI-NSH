//! `TextFieldWithButton`: Official Minecraft Bedrock 1.27 joined input + action button
//! (`world-seed-with-button` / `TextFieldWithButton`).
//!
//! Matches `menus-theme` (`baseTextField` + adjacent `pressable` button sharing a single `2px`
//! `#1E1E1F` vertical seam border):
//! - Left side: recessed `#313233` native input with `4px` `#242425` top inner shadow, `#6CC349`
//!   caret, optional `clearable` button, full IME / clipboard / selection, and `Cursor::Text`.
//! - Right side: seamlessly joined OreUI beveled button (sharing the `2px` inner seam via
//!   `.ml(px(-unit))`) with full Rest / Hover / Pressed / Disabled visual states and `Cursor::Pointer`.
//! - Ideal for "World Seed + Randomize", "Invite Link + Copy", or "Server IP + Verify".

use std::cell::Cell;

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, Size,
        motion::{DURATION_FOCUS_MS, play_error_shake},
    },
    theme::{component::OreVariant, theme},
};

/// Props for [`TextFieldWithButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldWithButtonProps {
    /// Visible label rendered above the control.
    pub label: Prop<Option<SharedString>>,
    /// Helper description rendered below the control.
    pub description: Prop<Option<SharedString>>,
    /// Validation error message rendered when `is_invalid` is true.
    pub error_message: Prop<Option<SharedString>>,
    /// Controlled input text value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled initial input text value.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Label displayed on the joined trailing action button (e.g. `"随机"` / `"复制"`).
    pub button_label: Prop<SharedString>,
    /// Visual variant of the trailing action button (default `Secondary`).
    #[prop(default = OreVariant::Secondary)]
    pub button_variant: Prop<OreVariant>,
    /// Control height preset (`sm` | `md` | `lg`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables both input and trailing button.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Disables only the trailing action button independently.
    #[prop(default)]
    pub is_button_disabled: Prop<bool>,
    /// Makes the input text read-only (copyable, not editable; button stays active).
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// Marks the field as required (`*` indicator beside label).
    #[prop(default)]
    pub is_required: Prop<bool>,
    /// Marks the field as invalid (danger border & reactive `error_message`).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Shows an inline `✕` clear button when non-empty and editable.
    #[prop(default)]
    pub clearable: Prop<bool>,
    /// Enables platform spell-check / auto-correction (default `false` for seeds, IPs, and links).
    #[prop(default)]
    pub auto_correct: Prop<bool>,
    /// Optional accessibility label for the input field.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`TextFieldWithButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextFieldWithButtonEvent {
    /// Emitted whenever the input text changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted when the user submits with Enter.
    #[args(value)]
    Submit(SharedString),
    /// Emitted when the joined trailing action button is pressed (carries current input value).
    #[args(value)]
    Action(SharedString),
}

/// Official Bedrock 1.27 joined recessed `TextField` + beveled action button sharing a `2px` seam.
#[component]
pub fn TextFieldWithButton(
    props: TextFieldWithButtonProps,
    cx: Scope<TextFieldWithButtonEvent>,
) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let reduced = t.signals.reduced_motion;
    let space_step = t.semantic.space_step;
    let desktop = is_desktop();

    let internal = signal(props.default_value.get());
    let focused = signal(false);
    let outer_focused = signal(false);
    let outer_ref = element_ref();
    let input_ref = element_ref();
    let clear_hovered = signal(false);
    let clear_pressed = signal(false);
    let btn_hovered = signal(false);
    let btn_pressed = signal(false);
    let btn_focused = signal(false);

    let label_prop = props.label;
    let desc_prop = props.description;
    let err_prop = props.error_message;
    let value_prop = props.value;
    let placeholder_prop = props.placeholder;
    let btn_label_prop = props.button_label;
    let btn_variant_prop = props.button_variant;
    let size_prop = props.size;
    let disabled_prop = props.is_disabled;
    let btn_disabled_prop = props.is_button_disabled;
    let readonly_prop = props.is_read_only;
    let required_prop = props.is_required;
    let invalid_prop = props.is_invalid;
    let clearable_prop = props.clearable;
    let auto_correct_prop = props.auto_correct;

    let current = move || value_prop.get().unwrap_or_else(|| internal.get());
    let action_disabled = move || disabled_prop.get() || btn_disabled_prop.get();

    let disabled_bg = t.semantic.disabled_bg;
    let active_bg = it.bg;
    let active_inner_shadow = it.inner_shadow;
    let disabled_inner_shadow = it.disabled_inner_shadow;
    let caret_color: Hsla = it.caret.into();
    let selection_color: Hsla = it.selection_bg.into();
    let placeholder_active: Hsla = it.placeholder.into();
    let placeholder_disabled: Hsla = t.semantic.text_disabled.into();
    let clear_hover_bg = it.clear_hover_bg;
    let clear_pressed_bg = it.clear_pressed_bg;
    let border_disabled = t.semantic.border_disabled;
    let border_invalid = it.border_invalid;
    let border_default = it.border;
    let fg_disabled = t.semantic.text_disabled;
    let fg_active = it.fg;
    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let focus_ring = t.semantic.border_focus;
    let transparent = crate::theme::primitive::TRANSPARENT;
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    let t_bevel = t.clone();
    let btn_bevel = move || {
        let state = if action_disabled() {
            BevelState::Disabled
        } else if btn_pressed.get() {
            BevelState::Pressed
        } else if btn_hovered.get() {
            BevelState::Hover
        } else {
            BevelState::Rest
        };
        BevelStyle::for_variant_flat(&t_bevel, btn_variant_prop.get(), state)
    };

    let row_height =
        move || (size_prop.get().scaled_height(desktop, scale) - unit).max(40.0 * scale);

    let inp = nsh_core::element::input()
        .element_ref(&input_ref)
        .flex_1()
        .w_full()
        .h_full()
        .value(move || current().to_string())
        .placeholder(move || placeholder_prop.get().unwrap_or_default().to_string())
        .placeholder_color(move || {
            if disabled_prop.get() {
                placeholder_disabled
            } else {
                placeholder_active
            }
        })
        .caret_color(caret_color)
        .selection_color(selection_color)
        .disabled(move || disabled_prop.get())
        .readonly(move || readonly_prop.get())
        .auto_correct(move || auto_correct_prop.get())
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else if readonly_prop.get() {
                Cursor::Default
            } else {
                Cursor::Text
            }
        })
        .text_color(move || {
            if disabled_prop.get() {
                fg_disabled
            } else {
                fg_active
            }
        })
        .text_size(move || px(size_prop.get().font_size(body_font, sm_font)))
        .optional_label(props.accessibility_label)
        .on_change(move |next: &str| {
            let shared = SharedString::from(next.to_owned());
            internal.set(shared.clone());
            cx.emit(TextFieldWithButtonEvent::Change(shared));
        })
        .on_submit(move |submitted: &str| {
            cx.emit(TextFieldWithButtonEvent::Submit(SharedString::from(
                submitted.to_owned(),
            )));
        })
        .on_key_down(move |ev: &KeyEvent| {
            if ev.key == "Escape" {
                outer_ref.focus();
            }
        });

    let input_box = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .h(move || px(row_height()))
        .pl(px(unit * 7.0))
        .pr(px(unit * 5.0))
        .pt(px(unit * 2.0))
        .gap(px(space_step * 2.0))
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else if readonly_prop.get() {
                Cursor::Default
            } else {
                Cursor::Text
            }
        })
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
                        disabled_inner_shadow
                    } else {
                        active_inner_shadow
                    }
                }),
        )
        .child(inp)
        .child(when(
            move || {
                clearable_prop.get()
                    && !disabled_prop.get()
                    && !readonly_prop.get()
                    && !current().is_empty()
            },
            move || {
                nsh_base::button()
                    .focusable(false)
                    .cursor_pointer()
                    .accessibility_label(SharedString::from("Clear"))
                    .on_mouse_enter(move |_: &MouseEvent| clear_hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| {
                        clear_hovered.set(false);
                        clear_pressed.set(false);
                    })
                    .on_press_down(move |_: &()| clear_pressed.set(true))
                    .on_press_up(move |_: &()| clear_pressed.set(false))
                    .on_press(move |_: &()| {
                        clear_pressed.set(false);
                        let empty = SharedString::from("");
                        internal.set(empty.clone());
                        cx.emit(TextFieldWithButtonEvent::Change(empty));
                    })
                    .child(
                        view()
                            .px(px(unit * 2.0))
                            .py(px(unit))
                            .bg(move || {
                                if clear_pressed.get() {
                                    clear_pressed_bg
                                } else if clear_hovered.get() {
                                    clear_hover_bg
                                } else {
                                    transparent
                                }
                            })
                            .child(text("✕").text_color(text_muted).text_size(px(sm_font))),
                    )
            },
        ));

    // Joined trailing button shares the 2px `#1E1E1F` inner seam border (`ml(-unit)`).
    let b_fg = btn_bevel.clone();
    let b_fill = btn_bevel.clone();
    let b_tl1 = btn_bevel.clone();
    let b_tl2 = btn_bevel.clone();
    let b_br1 = btn_bevel.clone();
    let b_br2 = btn_bevel.clone();
    let b_border = btn_bevel.clone();

    let trailing_button =
        crate::foundation::bind_component_focus(nsh_base::button(), btn_focused, action_disabled)
            .disabled(action_disabled)
            .cursor(move || {
                if action_disabled() {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                }
            })
            .accessibility_label(move || btn_label_prop.get())
            .on_mouse_enter(move |_: &MouseEvent| {
                if !action_disabled() {
                    btn_hovered.set(true);
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                btn_hovered.set(false);
                btn_pressed.set(false);
            })
            .on_press_down(move |_: &()| {
                if !action_disabled() {
                    btn_pressed.set(true);
                }
            })
            .on_press_up(move |_: &()| btn_pressed.set(false))
            .on_press(move |_: &()| {
                btn_pressed.set(false);
                if !action_disabled() {
                    cx.emit(TextFieldWithButtonEvent::Action(current()));
                }
            })
            .child(
                view()
                    .relative()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .h(move || px(row_height()))
                    .ml(px(-unit))
                    .px(move || px(size_prop.get().padding_x(space_step) + unit))
                    .bg(move || b_fill().fill)
                    .border(px(it.border_width))
                    .border_color(move || {
                        if !action_disabled()
                            && crate::foundation::is_focus_ring_visible(btn_focused)
                        {
                            focus_ring
                        } else {
                            b_border().outer_border
                        }
                    })
                    .child(
                        text(move || btn_label_prop.get())
                            .text_color(move || b_fg().foreground)
                            .text_size(move || px(size_prop.get().font_size(body_font, sm_font)))
                            .line_height(px(20.0 * scale)),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .h(px(unit))
                            .pointer_events(PointerEvents::None)
                            .bg(move || b_tl1().highlight_tl),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .left(px(0.0))
                            .w(px(unit))
                            .pointer_events(PointerEvents::None)
                            .bg(move || b_tl2().highlight_tl),
                    )
                    .child(
                        view()
                            .absolute()
                            .bottom(px(0.0))
                            .left(px(0.0))
                            .right(px(0.0))
                            .h(px(unit))
                            .pointer_events(PointerEvents::None)
                            .bg(move || b_br1().highlight_br),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .right(px(0.0))
                            .w(px(unit))
                            .pointer_events(PointerEvents::None)
                            .bg(move || b_br2().highlight_br),
                    ),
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

    let joined_row = crate::foundation::bind_view_focus(
        view()
            .flex_row()
            .items_center()
            .w_full()
            .border(px(unit))
            .border_color(move || {
                if !disabled_prop.get()
                    && (focused.get() || crate::foundation::is_focus_ring_visible(outer_focused))
                {
                    focus_ring
                } else {
                    transparent
                }
            })
            .transition_colors()
            .duration(if reduced { 0.0 } else { DURATION_FOCUS_MS })
            .ease_out()
            .bind_translate_x(&shake_x)
            .child(input_box)
            .child(trailing_button),
        focused,
        move || disabled_prop.get(),
    );

    view()
        .element_ref(&outer_ref)
        .flex_col()
        .w_full()
        .gap(px(space_step))
        .focusable(move || !disabled_prop.get() && !focused.get())
        .on_focus(move |_: &()| {
            if !disabled_prop.get_untracked() && crate::foundation::focus_ring_allowed() {
                outer_focused.set(true);
            }
        })
        .on_blur(move |_: &()| outer_focused.set(false))
        .on_key_down(move |ev: &KeyEvent| {
            if disabled_prop.get_untracked() || focused.get_untracked() {
                return;
            }
            if matches!(ev.key.as_str(), "Enter" | " ") {
                if readonly_prop.get_untracked() {
                    if !action_disabled() {
                        cx.emit(TextFieldWithButtonEvent::Action(current()));
                    }
                } else {
                    outer_focused.set(false);
                    input_ref.focus();
                }
            }
        })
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
        .child(joined_row)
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

/// Terminal (Cells) representation of [`TextFieldWithButton`].
pub fn terminal_text_field_with_button_snapshot(
    value: &str,
    placeholder: &str,
    button_label: &str,
    width: usize,
) -> String {
    let display = if value.is_empty() { placeholder } else { value };
    let mut trimmed: String = display.chars().take(width).collect();
    while trimmed.chars().count() < width {
        trimmed.push('_');
    }
    format!("[ {trimmed} ][ {button_label} ]")
}
