//! `CodeInput`: Official Minecraft Bedrock 1.27 segmented code / invite-code input (`CodeInput`).
//!
//! Built directly on `nsh_base::otp_input()` for native keyboard handling, IME, clipboard paste,
//! backspace, mobile autofill, and screen-reader semantics, styled with OreUI recessed pixel cells
//! (`#313233` fill, `2px` `#1E1E1F` border, `2px` white focus border, `#6CC349` blinking caret).

use std::cell::Cell;

use nsh_base::OtpInputValidationType;
use nsh_core::prelude::*;

use crate::{foundation::motion::play_error_shake, theme::theme};

/// Allowed character mode for [`CodeInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CodeInputMode {
    /// Digits `0-9` only (default).
    #[default]
    Numeric,
    /// Uppercase ASCII letters & digits (e.g., Realms invite codes).
    Alphanumeric,
}

/// Props for [`CodeInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeInputProps {
    /// Number of code cells (default `6`).
    #[prop(default = 6)]
    pub length: Prop<u32>,
    /// Number of visual groups (e.g. `2` splits 6 cells into `3 + 3`; default `1`).
    #[prop(default = 1)]
    pub groups: Prop<u32>,
    /// Input character filter (`numeric` | `alphanumeric`).
    #[prop(default)]
    pub mode: Prop<CodeInputMode>,
    /// Controlled code value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled initial code value.
    pub default_value: Prop<Option<SharedString>>,
    /// Masks entered characters with bullets (`•`).
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Optional label displayed above the cells.
    pub label: Prop<Option<SharedString>>,
    /// Optional helper description displayed below the cells.
    pub description: Prop<Option<SharedString>>,
    /// Marks the input invalid (red border + error message).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Error message displayed when `is_invalid` is true.
    pub error_message: Prop<Option<SharedString>>,
    /// Disables editing and applies Bedrock 1.27 disabled styling.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Accessible label override (defaults to `label`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`CodeInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeInputEvent {
    /// Emitted when the code string changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted when all `length` cells are filled.
    #[args(value)]
    Complete(SharedString),
}

/// Official Bedrock 1.27 segmented `CodeInput` (Realms invite codes / OTP verification).
#[component]
pub fn CodeInput(props: CodeInputProps, cx: Scope<CodeInputEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let reduced = t.signals.reduced_motion;
    let space_step = t.semantic.space_step;

    let length_prop = props.length;
    let groups_prop = props.groups;
    let mode_prop = props.mode;
    let value_prop = props.value;
    let default_val_prop = props.default_value;
    let masked_prop = props.masked;
    let label_prop = props.label;
    let desc_prop = props.description;
    let invalid_prop = props.is_invalid;
    let err_prop = props.error_message;
    let disabled_prop = props.is_disabled;
    let a11y_prop = props.accessibility_label;

    let cell_w = 44.0_f32 * scale;
    let cell_h = 48.0_f32 * scale;
    let active_bg = it.bg;
    let disabled_bg = t.semantic.disabled_bg;
    let border_default = it.border;
    let border_invalid = it.border_invalid;
    let border_disabled = t.semantic.border_disabled;
    let fg_active = it.fg;
    let fg_disabled = t.semantic.text_disabled;
    let caret_col = it.caret;
    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let body_font = t.semantic.font_size_body;
    let heading_font = t.semantic.font_size_heading;
    let sm_font = t.semantic.font_size_sm;

    let otp = nsh_base::otp_input()
        .length(move || length_prop.get().max(1))
        .groups(move || groups_prop.get().max(1))
        .validation_type(move || match mode_prop.get() {
            CodeInputMode::Numeric => OtpInputValidationType::Numeric,
            CodeInputMode::Alphanumeric => OtpInputValidationType::Alphanumeric,
        })
        .value(move || value_prop.get())
        .default_value(move || default_val_prop.get())
        .masked(move || masked_prop.get())
        .disabled(move || disabled_prop.get())
        .accessibility_label(move || a11y_prop.get().or_else(|| label_prop.get()))
        .flex_row()
        .items_center()
        .gap(px(space_step * 4.0))
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Text
            }
        })
        .group_style(move |s| s.flex_row().items_center().gap(px(space_step * 2.0)))
        .cell_style(move |s| {
            let dis = disabled_prop.get();
            let inv = invalid_prop.get();
            s.w(px(cell_w))
                .h(px(cell_h))
                .flex_row()
                .items_center()
                .justify_center()
                .bg(if dis { disabled_bg } else { active_bg })
                .border(px(unit))
                .border_t(px(unit * 2.0))
                .border_color(if dis {
                    border_disabled
                } else if inv {
                    border_invalid
                } else {
                    border_default
                })
                .text_color(if dis { fg_disabled } else { fg_active })
                .text_size(px(heading_font))
                .font_weight(FontWeight::BOLD)
        })
        .caret_style(move |s| s.w(px(unit)).h(px(20.0 * scale)).bg(caret_col))
        .on_change(move |val: &SharedString| {
            cx.emit(CodeInputEvent::Change(val.clone()));
        })
        .on_complete(move |ev: &nsh_base::OtpInputCompleteEvent| {
            cx.emit(CodeInputEvent::Complete(ev.value.clone()));
        });

    let shake_x = animated_value(0.0);
    let prev_invalid = Cell::new(invalid_prop.get());
    effect(move || {
        let inv = invalid_prop.get();
        if inv && !prev_invalid.get() {
            play_error_shake(&shake_x, 4.0 * scale, reduced);
        }
        prev_invalid.set(inv);
    });

    view()
        .flex_col()
        .gap(px(unit * 2.0))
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
                    .text_size(px(body_font))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(view().bind_translate_x(&shake_x).child(otp))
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

/// Terminal (Cells) representation of [`CodeInput`].
pub fn terminal_code_input_snapshot(value: &str, length: usize) -> String {
    let chars: Vec<char> = value.chars().collect();
    (0..length)
        .map(|i| {
            let ch = chars.get(i).copied().unwrap_or('·');
            format!("[{ch}]")
        })
        .collect::<Vec<_>>()
        .join(" ")
}
