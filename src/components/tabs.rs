//! `Tabs` & `Tab`: Minecraft Bedrock OreUI 3D beveled segmented tab bar (`ore-tab-button`).
//!
//! Features:
//! - Full controlled (`value` + `on_change`) & uncontrolled (`default_value`) parent-child Context.
//! - Native WAI-ARIA TabList roving focus (`Left`/`Right` Arrow Keys with RTL mirroring, `Home`/`End`,
//!   disabled skipping) via `nsh_base::tabs` + `nsh_base::tab`.
//! - Shared `2px` black border seam, directional translucent 3D bevel, Hover darkening,
//!   Pressed feedback, and `ui_scale` scaling.

use std::rc::Rc;

use nsh_core::{element::is_desktop, geometry::Axis, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, Size,
        motion::{DURATION_FOCUS_MS, DURATION_PRESS_MS},
    },
    theme::{OreVariant, theme},
};

/// Layout direction for [`Tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabsOrientation {
    /// Standard horizontal segmented tab bar (Desktop / Steam Deck top bar, default).
    #[default]
    Horizontal,
    /// Compact vertical navigation rail (icon stacked above short label; ideal for mobile landscape).
    Vertical,
}

/// Context shared from [`Tabs`] to descendant [`Tab`] items.
#[derive(Clone)]
struct TabsContext {
    active_value: Rc<dyn Fn() -> SharedString>,
    is_disabled: Rc<dyn Fn() -> bool>,
    size: Size,
    orientation: TabsOrientation,
    on_select: Rc<dyn Fn(SharedString)>,
}

/// Pure Rust keyboard-first state machine for [`Tabs`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabsState {
    /// Ordered tab identifiers.
    pub tabs: Vec<String>,
    /// Active tab identifier.
    pub active: String,
}

impl TabsState {
    /// Create a tabs state machine with the initial active tab.
    pub fn new(tabs: Vec<String>, active: impl Into<String>) -> Self {
        Self {
            tabs,
            active: active.into(),
        }
    }

    /// Move to previous (`-1`) or next (`+1`) tab via Left/Right arrow keys.
    pub fn step(&mut self, delta: isize) -> Option<&str> {
        if self.tabs.is_empty() {
            return None;
        }
        let idx = self
            .tabs
            .iter()
            .position(|t| t == &self.active)
            .unwrap_or(0);
        let next = (idx as isize + delta).rem_euclid(self.tabs.len() as isize) as usize;
        self.active = self.tabs[next].clone();
        Some(self.active.as_str())
    }
}

/// Props for [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// Controlled active tab value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled initial tab value.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Disables all tabs in the bar.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Tab height density aligned to Option B Bedrock 1.27 metrics (`Sm`: 40pt, `Md`: 46pt default matching `Button`/`Select`, `Lg`: 52pt matching `SegmentedControl`).
    #[prop(default = Size::Md)]
    pub size: Prop<Size>,
    /// Layout orientation (`horizontal` [default] | `vertical` stacked rail).
    #[prop(default)]
    pub orientation: Prop<TabsOrientation>,
    /// Accessible label for the tab list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Tab buttons.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// Emitted when active tab changes.
    #[args(value)]
    Change(SharedString),
}

/// OreUI Minecraft Bedrock 3D beveled segmented tab bar container.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let unit = theme().semantic.unit;
    let internal = signal(props.default_value.get());
    let value_prop = props.value;
    let group_disabled = props.is_disabled;
    let tab_size = props.size.get();
    let orientation = props.orientation.get();

    provide_context(TabsContext {
        active_value: Rc::new(move || value_prop.get().unwrap_or_else(|| internal.get())),
        is_disabled: Rc::new(move || group_disabled.get()),
        size: tab_size,
        orientation,
        on_select: Rc::new(move |next: SharedString| {
            internal.set(next.clone());
            cx.emit(TabsEvent::Change(next));
        }),
    });

    let mut bar = match orientation {
        TabsOrientation::Horizontal => nsh_base::tabs()
            .orientation(Axis::Horizontal)
            .flex_row()
            .items_end()
            .w_full()
            .pl(px(unit)),
        TabsOrientation::Vertical => nsh_base::tabs()
            .orientation(Axis::Vertical)
            .flex_col()
            .items_stretch()
            .w_full()
            .pt(px(unit)),
    };
    if let Some(lbl) = props.accessibility_label.get() {
        bar = bar.accessibility_label(lbl);
    }
    bar.child(props.children)
}

/// Props for an individual [`Tab`] trigger.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// Tab value identifier.
    pub value: Prop<SharedString>,
    /// Optional explicit selected state (auto-derived from [`Tabs`] context when omitted).
    pub is_selected: Prop<Option<bool>>,
    /// Disables this tab.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional leading icon slot (e.g. World / Realms / Server pixel icon).
    pub icon: Prop<Option<Slot>>,
    /// Optional item count badge displayed as `(N)` beside the label.
    pub count: Prop<Option<u32>>,
    /// Tab label content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tab`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabEvent {
    /// Emitted when this tab is activated.
    #[args(value)]
    Select(SharedString),
}

/// Individual Minecraft Bedrock OreUI 3D beveled tab button.
#[component]
pub fn Tab(props: TabProps, cx: Scope<TabEvent>) -> impl IntoElement {
    let t = theme();
    let selected_prop = props.is_selected;
    let item_disabled = props.is_disabled;
    let value_prop = props.value;
    let count_prop = props.count;
    let tabs_ctx = use_context::<TabsContext>();
    let tab_size = tabs_ctx.as_ref().map_or(Size::Md, |c| c.size);
    let orientation = tabs_ctx
        .as_ref()
        .map_or(TabsOrientation::Horizontal, |c| c.orientation);
    let is_vertical = orientation == TabsOrientation::Vertical;
    let scale = t.semantic.ui_scale;
    // Option B Bedrock 1.27 tab calibration (aligned 1:1 with `Button`/`Select` visible box height:
    // `Sm`: 40pt + 14pt font, `Md`: 46pt + 14pt font, `Lg`: 52pt + 16pt font).
    // Vertical navigation rail stacks icon + short label inside a comfortable 52pt square/tall cell.
    let base_h = if is_vertical {
        match tab_size {
            Size::Sm => 50.0 * scale,
            Size::Md => 54.0 * scale,
            Size::Lg => 58.0 * scale,
        }
    } else {
        match tab_size {
            Size::Sm => 40.0 * scale,
            Size::Md => 46.0 * scale,
            Size::Lg => 52.0 * scale,
        }
    };
    let h = if is_desktop() {
        base_h
    } else {
        base_h.max(if is_vertical { 48.0 } else { 44.0 })
    };
    let unit = t.semantic.unit;

    let ctx_sel = tabs_ctx.clone();
    let ctx_dis = tabs_ctx.clone();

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

    let hovered = signal(false);
    let pressed = signal(false);
    let focused = signal(false);

    let s_rest = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Rest);
    let s_hover = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Hover);
    let s_selected = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Pressed);
    let s_disabled = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Disabled);

    let d_ab = is_disabled.clone();
    let s_ab = is_selected.clone();
    let active_bevel = Rc::new(move || {
        if d_ab() {
            s_disabled
        } else if s_ab() || pressed.get() {
            s_selected
        } else if hovered.get() {
            s_hover
        } else {
            s_rest
        }
    });

    let font_size = if is_vertical {
        (11.5 * scale).max(11.0)
    } else {
        match tab_size {
            Size::Sm | Size::Md => t.semantic.font_size_sm,
            Size::Lg => t.semantic.font_size_body,
        }
    };
    let line_height = if is_vertical {
        (font_size * 1.2).ceil()
    } else {
        (font_size * 1.4).ceil() + unit
    };
    let pad_x = if is_vertical {
        (t.semantic.space_step * 1.0).max(4.0 * scale)
    } else {
        (t.semantic.space_step * 2.5).max(8.0 * scale)
    };
    let ab_lbl = active_bevel.clone();
    let ab_cnt = active_bevel.clone();
    let label_base = if is_vertical {
        view()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(t.semantic.space_step * 0.75))
            .px(px(pad_x))
    } else {
        view()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(t.semantic.space_step * 1.5))
            .px(px(pad_x))
    };
    let label_row = label_base
        .child(props.icon.get().map(Slot::element))
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let ab = ab_lbl.clone();
                text("")
                    .text_color(move || ab().foreground)
                    .text_size(px(font_size))
                    .line_height(px(line_height))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
        .child(when(
            move || count_prop.get().is_some(),
            move || {
                let ab = ab_cnt.clone();
                text(move || format!("({})", count_prop.get().unwrap_or(0)))
                    .text_color(move || ab().foreground)
                    .text_size(px(font_size))
                    .line_height(px(line_height))
            },
        ));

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
    let s_ind = is_selected.clone();
    let d_ind = is_disabled.clone();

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
        .child(label_row)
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
        )
        .child(when(
            move || s_ind() && !d_ind(),
            move || {
                if is_vertical {
                    view()
                        .absolute()
                        .left(px(0.0))
                        .w(px(unit))
                        .h(px(24.0 * scale))
                        .bg(focus_color)
                } else {
                    view()
                        .absolute()
                        .bottom(px(0.0))
                        // Official Bedrock 1.27 fixed indicator width (`2.4rem` = 24pt * ui_scale).
                        .w(px(24.0 * scale))
                        .h(px(unit))
                        .bg(focus_color)
                }
            },
        ));

    let d_brd = is_disabled.clone();
    let d_brd_lip = is_disabled.clone();
    let s_ty = is_selected.clone();
    let d_ty = is_disabled.clone();
    let rest_ty = s_rest.translate_y;
    let sel_ty = s_selected.translate_y;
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

    let ctx_down = tabs_ctx.clone();
    let activate = move |ctx_opt: &Option<TabsContext>| {
        let v = value_prop.get();
        cx.emit(TabEvent::Select(v.clone()));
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

    let base_tab =
        crate::foundation::bind_component_focus(nsh_base::tab(), focused, move || d_foc());
    let positioned_tab = if is_vertical {
        base_tab.w_full().mt(px(-unit))
    } else {
        base_tab.flex_1().ml(px(-unit))
    };

    positioned_tab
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
                activate_press(&tabs_ctx);
            }
        })
        .child(view().flex_col().w_full().h(px(h)).child(depressed))
}

/// Terminal (Cells) representation of [`Tabs`].
pub fn terminal_tabs_snapshot(tabs: &[&str], active: &str) -> String {
    tabs.iter()
        .map(|tab| {
            if *tab == active {
                format!("[_{tab}_]")
            } else {
                format!("  {tab}  ")
            }
        })
        .collect::<Vec<_>>()
        .join("│")
}
