//! `TextField`: OreUI sunken single-line text input (`ore-textfield`).
//!
//! Strictly obeys `docs/nsh-ui-development.md` §1.2: delegates text selection,
//! caret, IME composition, and system clipboard menus entirely to `nsh_core`'s
//! native `input()` backend.
//!
//! Standardized features:
//! - 100% reactive `is_disabled`, `is_invalid`, `error_message`, `label`, `description`,
//!   `placeholder`, `is_read_only`, `is_required`, `is_password`, `max_length`, and `clearable`.
//! - Emits `Submit` on `Enter` / return key.
//! - Outer `2px` white Bedrock Focus Ring (`2px` gap) and `ui_scale` scaling.

use std::cell::Cell;

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{
        Size,
        motion::{DURATION_FOCUS_MS, play_error_shake},
    },
    theme::theme,
};

/// Props for [`TextField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    /// Visible label rendered above the text field (`ore-textfield-label`).
    pub label: Prop<Option<SharedString>>,
    /// Helper description rendered below the control.
    pub description: Prop<Option<SharedString>>,
    /// Validation error message rendered in red below the control when invalid.
    pub error_message: Prop<Option<SharedString>>,
    /// Controlled text value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled initial value.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Control size (`sm` | `md` | `lg`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables editing and dims the field.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Makes the text selectable & copyable without allowing edits.
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// Marks the field as required (`*` indicator beside label).
    #[prop(default)]
    pub is_required: Prop<bool>,
    /// Masks characters as a password input.
    #[prop(default)]
    pub is_password: Prop<bool>,
    /// Marks the input as invalid (applies OreUI danger border & reactive error message).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Optional maximum character count (`Unicode` scalar values).
    pub max_length: Prop<Option<u32>>,
    /// Shows an inline `✕` clear button when non-empty and editable.
    #[prop(default)]
    pub clearable: Prop<bool>,
    /// Enables platform spell-check / auto-correction (`nsh 0.11` default `true`; auto-disabled when `is_password` is `true`).
    #[prop(default = true)]
    pub auto_correct: Prop<bool>,
    /// Optional leading slot (e.g. search icon).
    pub prefix: Prop<Option<Slot>>,
    /// Optional trailing slot (e.g. action badge).
    pub suffix: Prop<Option<Slot>>,
    /// Accessibility label for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`TextField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextFieldEvent {
    /// Emitted when text value changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted on Enter / return key submit.
    #[args(value)]
    Submit(SharedString),
}

/// OreUI sunken single-line text field with full reactive validation and standard form props.
#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<TextFieldEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let internal = signal(props.default_value.get());
    let focused = signal(false);
    let outer_focused = signal(false);
    let outer_ref = element_ref();
    let input_ref = element_ref();

    let disabled_prop = props.is_disabled;
    let readonly_prop = props.is_read_only;
    let required_prop = props.is_required;
    let password_prop = props.is_password;
    let invalid_prop = props.is_invalid;
    let max_len_prop = props.max_length;
    let clearable_prop = props.clearable;
    let auto_correct_prop = props.auto_correct;
    let label_prop = props.label;
    let desc_prop = props.description;
    let err_prop = props.error_message;
    let placeholder_prop = props.placeholder;
    let size_prop = props.size;
    let value_prop = props.value;

    let current = move || value_prop.get().unwrap_or_else(|| internal.get());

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

    let desktop = is_desktop();
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let reduced = t.signals.reduced_motion;
    let space_step = t.semantic.space_step;
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    // Official Bedrock 1.27 validation error shake (`200ms`: 0 -> +4pt -> -4pt -> 0).
    let shake_x = animated_value(0.0);
    let prev_invalid = Cell::new(invalid_prop.get());
    effect(move || {
        let inv = invalid_prop.get();
        if inv && !prev_invalid.get() {
            play_error_shake(&shake_x, 4.0 * scale, reduced);
        }
        prev_invalid.set(inv);
    });

    let clear_hovered = signal(false);
    let clear_pressed = signal(false);

    let mut inp = nsh_core::element::input()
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
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else if readonly_prop.get() {
                Cursor::Default
            } else {
                Cursor::Text
            }
        })
        .masked(move || password_prop.get())
        .auto_correct(move || !password_prop.get() && auto_correct_prop.get())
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
            cx.emit(TextFieldEvent::Change(shared));
        })
        .on_submit(move |submitted: &str| {
            cx.emit(TextFieldEvent::Submit(SharedString::from(
                submitted.to_owned(),
            )));
        })
        .on_key_down(move |ev: &KeyEvent| {
            if ev.key == "Escape" {
                outer_ref.focus();
            }
        });

    if let Some(max_len) = max_len_prop.get() {
        inp = inp.max_length(max_len);
    }

    // Official Bedrock 1.27 `baseTextField` recessed anatomy:
    // 2px `#1E1E1F` outer border + 4px `#242425` recessed top inner shadow + `#313233` fill.
    let control_box = view()
        .relative()
        .flex_row()
        .items_center()
        .w_full()
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else if readonly_prop.get() {
                Cursor::Default
            } else {
                Cursor::Text
            }
        })
        .h(move || px((size_prop.get().scaled_height(desktop, scale) - unit).max(40.0 * scale)))
        .pl(px(unit * 7.0))
        .pr(px(unit * 6.0))
        .pt(px(unit * 2.0))
        .gap(px(space_step * 2.0))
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
        .child(props.prefix.get().map(Slot::element))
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
                        cx.emit(TextFieldEvent::Change(empty));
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
        ))
        .child(props.suffix.get().map(Slot::element));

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
                outer_focused.set(false);
                input_ref.focus();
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
        .child(crate::foundation::bind_view_focus(
            view()
                .flex_col()
                .w_full()
                .border(px(unit))
                .border_color(move || {
                    if !disabled_prop.get()
                        && (focused.get()
                            || crate::foundation::is_focus_ring_visible(outer_focused))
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
                .child(control_box),
            focused,
            move || disabled_prop.get(),
        ))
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

/// Terminal (Cells) representation of [`TextField`].
pub fn terminal_text_field_snapshot(
    value: &str,
    placeholder: &str,
    focused: bool,
    width: usize,
) -> String {
    let display = if value.is_empty() { placeholder } else { value };
    let mut trimmed: String = display.chars().take(width).collect();
    while trimmed.chars().count() < width {
        trimmed.push('_');
    }
    if focused {
        format!("[>{trimmed}<]")
    } else {
        format!("[ {trimmed} ]")
    }
}
