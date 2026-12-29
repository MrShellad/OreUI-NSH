//! `ToggleGroup`: OreUI 3D beveled segmented toggle buttons (`ore-toggles`).
//!
//! Features:
//! - Full controlled (`value` + `on_change`) & uncontrolled (`default_value`) parent-child Context,
//!   supporting both `Single` and `Multiple` modes and cascading `size` and `is_disabled`.
//! - Native WAI-ARIA toolbar roving focus (`Left`/`Right` Arrow Keys, `Home`/`End`, `Space`/`Enter`)
//!   via `nsh_base::toggle_group` + `nsh_base::toggle`.
//! - 3D directional translucent bevel, shared `2px` border seam, Hover/Pressed/Focus feedback,
//!   and `ui_scale` scaling.

use std::rc::Rc;

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{BevelState, BevelStyle, Size},
    theme::{OreVariant, theme},
};

/// Context shared from [`ToggleGroup`] to descendant [`ToggleItem`]s.
#[derive(Clone)]
struct ToggleGroupContext {
    is_selected: Rc<dyn Fn(&str) -> bool>,
    size: Rc<dyn Fn() -> Size>,
    is_disabled: Rc<dyn Fn() -> bool>,
    on_toggle: Rc<dyn Fn(SharedString)>,
}

/// Selection mode for [`ToggleGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToggleSelectionMode {
    /// Only one item may be active at a time.
    #[default]
    Single,
    /// Multiple items may be active simultaneously.
    Multiple,
}

/// Pure Rust state machine for [`ToggleGroup`] (SSOT for tests and runtime).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToggleGroupState {
    /// Selection mode (single vs multiple).
    pub mode: ToggleSelectionMode,
    /// Currently selected item values.
    pub selected: Vec<String>,
    /// Currently focused index for keyboard roving navigation.
    pub focused_index: usize,
}

impl ToggleGroupState {
    /// Create a new state machine with initial selected values.
    pub fn new(mode: ToggleSelectionMode, initial: Vec<String>) -> Self {
        Self {
            mode,
            selected: initial,
            focused_index: 0,
        }
    }

    /// Toggle `value`, returning `true` if the selection changed.
    pub fn toggle(&mut self, value: &str) -> bool {
        match self.mode {
            ToggleSelectionMode::Single => {
                if self.selected.len() == 1 && self.selected[0] == value {
                    false
                } else {
                    self.selected = vec![value.to_owned()];
                    true
                }
            }
            ToggleSelectionMode::Multiple => {
                if let Some(pos) = self.selected.iter().position(|v| v == value) {
                    self.selected.remove(pos);
                } else {
                    self.selected.push(value.to_owned());
                }
                true
            }
        }
    }

    /// Move keyboard focus with wrapping arrow navigation (`delta = -1 | +1`).
    pub fn move_focus(&mut self, delta: isize, item_count: usize) {
        if item_count == 0 {
            return;
        }
        let next = (self.focused_index as isize + delta).rem_euclid(item_count as isize) as usize;
        self.focused_index = next;
    }

    /// Whether `value` is currently selected.
    pub fn is_selected(&self, value: &str) -> bool {
        self.selected.iter().any(|v| v == value)
    }
}

/// Props for [`ToggleGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleGroupProps {
    /// Selection mode (`single` | `multiple`).
    #[prop(default)]
    pub mode: Prop<ToggleSelectionMode>,
    /// Controlled selected values.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// Uncontrolled initial selected values.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Control size cascaded to items.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables all items in the group.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Accessibility label for the toggle group.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Items inside the toggle group.
    pub children: Prop<Children>,
}

/// Events emitted by [`ToggleGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleGroupEvent {
    /// Emitted when selection changes.
    #[args(value)]
    Change(Vec<SharedString>),
}

/// OreUI segmented toggle group container.
#[component]
pub fn ToggleGroup(props: ToggleGroupProps, cx: Scope<ToggleGroupEvent>) -> impl IntoElement {
    let t = theme();
    let unit = t.semantic.unit;
    let internal = signal(props.default_value.get());
    let value_prop = props.value;
    let mode_prop = props.mode;
    let size_prop = props.size;
    let disabled_prop = props.is_disabled;

    let current_vec = move || value_prop.get().unwrap_or_else(|| internal.get());

    provide_context(ToggleGroupContext {
        is_selected: Rc::new(move |val: &str| current_vec().iter().any(|v| v.as_ref() == val)),
        size: Rc::new(move || size_prop.get()),
        is_disabled: Rc::new(move || disabled_prop.get()),
        on_toggle: Rc::new(move |val: SharedString| {
            let mut list = current_vec();
            match mode_prop.get() {
                ToggleSelectionMode::Single => {
                    if list.len() == 1 && list[0] == val {
                        return;
                    }
                    list = vec![val];
                }
                ToggleSelectionMode::Multiple => {
                    if let Some(pos) = list.iter().position(|v| *v == val) {
                        list.remove(pos);
                    } else {
                        list.push(val);
                    }
                }
            }
            internal.set(list.clone());
            cx.emit(ToggleGroupEvent::Change(list));
        }),
    });

    let mut group = nsh_base::toggle_group()
        .disabled(move || disabled_prop.get())
        .flex_row()
        .items_end()
        .pl(px(unit));
    if let Some(lbl) = props.accessibility_label.get() {
        group = group.accessibility_label(lbl);
    }
    group.child(props.children)
}

/// Props for an individual [`ToggleItem`] inside [`ToggleGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleItemProps {
    /// Unique value identifying this toggle option.
    pub value: Prop<SharedString>,
    /// Optional explicit selected state (auto-derived from [`ToggleGroup`] context when omitted).
    pub is_selected: Prop<Option<bool>>,
    /// Whether this item is disabled.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Item label / content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ToggleItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleItemEvent {
    /// Emitted when toggled.
    #[args(value)]
    Toggle(SharedString),
}

/// Individual OreUI 3D beveled segmented toggle item.
#[component]
pub fn ToggleItem(props: ToggleItemProps, cx: Scope<ToggleItemEvent>) -> impl IntoElement {
    let t = theme();
    let selected_prop = props.is_selected;
    let item_disabled = props.is_disabled;
    let value_prop = props.value;
    let desktop = is_desktop();
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let space_step = t.semantic.space_step;

    let tg_ctx = use_context::<ToggleGroupContext>();
    let ctx_sel = tg_ctx.clone();
    let ctx_dis = tg_ctx.clone();
    let ctx_size = tg_ctx.clone();

    let is_disabled =
        Rc::new(move || item_disabled.get() || ctx_dis.as_ref().is_some_and(|c| (c.is_disabled)()));
    let is_selected = Rc::new(move || {
        if let Some(explicit) = selected_prop.get() {
            explicit
        } else if let Some(ref c) = ctx_sel {
            let v = value_prop.get();
            (c.is_selected)(v.as_ref())
        } else {
            false
        }
    });
    let resolved_size = Rc::new(move || ctx_size.as_ref().map(|c| (c.size)()).unwrap_or(Size::Sm));

    let hovered = signal(false);
    let pressed = signal(false);
    let focused = signal(false);

    let b_rest = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Rest);
    let b_hover = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Hover);
    let b_press = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Pressed);
    let b_selected_rest = BevelStyle::for_variant_flat(&t, OreVariant::Primary, BevelState::Rest);
    let b_selected_hover = BevelStyle::for_variant_flat(&t, OreVariant::Primary, BevelState::Hover);
    let b_selected_press = BevelStyle::for_variant(&t, OreVariant::Primary, BevelState::Pressed);
    let b_disabled = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Disabled);
    let d_ab = is_disabled.clone();
    let s_ab = is_selected.clone();
    let active_bevel = Rc::new(move || {
        if d_ab() {
            b_disabled
        } else if s_ab() {
            if pressed.get() {
                b_selected_press
            } else if hovered.get() {
                b_selected_hover
            } else {
                b_selected_rest
            }
        } else if pressed.get() {
            b_press
        } else if hovered.get() {
            b_hover
        } else {
            b_rest
        }
    });

    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    let focus_color = t.semantic.border_focus;

    let sz_px = resolved_size.clone();
    let sz_py = resolved_size.clone();
    let sz_font = resolved_size.clone();
    let sz_minh = resolved_size;
    let ab_lbl = active_bevel.clone();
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
        .px(move || px(sz_px().padding_x(space_step) + unit))
        .py(move || px(sz_py().padding_y(space_step) * 0.5 + unit))
        .bg(move || ab1().fill)
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let ab = ab_lbl.clone();
                let sz = sz_font.clone();
                text("")
                    .text_color(move || ab().foreground)
                    .text_size(move || px(sz().font_size(body_font, sm_font)))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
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
    let bordered = view()
        .flex_1()
        .flex_col()
        .bg(move || ab10().shadow_lip)
        .border(move || px(ab11().border_width))
        .border_color(move || {
            if !d_brd() && crate::foundation::is_focus_ring_visible(focused) {
                focus_color
            } else {
                ab12().outer_border
            }
        })
        .pb(move || px(ab13().lip_height))
        .child(face);

    let s_ty = is_selected.clone();
    let d_ty = is_disabled.clone();
    let rest_ty = b_rest.translate_y;
    let sel_ty = b_press.translate_y;
    let depressed = view()
        .flex_1()
        .flex_col()
        .pt(move || {
            px(if !d_ty() && (s_ty() || pressed.get()) {
                sel_ty
            } else {
                rest_ty
            })
        })
        .child(bordered);

    let d_z = is_disabled.clone();
    let d_cur = is_disabled.clone();
    let s_z = is_selected.clone();
    let s_prop = is_selected;
    let d_prop = is_disabled.clone();
    let d_enter = is_disabled.clone();
    let d_down = is_disabled.clone();
    let d_chg = is_disabled.clone();
    let d_foc = is_disabled;

    crate::foundation::bind_component_focus(nsh_base::toggle(), focused, move || d_foc())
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
        .pressed(move || s_prop())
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
        .on_press_down(move |_: &()| {
            if !d_down() {
                pressed.set(true);
            }
        })
        .on_press_up(move |_: &()| pressed.set(false))
        .on_change(move |_: &bool| {
            pressed.set(false);
            if !d_chg() {
                let v = value_prop.get();
                cx.emit(ToggleItemEvent::Toggle(v.clone()));
                if let Some(ref c) = tg_ctx {
                    (c.on_toggle)(v);
                }
            }
        })
        .child(
            view()
                .flex_col()
                .min_h(move || px(sz_minh().scaled_height(desktop, scale)))
                .child(depressed),
        )
}

/// Terminal (Cells) representation of a [`ToggleGroup`].
pub fn terminal_toggle_group_snapshot(items: &[&str], selected: &[&str]) -> String {
    items
        .iter()
        .map(|item| {
            if selected.contains(item) {
                format!("[*{item}*]")
            } else {
                format!("[ {item} ]")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
