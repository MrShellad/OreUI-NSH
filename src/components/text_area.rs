//! `TextArea`: OreUI sunken multi-line text input (`ore-textarea`).
//!
//! Full feature symmetry with [`crate::TextField`]:
//! - Reactive `label`, `description`, `error_message`, `is_disabled`, `is_read_only`,
//!   `is_required`, `is_invalid`, `max_length`, and `rows`.
//! - Sunken top double-border + outer `2px` white Bedrock Focus Ring (`2px` gap).
//! - Delegates caret, selection, IME composition, and scrolling to the native backend.

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, render_box},
    theme::theme,
};

/// Props for [`TextArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextAreaProps {
    /// Optional visible label rendered above the text area.
    pub label: Prop<Option<SharedString>>,
    /// Optional helper description rendered below the control.
    pub description: Prop<Option<SharedString>>,
    /// Optional validation error message rendered in red when `is_invalid` is true.
    pub error_message: Prop<Option<SharedString>>,
    /// Controlled text value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled initial value.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Minimum visible rows.
    #[prop(default = 3)]
    pub rows: Prop<u32>,
    /// Disables editing and dims the control.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Makes the text selectable & copyable without allowing edits.
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// Marks the field as required (`*` indicator beside label).
    #[prop(default)]
    pub is_required: Prop<bool>,
    /// Marks the field as invalid (red border + reactive `error_message`).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Optional maximum character count (`Unicode` scalar values).
    pub max_length: Prop<Option<u32>>,
    /// Enables platform spell-check / auto-correction (default `true`).
    #[prop(default = true)]
    pub auto_correct: Prop<bool>,
    /// Accessibility label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`TextArea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextAreaEvent {
    /// Emitted when text changes.
    #[args(value)]
    Change(SharedString),
}

/// OreUI sunken multi-line text area with full `TextField` form symmetry.
#[component]
pub fn TextArea(props: TextAreaProps, cx: Scope<TextAreaEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let internal = signal(props.default_value.get());
    let focused = signal(false);
    let outer_focused = signal(false);
    let outer_ref = element_ref();
    let input_ref = element_ref();

    let label_prop = props.label;
    let desc_prop = props.description;
    let err_prop = props.error_message;
    let value_prop = props.value;
    let placeholder_prop = props.placeholder;
    let rows_prop = props.rows;
    let disabled_prop = props.is_disabled;
    let readonly_prop = props.is_read_only;
    let required_prop = props.is_required;
    let invalid_prop = props.is_invalid;
    let max_len_prop = props.max_length;
    let auto_correct_prop = props.auto_correct;

    let current = move || value_prop.get().unwrap_or_else(|| internal.get());

    let disabled_bg = t.semantic.disabled_bg;
    let active_bg = it.bg;
    let active_inner_shadow = it.inner_shadow;
    let disabled_inner_shadow = it.disabled_inner_shadow;
    let caret_color: Hsla = it.caret.into();
    let selection_color: Hsla = it.selection_bg.into();
    let placeholder_active: Hsla = it.placeholder.into();
    let placeholder_disabled: Hsla = t.semantic.text_disabled.into();
    let border_disabled = t.semantic.border_disabled;
    let border_invalid = it.border_invalid;
    let border_default = it.border;
    let fg_disabled = t.semantic.text_disabled;
    let fg_active = it.fg;
    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let focus_ring = t.semantic.border_focus;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let space_step = t.semantic.space_step;
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    let mut inp = nsh_core::element::input()
        .element_ref(&input_ref)
        .multiline(true)
        .flex_1()
        .w_full()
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
        .text_size(px(body_font))
        .optional_label(props.accessibility_label)
        .on_change(move |next: &str| {
            let shared = SharedString::from(next.to_owned());
            internal.set(shared.clone());
            cx.emit(TextAreaEvent::Change(shared));
        })
        .on_key_down(move |ev: &KeyEvent| {
            if ev.key == "Escape" {
                outer_ref.focus();
            }
        });

    if let Some(max_len) = max_len_prop.get() {
        inp = inp.max_length(max_len);
    }

    let control_box = view()
        .relative()
        .flex_col()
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
        .min_h(move || px((rows_prop.get().max(1) as f32) * (body_font * 1.4) + space_step * 4.0))
        .pl(px(unit * 7.0))
        .pr(px(unit * 6.0))
        .pt(px(unit * 6.0))
        .pb(px(unit * 4.0))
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
        .child(inp);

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

/// Terminal (Cells) representation of [`TextArea`].
pub fn terminal_text_area_snapshot(value: &str, width: usize) -> String {
    let lines: Vec<&str> = if value.is_empty() {
        vec![""]
    } else {
        value.lines().collect()
    };
    render_box(None, &lines, BoxBorder::Single, width)
}
