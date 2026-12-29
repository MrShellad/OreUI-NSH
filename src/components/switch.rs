//! `Switch`: OreUI Minecraft Bedrock `I / O` toggle switch (`ore-switch`) built on `nsh-base`'s `Switch`.
//!
//! Full 5-state reactive loop matching Minecraft Bedrock Edition:
//! - **Normal**: Recessed `I`/`O` track + oversized 3D Secondary square thumb.
//! - **Hovered**: Thumb face deepens (`GRAY_40`) for higher specular bevel contrast.
//! - **Focused**: Crisp `2px` white Focus Ring tightly wrapping the entire switch (`0px` gap).
//! - **Pressed**: Thumb face depresses (`GRAY_50`).
//! - **Disabled**: Light-gray flat track + gray border + dimmed `I`/`O` + flat gray thumb.
//! - Supports `ui_scale` (`GUI Scale`), reactive `is_disabled`, and `Direction::Rtl` mirroring.

use std::cell::Cell;

use nsh_core::{TransformKind, element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, MIN_TOUCH_TARGET_PT,
        motion::{DURATION_FOCUS_MS, play_switch_stepped, switch_stepped_keyframes},
        ore_bevel_box_reactive,
    },
    theme::{Direction, OreVariant, theme},
};

/// Props for [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Controlled on/off state.
    pub checked: Prop<Option<bool>>,
    /// Uncontrolled initial on/off state.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Disables user interaction.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Marks the switch as invalid (applies danger border & native `nsh-base 0.11` invalid A11y state).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Optional validation error message rendered below the switch when `is_invalid` is `true`.
    pub error_message: Prop<Option<SharedString>>,
    /// Accessible label when no text children are provided.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional label content beside the switch.
    pub children: Prop<Children>,
}

/// Events emitted by [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// Emitted when toggled.
    #[args(checked)]
    Change(bool),
}

/// OreUI pixel toggle switch with `I` / `O` track indicators, `ui_scale`, and RTL support.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let internal = signal(props.default_checked.get());
    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);

    let checked_prop = props.checked;
    let disabled_prop = props.is_disabled;
    let invalid_prop = props.is_invalid;
    let err_prop = props.error_message;
    let is_on = move || checked_prop.get().unwrap_or_else(|| internal.get());

    let scale = t.semantic.ui_scale;
    let rtl = t.signals.direction == Direction::Rtl;
    let reduced = t.signals.reduced_motion;
    // Official Bedrock 1.27 `BaseSwitch` / `mcPrimitiveSwitch` exact proportions:
    // - Track: `6rem × 2.8rem` (`60 × 28pt`) with `0.2rem` (`2pt`) outer border (`56 × 24pt` inner split 50/50)
    // - Thumb: `3.2rem × 3.2rem` (`32 × 32pt`) square 3D handle, bottom-aligned (protruding `4pt` / `2u` on top)
    // - Travel: `60 - 32 = 28pt` (`2.8rem`), matching `@keyframes` `left: 0rem -> 2.8rem` 1:1.
    let track_w = 60.0_f32 * scale;
    let track_h = 28.0_f32 * scale;
    let thumb_w = 32.0_f32 * scale;
    let thumb_h = 32.0_f32 * scale;
    let unit = t.semantic.unit;
    let ring_pad = unit;
    let travel = track_w - thumb_w;

    // 1:1 Official Bedrock 1.27 Switch pixel-stepped squash-stretch + rebound (`250ms step-start`):
    // 0% start -> 25% horizontal stretch (1.25x) -> 50% hit end -> 75% rebound -2pt -> 100% settle.
    let initial_on = is_on();
    let initial_x = switch_stepped_keyframes(initial_on, travel, unit, rtl)[4].translate_x;
    let thumb_x = animated_value(initial_x);
    let thumb_sx = animated_value(1.0);
    let prev_on = Cell::new(initial_on);
    effect(move || {
        let cur = is_on();
        if cur != prev_on.get() {
            prev_on.set(cur);
            play_switch_stepped(&thumb_x, &thumb_sx, cur, travel, unit, rtl, reduced);
        }
    });
    let slop_y = if is_desktop() {
        0.0
    } else {
        ((MIN_TOUCH_TARGET_PT - thumb_h) * 0.5).max(0.0)
    };

    let disabled_bg = t.semantic.disabled_bg;
    let active_fill = it.active_fill;
    let switch_off_bg = it.switch_off_bg;
    let track_hi_tl = it.track_highlight_overlay;
    let track_hi_br = it.track_highlight_overlay_br;
    let transparent = crate::theme::primitive::TRANSPARENT;
    let border_disabled = t.semantic.border_disabled;
    let border_invalid = it.border_invalid;
    let border_default = it.border;
    let text_disabled = t.semantic.text_disabled;
    let primary_fg = t.semantic.primary.fg;
    let glyph_off_active = it.switch_off_glyph;

    let s_rest = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Rest);
    let s_hover = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Hover);
    let s_press = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Pressed);
    let s_disabled = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Disabled);

    let thumb_bevel = move || {
        let mut b = if disabled_prop.get() {
            s_disabled
        } else if pressed.get() {
            s_press
        } else if hovered.get() {
            s_hover
        } else {
            s_rest
        };
        if !disabled_prop.get() && invalid_prop.get() {
            b.outer_border = border_invalid;
        }
        b
    };
    let is_focused =
        move || !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused);

    // Bottom-aligned: thumb and track share the exact same bottom edge; thumb stands taller on top.
    // Driven on the UI thread by `thumb_x` + `thumb_sx` for 1:1 Bedrock 1.27 stepped rebound.
    // The focus ring wraps the entire `switch_control` frame, so the thumb itself omits an inner ring.
    let thumb = view()
        .absolute()
        .bottom(px(0.0))
        .left(px(0.0))
        .w(px(thumb_w))
        .h(px(thumb_h))
        .pointer_events(PointerEvents::None)
        .bind_translate_x(&thumb_x)
        .bind_transform(TransformKind::ScaleX, &thumb_sx)
        .child(ore_bevel_box_reactive(
            thumb_bevel,
            || false,
            transparent,
            0.0,
            view(),
        ));

    // Official Bedrock 1.27 `I` glyph (`0.2rem × 1.2rem` = `1u × 6u`) centered in exposed ON window.
    let pixel_i = view().w(px(unit)).h(px(unit * 6.0)).bg(move || {
        if disabled_prop.get() {
            text_disabled
        } else {
            primary_fg
        }
    });
    let pixel_i_wrap = if rtl {
        view().ml(px(unit)).child(pixel_i)
    } else {
        view().mr(px(unit)).child(pixel_i)
    };

    // Official Bedrock 1.27 notched-corner pixel `O` glyph (`1.2rem × 1.2rem` = `6u × 6u`,
    // 4 bars inset 1u from corners matching `offImage` octagonal ring).
    let o_col = move || {
        if disabled_prop.get() {
            text_disabled
        } else {
            glyph_off_active
        }
    };
    let pixel_o = view()
        .relative()
        .w(px(unit * 6.0))
        .h(px(unit * 6.0))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(unit))
                .w(px(unit * 4.0))
                .h(px(unit))
                .bg(o_col),
        )
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(unit))
                .w(px(unit * 4.0))
                .h(px(unit))
                .bg(o_col),
        )
        .child(
            view()
                .absolute()
                .top(px(unit))
                .left(px(0.0))
                .w(px(unit))
                .h(px(unit * 4.0))
                .bg(o_col),
        )
        .child(
            view()
                .absolute()
                .top(px(unit))
                .right(px(0.0))
                .w(px(unit))
                .h(px(unit * 4.0))
                .bg(o_col),
        );
    let pixel_o_wrap = if rtl {
        view().mr(px(unit)).child(pixel_o)
    } else {
        view().ml(px(unit)).child(pixel_o)
    };

    // Official Bedrock 1.27 split 50/50 track (`toggleBase` -> `toggleBaseItemOn` + `toggleBaseItemOff`),
    // each half carrying its own role fill (`primary` `#3C8527` vs `neutral50` `#8C8D90`) and
    // 3-sided inner bevel highlight (omitting the inner seam under the thumb).
    let on_side_bevel = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .w(px(unit))
        .pointer_events(PointerEvents::None)
        .bg(move || {
            if disabled_prop.get() {
                transparent
            } else {
                track_hi_tl
            }
        });
    let on_side_bevel = if rtl {
        on_side_bevel.right(px(0.0))
    } else {
        on_side_bevel.left(px(0.0))
    };
    let on_half = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .justify_center()
        .h_full()
        .bg(move || {
            if disabled_prop.get() {
                disabled_bg
            } else {
                active_fill
            }
        })
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hi_tl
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
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hi_br
                    }
                }),
        )
        .child(on_side_bevel)
        .child(pixel_i_wrap);

    let off_side_bevel = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .w(px(unit))
        .pointer_events(PointerEvents::None)
        .bg(move || {
            if disabled_prop.get() {
                transparent
            } else {
                track_hi_br
            }
        });
    let off_side_bevel = if rtl {
        off_side_bevel.left(px(0.0))
    } else {
        off_side_bevel.right(px(0.0))
    };
    let off_half = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .justify_center()
        .h_full()
        .bg(move || {
            if disabled_prop.get() {
                disabled_bg
            } else {
                switch_off_bg
            }
        })
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hi_tl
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
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else {
                        track_hi_br
                    }
                }),
        )
        .child(off_side_bevel)
        .child(pixel_o_wrap);

    let mut track_inner = view().flex_row().w_full().h_full();
    track_inner = if rtl {
        track_inner.child(off_half).child(on_half)
    } else {
        track_inner.child(on_half).child(off_half)
    };

    let track = view()
        .flex_col()
        .w(px(track_w))
        .h(px(track_h))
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
        .transition_colors()
        .duration(DURATION_FOCUS_MS)
        .ease_out()
        .child(track_inner);

    let focus_ring = t.semantic.border_focus;
    let switch_body = view()
        .relative()
        .flex_row()
        .items_end()
        .w(px(track_w))
        .h(px(thumb_h))
        .child(track)
        .child(thumb);

    let switch_control = view()
        .flex_row()
        .items_center()
        .justify_center()
        .w(px(track_w + ring_pad * 2.0))
        .h(px(thumb_h + ring_pad * 2.0))
        .border(px(ring_pad))
        .border_color(move || {
            if is_focused() {
                focus_ring
            } else {
                transparent
            }
        })
        .transition_colors()
        .duration(DURATION_FOCUS_MS)
        .ease_out()
        .child(switch_body);

    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let font_size = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    let mut base =
        crate::foundation::bind_component_focus(nsh_base::switch(), focused, move || {
            disabled_prop.get()
        })
        .checked(is_on)
        .disabled(move || disabled_prop.get())
        .invalid(move || invalid_prop.get())
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .hit_slop(EdgeInsets {
            top: px(slop_y),
            right: px(0.0),
            bottom: px(slop_y),
            left: px(0.0),
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled_prop.get() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_change(move |next: &bool| {
            pressed.set(false);
            if !disabled_prop.get() {
                internal.set(*next);
                cx.emit(SwitchEvent::Change(*next));
            }
        });
    if let Some(lbl) = props.accessibility_label.get() {
        base = base.accessibility_label(lbl);
    }

    base.child(
        view()
            .flex_col()
            .gap(px(t.semantic.space_step))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(t.semantic.space_step * 2.0))
                    .child(switch_control)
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
            .child(when(
                move || invalid_prop.get() && err_prop.get().is_some(),
                move || {
                    text(move || err_prop.get().unwrap_or_default())
                        .text_color(border_invalid)
                        .text_size(px(sm_font))
                        .line_height(px(20.0 * scale))
                },
            )),
    )
}

/// Terminal (Cells) representation of [`Switch`].
pub fn terminal_switch_snapshot(on: bool, label: &str) -> String {
    let badge = if on { "[ON ]" } else { "[OFF]" };
    format!("{badge} {label}")
}
