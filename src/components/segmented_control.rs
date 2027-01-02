//! `SegmentedControl` & `SegmentedControlItem`: Minecraft Bedrock OreUI segmented control.
//!
//! Features:
//! - Full controlled (`value` + `on_change`) & uncontrolled (`default_value`) parent-child Context,
//!   cascading `size` and `is_disabled` to items automatically.
//! - Native WAI-ARIA roving focus (`Left`/`Right` Arrow Keys with RTL mirroring, `Home`/`End`)
//!   via `nsh_base::tabs` + `nsh_base::tab`.
//! - Shared `2px` black border seam, directional translucent 3D bevel, Hover darkening,
//!   Pressed feedback, Focus highlight, and `ui_scale` scaling.

use std::rc::Rc;

use nsh_core::{element::is_desktop, geometry::Axis, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, Size,
        motion::{DURATION_FOCUS_MS, DURATION_PRESS_MS},
    },
    theme::{OreVariant, theme},
};

/// Context shared from [`SegmentedControl`] to descendant [`SegmentedControlItem`]s.
#[derive(Clone)]
struct SegmentedControlContext {
    active_value: Rc<dyn Fn() -> SharedString>,
    size: Rc<dyn Fn() -> Size>,
    is_disabled: Rc<dyn Fn() -> bool>,
    group_focus: bool,
    on_select: Rc<dyn Fn(SharedString)>,
}

/// Pure Rust keyboard-first state machine for [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedControlState {
    /// Ordered segment option values.
    pub options: Vec<String>,
    /// Currently selected segment value.
    pub selected: String,
}

impl SegmentedControlState {
    /// Create a new segmented control state machine.
    pub fn new(options: Vec<String>, selected: impl Into<String>) -> Self {
        Self {
            options,
            selected: selected.into(),
        }
    }

    /// Move selection left (`-1`) or right (`+1`) via Arrow Keys (wrapping).
    pub fn step(&mut self, delta: isize) -> Option<&str> {
        if self.options.is_empty() {
            return None;
        }
        let idx = self
            .options
            .iter()
            .position(|o| o == &self.selected)
            .unwrap_or(0);
        let next = (idx as isize + delta).rem_euclid(self.options.len() as isize) as usize;
        self.selected = self.options[next].clone();
        Some(self.selected.as_str())
    }
}

/// Props for [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlProps {
    /// Optional section title displayed above the segmented bar.
    pub title: Prop<Option<SharedString>>,
    /// Optional description displayed below the title and above the bar.
    pub description: Prop<Option<SharedString>>,
    /// Optional dynamic description for the currently active segment displayed below the bar.
    pub active_description: Prop<Option<SharedString>>,
    /// Controlled active segment value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled default active segment value.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Control size (`sm` | `md` | `lg`) cascaded to items.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Optional maximum width in points (scaled by `ui_scale`).
    pub max_width: Prop<Option<f32>>,
    /// Disables all segments.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// When `true`, the whole [`SegmentedControl`] bar acts as a single native focus stop with a
    /// `2px` `#FFFFFF` OreUI focus ring (for vertical-list / trigger-driven console navigation)
    /// while individual segments stay mouse/touch clickable without stealing Left/Right focus.
    #[prop(default)]
    pub group_focus: Prop<bool>,
    /// Accessible group label for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`SegmentedControlItem`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedControlEvent {
    /// Emitted when the selected segment changes.
    #[args(value)]
    Change(SharedString),
}

/// Minecraft Bedrock OreUI segmented control container.
#[component]
pub fn SegmentedControl(
    props: SegmentedControlProps,
    cx: Scope<SegmentedControlEvent>,
) -> impl IntoElement {
    let t = theme();
    let internal = signal(props.default_value.get());
    let value_prop = props.value;
    let size_prop = props.size;
    let disabled_prop = props.is_disabled;
    let title_prop = props.title;
    let desc_prop = props.description;
    let active_desc_prop = props.active_description;
    let max_w_prop = props.max_width;
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let group_focus = props.group_focus.get();
    let group_focused = signal(false);

    provide_context(SegmentedControlContext {
        active_value: Rc::new(move || value_prop.get().unwrap_or_else(|| internal.get())),
        size: Rc::new(move || size_prop.get()),
        is_disabled: Rc::new(move || disabled_prop.get()),
        group_focus,
        on_select: Rc::new(move |next: SharedString| {
            internal.set(next.clone());
            cx.emit(SegmentedControlEvent::Change(next));
        }),
    });

    let primary_fg = t.semantic.text_primary;
    let secondary_fg = t.semantic.text_secondary;
    let body_size = t.semantic.font_size_body;
    let sm_size = t.semantic.font_size_sm;
    let focus_color = t.semantic.border_focus;
    let transparent = crate::theme::primitive::TRANSPARENT;
    let reduced = t.signals.reduced_motion;

    let bar_element: AnyElement = if group_focus {
        let mut bar = view().flex_row().items_end().w_full().pl(px(unit));
        if let Some(lbl) = props.accessibility_label.get() {
            bar = bar.label(lbl);
        }
        view()
            .w_full()
            .border(px(unit))
            .border_color(move || {
                if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(group_focused) {
                    focus_color
                } else {
                    transparent
                }
            })
            .transition_colors()
            .duration(if reduced { 0.0 } else { DURATION_FOCUS_MS })
            .ease_out()
            .child(bar.child(props.children))
            .into_element()
    } else {
        let mut bar = nsh_base::tabs()
            .orientation(Axis::Horizontal)
            .flex_row()
            .items_end()
            .w_full()
            .pl(px(unit));
        if let Some(lbl) = props.accessibility_label.get() {
            bar = bar.accessibility_label(lbl);
        }
        bar.child(props.children).into_element()
    };

    let root = if group_focus {
        let handle = element_ref();
        handle.on_focus_in(move || {
            if !disabled_prop.get() && crate::foundation::focus_ring_allowed() {
                group_focused.set(true);
            }
        });
        handle.on_focus_out(move || {
            group_focused.set(false);
        });
        view()
            .element_ref(&handle)
            .focusable(move || !disabled_prop.get())
    } else {
        view()
    };

    root.flex_col()
        .w_full()
        .style_with(move |s| {
            if let Some(mw) = max_w_prop.get() {
                s.max_w(px(mw * scale))
            } else {
                s
            }
        })
        .gap(px(t.semantic.space_step * 2.0))
        .child(when(
            move || title_prop.get().is_some(),
            move || {
                text(move || title_prop.get().unwrap_or_default())
                    .text_color(primary_fg)
                    .text_size(px(body_size))
                    .line_height(px(20.0 * scale))
                    .font_weight(FontWeight::BOLD)
            },
        ))
        .child(when(
            move || desc_prop.get().is_some(),
            move || {
                text(move || desc_prop.get().unwrap_or_default())
                    .text_color(secondary_fg)
                    .text_size(px(sm_size))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(bar_element)
        .child(when(
            move || active_desc_prop.get().is_some(),
            move || {
                text(move || active_desc_prop.get().unwrap_or_default())
                    .text_color(secondary_fg)
                    .text_size(px(sm_size))
                    .line_height(px(20.0 * scale))
            },
        ))
}

/// Props for [`SegmentedControlItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlItemProps {
    /// Unique value identifying this segment.
    pub value: Prop<SharedString>,
    /// Optional explicit selected state (auto-derived from [`SegmentedControl`] context when omitted).
    pub is_selected: Prop<Option<bool>>,
    /// Disables this segment.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional size override (inherits from [`SegmentedControl`] when omitted).
    pub size: Prop<Option<Size>>,
    /// Segment label / content.
    pub children: Prop<Children>,
}

/// Events emitted by [`SegmentedControlItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedControlItemEvent {
    /// Emitted when this segment is activated.
    #[args(value)]
    Select(SharedString),
}

/// Individual segment inside [`SegmentedControl`].
#[component]
pub fn SegmentedControlItem(
    props: SegmentedControlItemProps,
    cx: Scope<SegmentedControlItemEvent>,
) -> impl IntoElement {
    let t = theme();
    let selected_prop = props.is_selected;
    let item_disabled = props.is_disabled;
    let size_override = props.size;
    let value_prop = props.value;
    let desktop = is_desktop();
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let space_step = t.semantic.space_step;

    let seg_ctx = use_context::<SegmentedControlContext>();
    let ctx_sel = seg_ctx.clone();
    let ctx_dis = seg_ctx.clone();
    let ctx_size = seg_ctx.clone();

    let is_disabled =
        Rc::new(move || item_disabled.get() || ctx_dis.as_ref().is_some_and(|c| (c.is_disabled)()));
    let is_selected = Rc::new(move || {
        if let Some(explicit) = selected_prop.get() {
            explicit
        } else if let Some(ref c) = ctx_sel {
            (c.active_value)() == value_prop.get()
        } else {
            false
        }
    });
    let resolved_size = Rc::new(move || {
        size_override
            .get()
            .or_else(|| ctx_size.as_ref().map(|c| (c.size)()))
            .unwrap_or(Size::Md)
    });

    let hovered = signal(false);
    let pressed = signal(false);
    let focused = signal(false);

    let s_rest = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Rest);
    let s_hover = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Hover);
    let s_press = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Pressed);
    let s_selected_rest = BevelStyle::for_variant(&t, OreVariant::Primary, BevelState::Rest);
    let s_selected_hover = BevelStyle::for_variant(&t, OreVariant::Primary, BevelState::Hover);
    let s_selected_press = BevelStyle::for_variant(&t, OreVariant::Primary, BevelState::Pressed);
    let s_disabled = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Disabled);

    let d_ab = is_disabled.clone();
    let s_ab = is_selected.clone();
    let active_bevel = Rc::new(move || {
        if d_ab() {
            s_disabled
        } else if s_ab() {
            if pressed.get() {
                s_selected_press
            } else if hovered.get() {
                s_selected_hover
            } else {
                s_selected_rest
            }
        } else if pressed.get() {
            s_press
        } else if hovered.get() {
            s_hover
        } else {
            s_rest
        }
    });

    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    let sz_px = resolved_size.clone();
    let sz_py = resolved_size.clone();
    let sz_font = resolved_size.clone();
    let sz_lh = resolved_size.clone();
    let sz_minh = resolved_size;
    let ab_lbl = active_bevel.clone();
    let group_focus_mode = seg_ctx.as_ref().is_some_and(|c| c.group_focus);
    // Option B Bedrock 1.27 segmented calibration (~1x font-height vertical padding on each side):
    // - `Sm`: `44pt` outer (in `group_focus` mode, `40pt` inner + `4pt` outer focus ring, flush with `Button`/`Select` `Sm`)
    // - `Md` (default): `52pt` outer (`48pt` depressed), `14pt` font
    // - `Lg`: `60pt` outer (official Bedrock `6.0rem`), `16pt` font
    let label = view()
        .flex_row()
        .items_center()
        .justify_center()
        .w_full()
        .px(move || px(sz_px().padding_x(space_step)))
        .py(move || {
            let py = match sz_py() {
                Size::Sm if group_focus_mode => space_step * 1.25,
                Size::Sm => space_step * 1.75,
                Size::Md if group_focus_mode => space_step * 2.25,
                Size::Md => space_step * 2.75,
                Size::Lg if group_focus_mode => space_step * 3.0,
                Size::Lg => space_step * 3.5,
            };
            px(py)
        })
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let ab = ab_lbl.clone();
                let sz = sz_font.clone();
                let lh = sz_lh.clone();
                let resolve_fs = move |s: Size| match s {
                    Size::Sm | Size::Md => sm_font,
                    Size::Lg => body_font,
                };
                text("")
                    .text_color(move || ab().foreground)
                    .text_size(move || px(resolve_fs(sz())))
                    .line_height(move || {
                        let fs = resolve_fs(lh());
                        px((fs * 1.4).ceil() + unit)
                    })
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        });

    let focus_color = t.semantic.border_focus;
    let ab1 = active_bevel.clone();
    let ab2 = active_bevel.clone();
    let ab3 = active_bevel.clone();
    let ab4 = active_bevel.clone();
    let ab5 = active_bevel.clone();
    let ab6 = active_bevel.clone();
    let ab7 = active_bevel.clone();
    let ab8 = active_bevel.clone();
    let ab9 = active_bevel.clone();
    let ab10 = active_bevel.clone();
    let ab11 = active_bevel.clone();
    let ab12 = active_bevel.clone();
    let ab13 = active_bevel;

    let face = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .justify_center()
        .w_full()
        .bg(move || ab1().fill)
        .transition_colors()
        .duration(DURATION_PRESS_MS)
        .ease_out()
        .child(label)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(move || px(ab2().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || ab3().highlight_tl),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(move || px(ab4().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || ab5().highlight_tl),
        )
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(move || px(ab6().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || ab7().highlight_br),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(move || px(ab8().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || ab9().highlight_br),
        );

    let d_brd = is_disabled.clone();
    let d_brd_lip = is_disabled.clone();
    let s_ty = is_selected.clone();
    let d_ty = is_disabled.clone();
    let rest_ty = s_rest.translate_y;
    let sel_ty = s_press.translate_y;
    let rest_lip = s_rest.lip_height;
    let reduced = t.signals.reduced_motion;

    let lip_base = view()
        .absolute()
        .bottom(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(rest_lip + unit))
        .bg(move || ab10().shadow_lip)
        .border_l(px(unit))
        .border_r(px(unit))
        .border_b(px(unit))
        .border_color(move || {
            if !d_brd_lip() && crate::foundation::is_focus_ring_visible(focused) {
                focus_color
            } else {
                ab12().outer_border
            }
        })
        .pointer_events(PointerEvents::None);

    // No bottom border on `movable_cap`: `face` meets `shadow_lip` seamlessly at rest, and
    // slides down `+rest_lip` onto `lip_base`'s single bottom border when selected/pressed.
    let ab11_l = ab11.clone();
    let ab11_r = ab11.clone();
    let movable_cap = view()
        .relative()
        .flex_1()
        .flex_col()
        .w_full()
        .border_t(move || px(ab11().border_width))
        .border_l(move || px(ab11_l().border_width))
        .border_r(move || px(ab11_r().border_width))
        .border_b(px(0.0))
        .border_color(move || {
            if !d_brd() && crate::foundation::is_focus_ring_visible(focused) {
                focus_color
            } else {
                ab13().outer_border
            }
        })
        .transition_colors()
        .duration(if reduced { 0.0 } else { DURATION_FOCUS_MS })
        .ease_out()
        .mb(px(rest_lip + unit))
        .translate_y(move || {
            px(if !d_ty() && (s_ty() || pressed.get()) {
                sel_ty
            } else {
                rest_ty
            })
        })
        .transition_transform()
        .duration(if reduced { 0.0 } else { DURATION_PRESS_MS })
        .ease_out()
        .child(face);

    let depressed = view()
        .relative()
        .flex_1()
        .flex_col()
        .w_full()
        .child(lip_base)
        .child(movable_cap);

    let ctx_down = seg_ctx.clone();
    let activate = move |ctx_opt: &Option<SegmentedControlContext>| {
        let v = value_prop.get();
        cx.emit(SegmentedControlItemEvent::Select(v.clone()));
        if let Some(c) = ctx_opt {
            (c.on_select)(v);
        }
    };
    let activate_press = activate;

    let d_z = is_disabled.clone();
    let d_cur = is_disabled.clone();
    let s_z = is_selected.clone();
    let d_prop = is_disabled.clone();
    let s_prop = is_selected.clone();
    let d_enter = is_disabled.clone();
    let d_down = is_disabled.clone();
    let s_down = is_selected.clone();
    let d_press = is_disabled.clone();
    let s_press = is_selected;
    let d_foc = is_disabled;

    let content = view()
        .flex_col()
        .w_full()
        .min_h(move || {
            // Option B visible box heights (`Sm = 44pt`, `Md = 52pt`, `Lg = 60pt` official Bedrock 6.0rem).
            // In `group_focus` mode the outer `SegmentedControl` wrapper owns the `2u` (`4pt`)
            // focus ring border, so subtract `2u` here to stay flush with sibling `Button`/`Select`.
            let base = match sz_minh() {
                Size::Sm => 44.0 * scale,
                Size::Md => 52.0 * scale,
                Size::Lg => 60.0 * scale,
            };
            let outer = if desktop {
                base
            } else {
                base.max(crate::foundation::MIN_TOUCH_TARGET_PT)
            };
            let inner = if group_focus_mode {
                (outer - unit * 2.0).max(unit * 16.0)
            } else {
                outer
            };
            px(inner)
        })
        .child(depressed);

    if group_focus_mode {
        let d_up = d_press;
        let s_up = s_down;
        return view()
            .focusable(false)
            .accessible(true)
            .role(AccessibilityRole::Tab)
            .flex_1()
            .ml(px(-unit))
            .cursor(move || {
                if d_cur() {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                }
            })
            .z_index(move || if s_z() { 0 } else { 1 })
            .disabled(move || d_prop())
            .on_mouse_enter(move |_: &MouseEvent| {
                if !d_enter() {
                    hovered.set(true);
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                hovered.set(false);
                pressed.set(false);
            })
            .on_mouse_move(move |e: &MouseEvent| {
                pressed.set(!d_down() && e.pressed_button == Some(MouseButton::Left));
            })
            .on_mouse_up(move |e: &MouseEvent| {
                pressed.set(false);
                if e.button == Some(MouseButton::Left) && !d_up() && !s_up() {
                    activate(&ctx_down);
                }
            })
            .on_press(move |_: &()| {
                pressed.set(false);
                if !s_press() {
                    activate_press(&seg_ctx);
                }
            })
            .child(content)
            .into_element();
    }

    crate::foundation::bind_component_focus(nsh_base::tab(), focused, move || d_foc())
        .flex_1()
        .ml(px(-unit))
        .cursor(move || {
            if d_cur() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .z_index(move || {
            if !d_z() && crate::foundation::is_focus_ring_visible(focused) {
                2
            } else if s_z() {
                0
            } else {
                1
            }
        })
        .disabled(move || d_prop())
        .selected(move || s_prop())
        .on_mouse_enter(move |_: &MouseEvent| {
            if !d_enter() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_mouse_move(move |e: &MouseEvent| {
            pressed.set(!d_down() && e.pressed_button == Some(MouseButton::Left));
        })
        .on_mouse_up(move |e: &MouseEvent| {
            pressed.set(false);
            if e.button == Some(MouseButton::Left) && !d_press() && !s_down() {
                activate(&ctx_down);
            }
        })
        .on_press(move |_: &()| {
            pressed.set(false);
            if !s_press() {
                activate_press(&seg_ctx);
            }
        })
        .child(content)
        .into_element()
}

/// Terminal (Cells) representation of [`SegmentedControl`].
pub fn terminal_segmented_control_snapshot(options: &[&str], selected: &str) -> String {
    options
        .iter()
        .map(|opt| {
            if *opt == selected {
                format!("[*{opt}*]")
            } else {
                format!("[ {opt} ]")
            }
        })
        .collect::<Vec<_>>()
        .join("│")
}
