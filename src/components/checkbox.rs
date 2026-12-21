//! `Checkbox`: OreUI pixel checkbox (`ore-checkbox`) built on `nsh-base`'s `Checkbox`.
//!
//! Full 5-state reactive loop (`Normal / Hovered / Focused / Pressed / Disabled`) with
//! directional translucent 3D bevel, outer `2px` white Focus Ring, `is_invalid` red border,
//! `ui_scale` scaling, and Terminal `[x]`/`[ ]`/`[-]` rendering.

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{BevelState, BevelStyle, MIN_TOUCH_TARGET_PT, ore_bevel_box_reactive},
    theme::{OreVariant, theme},
};

/// Tri-state checkbox value for state-machine & Terminal rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CheckState {
    /// Unchecked (`[ ]`).
    #[default]
    Unchecked,
    /// Checked (`[x]`).
    Checked,
    /// Indeterminate / mixed (`[-]`).
    Indeterminate,
}

impl CheckState {
    /// Next state when toggled by user interaction (indeterminate transitions to checked).
    pub const fn toggle(self) -> Self {
        match self {
            Self::Unchecked | Self::Indeterminate => Self::Checked,
            Self::Checked => Self::Unchecked,
        }
    }

    /// Terminal cell glyph representation.
    pub const fn terminal_glyph(self) -> &'static str {
        match self {
            Self::Unchecked => "[ ]",
            Self::Checked => "[x]",
            Self::Indeterminate => "[-]",
        }
    }
}

/// Props for [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Controlled checked state.
    pub checked: Prop<Option<bool>>,
    /// Uncontrolled initial checked state.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Indeterminate / mixed state (overrides visual checkmark).
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Disables user interaction.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Marks checkbox as invalid.
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Accessible label when no text children are provided.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional label content next to the checkbox box.
    pub children: Prop<Children>,
}

/// Events emitted by [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// Emitted with the new checked boolean when toggled.
    #[args(checked)]
    Change(bool),
}

/// OreUI pixel checkbox component with full 5-state directional bevel and `ui_scale`.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let internal = signal(props.default_checked.get());
    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);

    let checked_prop = props.checked;
    let indet_prop = props.indeterminate;
    let disabled_prop = props.is_disabled;
    let invalid_prop = props.is_invalid;
    let is_checked = move || checked_prop.get().unwrap_or_else(|| internal.get());
    let is_indet = move || indet_prop.get();

    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    // Official Bedrock 1.27 Checkbox: `2.4rem × 2.4rem` (24×24pt) visible box + flush `1u` focus ring.
    let box_outer = 24.0_f32 * scale + unit * 2.0;
    let slop = if is_desktop() {
        0.0
    } else {
        ((MIN_TOUCH_TARGET_PT - box_outer) * 0.5).max(0.0)
    };

    let t_bevel = t.clone();
    let active_bevel = move || {
        let state = if disabled_prop.get() {
            BevelState::Disabled
        } else if pressed.get() {
            BevelState::Pressed
        } else if hovered.get() {
            BevelState::Hover
        } else {
            BevelState::Rest
        };
        let variant = if is_checked() || is_indet() {
            OreVariant::Primary
        } else {
            OreVariant::Neutral
        };
        let mut b = BevelStyle::for_variant(&t_bevel, variant, state);
        if !disabled_prop.get() && !pressed.get() {
            b.lip_height = unit;
        }
        if !disabled_prop.get() && invalid_prop.get() {
            b.outer_border = it.border_invalid;
        }
        b
    };
    let is_focused = move || !disabled_prop.get() && focused.get();

    let check_fg = t.semantic.primary.fg;
    let disabled_fg = t.semantic.text_disabled;
    let sm_font = t.semantic.font_size_sm;
    let glyph = text(move || {
        if is_indet() {
            "−"
        } else if is_checked() {
            "✓"
        } else {
            ""
        }
    })
    .text_color(move || {
        if disabled_prop.get() {
            disabled_fg
        } else {
            check_fg
        }
    })
    .text_size(px(sm_font))
    .font_weight(FontWeight::BOLD);

    let check_box = view()
        .flex_col()
        .w(px(box_outer))
        .h(px(box_outer))
        .child(ore_bevel_box_reactive(
            active_bevel,
            is_focused,
            t.semantic.border_focus,
            unit,
            glyph,
        ));

    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let font_size = t.semantic.font_size_body;

    let mut base = nsh_base::checkbox()
        .checked(is_checked)
        .indeterminate(is_indet)
        .disabled(move || disabled_prop.get())
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .invalid(move || invalid_prop.get())
        .hit_slop(EdgeInsets::all(px(slop)))
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled_prop.get() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_mouse_move(move |e: &MouseEvent| {
            pressed.set(!disabled_prop.get() && e.pressed_button == Some(MouseButton::Left));
        })
        .on_mouse_up(move |_: &MouseEvent| pressed.set(false))
        .on_change(move |next: &bool| {
            pressed.set(false);
            if !disabled_prop.get() {
                internal.set(*next);
                cx.emit(CheckboxEvent::Change(*next));
            }
        });
    if let Some(lbl) = props.accessibility_label.get() {
        base = base.accessibility_label(lbl);
    }

    base.child(
        view()
            .flex_row()
            .items_center()
            .gap(px(t.semantic.space_step * 2.0))
            .on_focus(move |_: &()| {
                if !disabled_prop.get() {
                    focused.set(true);
                }
            })
            .on_blur(move |_: &()| focused.set(false))
            .child(check_box)
                .children_each(props.children, move |child, _| {
                    if child.__is_string() {
                        text("")
                            .text_color(move || {
                                if disabled_prop.get() {
                                    text_muted
                                } else {
                                    text_primary
                                }
                            })
                            .text_size(px(font_size))
                            .child(child)
                            .into_element()
                    } else {
                        child.into_element()
                    }
                }),
        )
}

/// Terminal (Cells) representation of [`Checkbox`].
pub fn terminal_checkbox_snapshot(state: CheckState, label: &str) -> String {
    format!("{} {}", state.terminal_glyph(), label)
}
