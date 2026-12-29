//! `RadioGroup` & `Radio`: OreUI 45° diamond radio selection group (`ore-radio-group`, `ore-radio`).
//!
//! Features:
//! - Full controlled (`value` + `on_change`) & uncontrolled (`default_value`) parent-child Context,
//!   cascading `is_disabled` automatically.
//! - Native WAI-ARIA RadioGroup arrow-key roving focus via `nsh_base::radio_group` + `nsh_base::radio`.
//! - Full 5-state reactive loop (`Normal / Hovered / Focused / Pressed / Disabled`) and `ui_scale` scaling.

use std::rc::Rc;

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, MIN_TOUCH_TARGET_PT,
        motion::{DURATION_FOCUS_MS, DURATION_PRESS_MS},
    },
    theme::{OreVariant, theme},
};

/// Context shared from [`RadioGroup`] to descendant [`Radio`] options.
#[derive(Clone)]
struct RadioGroupContext {
    active_value: Rc<dyn Fn() -> Option<SharedString>>,
    is_disabled: Rc<dyn Fn() -> bool>,
    is_invalid: Rc<dyn Fn() -> bool>,
    on_select: Rc<dyn Fn(SharedString)>,
}

/// Pure Rust state machine for [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioGroupState {
    /// Available option values in logical order.
    pub options: Vec<String>,
    /// Currently selected option value.
    pub selected: Option<String>,
}

impl RadioGroupState {
    /// Construct a new radio group state machine.
    pub fn new(options: Vec<String>, selected: Option<String>) -> Self {
        Self { options, selected }
    }

    /// Select next (`+1`) or previous (`-1`) option via Arrow Keys (wrapping).
    pub fn step(&mut self, delta: isize) -> Option<&str> {
        if self.options.is_empty() {
            return None;
        }
        let current_idx = self
            .selected
            .as_deref()
            .and_then(|s| self.options.iter().position(|o| o == s))
            .unwrap_or(0);
        let next_idx =
            (current_idx as isize + delta).rem_euclid(self.options.len() as isize) as usize;
        self.selected = Some(self.options[next_idx].clone());
        self.selected.as_deref()
    }
}

/// Props for [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// Controlled selected value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled default selected value.
    pub default_value: Prop<Option<SharedString>>,
    /// Disables all radio items.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Marks the entire radio group invalid (`nsh-base 0.11` native invalid A11y + danger borders).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Optional validation error message rendered below the radio group when `is_invalid` is `true`.
    pub error_message: Prop<Option<SharedString>>,
    /// Accessibility label for the radio group.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Radio items.
    pub children: Prop<Children>,
}

/// Events emitted by [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// Emitted when selection changes.
    #[args(value)]
    Change(SharedString),
}

/// OreUI radio group container.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let t = theme();
    let internal = signal(props.default_value.get());
    let value_prop = props.value;
    let disabled_prop = props.is_disabled;
    let invalid_prop = props.is_invalid;
    let err_prop = props.error_message;
    let border_invalid = t.component.input.border_invalid;
    let sm_font = t.semantic.font_size_sm;
    let scale = t.semantic.ui_scale;

    provide_context(RadioGroupContext {
        active_value: Rc::new(move || value_prop.get().or_else(|| internal.get())),
        is_disabled: Rc::new(move || disabled_prop.get()),
        is_invalid: Rc::new(move || invalid_prop.get()),
        on_select: Rc::new(move |next: SharedString| {
            internal.set(Some(next.clone()));
            cx.emit(RadioGroupEvent::Change(next));
        }),
    });

    let mut group = nsh_base::radio_group().invalid(move || invalid_prop.get());
    if let Some(label) = props.accessibility_label.get() {
        group = group.accessibility_label(label);
    }

    group.child(
        view()
            .flex_col()
            .gap(px(t.semantic.space_step * 2.0))
            .child(props.children)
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

/// Props for [`Radio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioProps {
    /// Option value represented by this radio button.
    pub value: Prop<SharedString>,
    /// Accent variant when checked (`Primary` green / `Realms` purple / `Neutral` gray).
    #[prop(default = OreVariant::Primary)]
    pub variant: Prop<OreVariant>,
    /// Optional secondary description rendered below the option label (`captionShort`).
    pub description: Prop<Option<SharedString>>,
    /// Optional explicit selected state (auto-derived from [`RadioGroup`] context when omitted).
    pub is_selected: Prop<Option<bool>>,
    /// Disables this specific radio option.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Marks this radio option invalid (auto-inherits from parent [`RadioGroup::is_invalid`]).
    #[prop(default)]
    pub is_invalid: Prop<bool>,
    /// Label content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Radio`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioEvent {
    /// Emitted when this radio option is selected.
    #[args(value)]
    Select(SharedString),
}

/// Individual OreUI 45° diamond radio option with full 5-state reactive feedback and `ui_scale`.
#[component]
pub fn Radio(props: RadioProps, cx: Scope<RadioEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let selected_prop = props.is_selected;
    let item_disabled = props.is_disabled;
    let item_invalid = props.is_invalid;
    let variant_prop = props.variant;
    let desc_prop = props.description;
    let value_prop = props.value;

    let rg_ctx = use_context::<RadioGroupContext>();
    let ctx_sel = rg_ctx.clone();
    let ctx_dis = rg_ctx.clone();
    let ctx_inv = rg_ctx.clone();

    let is_disabled =
        Rc::new(move || item_disabled.get() || ctx_dis.as_ref().is_some_and(|c| (c.is_disabled)()));
    let is_invalid =
        Rc::new(move || item_invalid.get() || ctx_inv.as_ref().is_some_and(|c| (c.is_invalid)()));
    let is_selected = Rc::new(move || {
        if let Some(explicit) = selected_prop.get() {
            explicit
        } else if let Some(ref c) = ctx_sel {
            (c.active_value)().as_ref() == Some(&value_prop.get())
        } else {
            false
        }
    });

    let hovered = signal(false);
    let pressed = signal(false);
    let focused = signal(false);

    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let space_step = t.semantic.space_step;
    let reduced = t.signals.reduced_motion;
    // Official Bedrock 1.27 `RadioBox` (`dbc5182f1ac677f923f3` / `dfa28602ec9f31519fbf`):
    // - Outer 45° diamond square: `2.0rem × 2.0rem` (`20 × 20pt`, diagonal ≈ 28.3pt inside 32pt slot)
    // - Inner checked 2×2 pixel gem: `0.8rem × 0.8rem` (`8 × 8pt` = four `4 × 4pt` shaded facets)
    // - Row min-height: `44pt` desktop / `>= 44pt` mobile, `16pt` (`1.6rem`) gap between diamond & label.
    let dot_side = 20.0_f32 * scale;
    let gem_half = unit * 2.0; // 4pt quadrant -> 8×8pt total 2×2 gem
    let frame_side = 32.0_f32 * scale;
    let row_min_h = if is_desktop() {
        44.0_f32 * scale
    } else {
        (48.0_f32 * scale).max(MIN_TOUCH_TARGET_PT)
    };
    let slop = if is_desktop() {
        0.0
    } else {
        ((MIN_TOUCH_TARGET_PT - row_min_h) * 0.5).max(0.0)
    };

    let t_for_bevel = t.clone();
    let d_fill = is_disabled.clone();
    let s_fill = is_selected.clone();
    let d_tl1 = is_disabled.clone();
    let s_tl1 = is_selected.clone();
    let d_br1 = is_disabled.clone();
    let s_br1 = is_selected.clone();
    let d_brd = is_disabled.clone();
    let d_gem = is_disabled.clone();
    let d_foc_ring = is_disabled.clone();
    let d_base = is_disabled.clone();
    let d_cur = is_disabled.clone();
    let d_ent = is_disabled.clone();
    let d_mov = is_disabled.clone();
    let d_chg = is_disabled.clone();
    let d_foc = is_disabled.clone();
    let d_txt = is_disabled.clone();
    let d_desc = is_disabled;

    let s_gem = is_selected.clone();
    let s_base = is_selected;

    let unchecked_rest = it.radio_unchecked_bg;
    let unchecked_hover = it.radio_unchecked_hover_bg;
    let unchecked_press = it.radio_unchecked_press_bg;
    let radio_dis_bg = it.radio_disabled_bg;
    let inv_brd = is_invalid.clone();
    let inv_base = is_invalid;

    let border_default = it.border;
    let border_invalid = it.border_invalid;
    let border_disabled = t.semantic.border_disabled;
    let focus_ring = t.semantic.border_focus;
    let transparent = crate::theme::primitive::TRANSPARENT;

    // Specular inner bevel overlays matching official `<Xm effect="specular" />`:
    let spec_tl_rest = it.bevel_highlight_br; // WHITE_OPACITY_40 on neutral50
    let spec_br_rest = it.track_highlight_overlay; // WHITE_OPACITY_20 on neutral50
    let spec_tl_hover = it.bevel_highlight_tl; // WHITE_OPACITY_60
    let spec_br_hover = it.bevel_highlight_br; // WHITE_OPACITY_40

    let t_bev_tl = t.clone();
    let t_bev_br = t.clone();

    let diamond_fill = move || {
        if d_fill() {
            radio_dis_bg
        } else if s_fill() {
            let st = if pressed.get() {
                BevelState::Pressed
            } else if hovered.get() {
                BevelState::Hover
            } else {
                BevelState::Rest
            };
            BevelStyle::for_variant(&t_for_bevel, variant_prop.get(), st).fill
        } else if pressed.get() {
            unchecked_press
        } else if hovered.get() {
            unchecked_hover
        } else {
            unchecked_rest
        }
    };

    let diamond_tl = Rc::new(move || {
        if d_tl1() {
            transparent
        } else if s_tl1() {
            let st = if pressed.get() {
                BevelState::Pressed
            } else if hovered.get() {
                BevelState::Hover
            } else {
                BevelState::Rest
            };
            BevelStyle::for_variant(&t_bev_tl, variant_prop.get(), st).highlight_tl
        } else if hovered.get() {
            spec_tl_hover
        } else {
            spec_tl_rest
        }
    });
    let diamond_tl_l = diamond_tl.clone();

    let diamond_br = Rc::new(move || {
        if d_br1() {
            transparent
        } else if s_br1() {
            let st = if pressed.get() {
                BevelState::Pressed
            } else if hovered.get() {
                BevelState::Hover
            } else {
                BevelState::Rest
            };
            BevelStyle::for_variant(&t_bev_br, variant_prop.get(), st).highlight_br
        } else if hovered.get() {
            spec_br_hover
        } else {
            spec_br_rest
        }
    });
    let diamond_br_r = diamond_br.clone();

    let gem_tl = it.radio_gem_tl;
    let gem_mid = it.radio_gem_mid;
    let gem_br = it.radio_gem_br;
    let gem_br_dis = it.radio_gem_br_disabled;

    // Official Bedrock 1.27 `innerBox` (`0.8rem × 0.8rem` = `8 × 8pt`):
    // 2×2 shaded pixel gem (`innerBoxTileLeft` + `innerBoxTileRight`), rotated 45° with outer box.
    let inner_gem = move || {
        let dg = d_gem.clone();
        view()
            .flex_row()
            .w(px(gem_half * 2.0))
            .h(px(gem_half * 2.0))
            .child(
                view()
                    .flex_col()
                    .w(px(gem_half))
                    .h(px(gem_half * 2.0))
                    .child(view().w(px(gem_half)).h(px(gem_half)).bg(gem_tl))
                    .child(view().w(px(gem_half)).h(px(gem_half)).bg(gem_mid)),
            )
            .child(
                view()
                    .flex_col()
                    .w(px(gem_half))
                    .h(px(gem_half * 2.0))
                    .child(view().w(px(gem_half)).h(px(gem_half)).bg(gem_mid))
                    .child(
                        view()
                            .w(px(gem_half))
                            .h(px(gem_half))
                            .bg(move || if dg() { gem_br_dis } else { gem_br }),
                    ),
            )
    };

    let diamond = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .w(px(dot_side))
        .h(px(dot_side))
        .rotate(deg(45.0))
        .bg(diamond_fill)
        .transition_colors()
        .duration(if reduced { 0.0 } else { DURATION_PRESS_MS })
        .ease_out()
        .border(px(it.border_width))
        .border_color(move || {
            if d_brd() {
                border_disabled
            } else if inv_brd() {
                border_invalid
            } else {
                border_default
            }
        })
        // 4-edge specular inner bevel (`<Xm effect="specular" />`)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || diamond_tl()),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || diamond_tl_l()),
        )
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || diamond_br()),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || diamond_br_r()),
        )
        .child(when(move || s_gem(), inner_gem));

    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let text_disabled = t.semantic.text_disabled;
    let font_size = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    let label_col = view()
        .flex_1()
        .flex_col()
        .justify_center()
        .gap(px(unit))
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let d = d_txt.clone();
                text("")
                    .text_color(move || if d() { text_disabled } else { text_primary })
                    .text_size(px(font_size))
                    .line_height(px(20.0 * scale))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
        .child(when(
            move || desc_prop.get().is_some(),
            move || {
                let d = d_desc.clone();
                text(move || desc_prop.get().unwrap_or_default())
                    .text_color(move || if d() { text_disabled } else { text_muted })
                    .text_size(px(sm_font))
                    .line_height(px(18.0 * scale))
            },
        ));

    crate::foundation::bind_component_focus(nsh_base::radio(), focused, move || d_foc())
        .checked(move || s_base())
        .disabled(move || d_base())
        .invalid(move || inv_base())
        .cursor(move || {
            if d_cur() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .hit_slop(EdgeInsets::all(px(slop)))
        .on_mouse_enter(move |_: &MouseEvent| {
            if !d_ent() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_mouse_move(move |e: &MouseEvent| {
            pressed.set(!d_mov() && e.pressed_button == Some(MouseButton::Left));
        })
        .on_mouse_up(move |_: &MouseEvent| pressed.set(false))
        .on_change(move |checked: &bool| {
            pressed.set(false);
            if *checked && !d_chg() {
                let v = value_prop.get();
                cx.emit(RadioEvent::Select(v.clone()));
                if let Some(ref c) = rg_ctx {
                    (c.on_select)(v);
                }
            }
        })
        .child(
            // Official Bedrock 1.27 row-level flush `2px` Focus Ring (`sY.wrapper` + `sY.focused`),
            // keeping the rotated diamond's crisp `#1E1E1F` outer pixel outline intact.
            view()
                .flex_row()
                .items_center()
                .min_h(px(row_min_h))
                .px(px(space_step * 2.0))
                .py(px(space_step))
                .gap(px(space_step * 4.0))
                .border(px(unit))
                .border_color(move || {
                    if !d_foc_ring() && crate::foundation::is_focus_ring_visible(focused) {
                        focus_ring
                    } else {
                        transparent
                    }
                })
                .transition_colors()
                .duration(if reduced { 0.0 } else { DURATION_FOCUS_MS })
                .ease_out()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .w(px(frame_side))
                        .h(px(frame_side))
                        .child(diamond),
                )
                .child(label_col),
        )
}

/// Terminal (Cells) representation of a [`RadioGroup`].
pub fn terminal_radio_group_snapshot(options: &[&str], selected: Option<&str>) -> String {
    options
        .iter()
        .map(|opt| {
            if selected == Some(*opt) {
                format!("(*) {opt}")
            } else {
                format!("( ) {opt}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
