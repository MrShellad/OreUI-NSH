//! `Menu`: OreUI semantic action menu (`ore-dropdown`).
//!
//! Cross-platform form mapping (`docs/nsh-ui-development.md` §2):
//! - Desktop / GPUI / Web: Anchored floating overlay popup (`overlay()`) with
//!   `Esc` and outside-press dismissal (never pushes page flow down).
//! - Mobile (iOS / Android): Bottom Sheet over scrim backdrop.
//! - Terminal: Highlighted list (`╭─╮`).

use std::rc::Rc;

use nsh_core::{Color, element::is_desktop, prelude::*};

use crate::{
    foundation::{BoxBorder, render_box},
    theme::{ColorScheme, theme},
};

/// Shared parent-child context connecting [`Menu`] / [`crate::Select`] to [`MenuItem`].
#[derive(Clone)]
pub(crate) struct MenuListContext {
    /// Returns the currently selected value (for `Select` active pixel checkmark).
    pub selected_value: Rc<dyn Fn() -> Option<SharedString>>,
    /// Tracks the single currently pointer-hovered item value inside the open list.
    pub hovered_value: Signal<Option<SharedString>>,
    /// Optional row height override so `Select`'s `MenuItem` rows match the `Select` trigger height.
    pub item_min_height: Rc<dyn Fn() -> Option<f32>>,
    /// Optional horizontal padding override so `Select` option text aligns X-flush with trigger text.
    pub item_padding_x: Rc<dyn Fn() -> Option<f32>>,
    /// Optional font size override so `Select` options match `Select`'s `size` prop (`sm`/`md`/`lg`).
    pub item_font_size: Rc<dyn Fn() -> Option<f32>>,
    /// Live search query used by searchable `Select` popups to reactively filter `MenuItem`s.
    pub filter_query: Signal<SharedString>,
    /// Called when an item is selected (`Menu` closes; `Select` emits `Change` and closes).
    pub on_select: Rc<dyn Fn(SharedString)>,
}

/// Pure Rust keyboard navigation state machine for [`Menu`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuState {
    /// Whether the menu is currently open.
    pub open: bool,
    /// Menu item identifiers.
    pub items: Vec<String>,
    /// Highlighted item index for Arrow Up/Down navigation.
    pub active_index: usize,
}

impl MenuState {
    /// Create a closed menu state machine.
    pub fn new(items: Vec<String>) -> Self {
        Self {
            open: false,
            items,
            active_index: 0,
        }
    }

    /// Open menu and highlight the first item.
    pub fn open(&mut self) {
        self.open = true;
        self.active_index = 0;
    }

    /// Move highlighted item with Arrow Up (`-1`) / Arrow Down (`+1`).
    pub fn move_active(&mut self, delta: isize) -> Option<&str> {
        if !self.open || self.items.is_empty() {
            return None;
        }
        let len = self.items.len() as isize;
        self.active_index = (self.active_index as isize + delta).rem_euclid(len) as usize;
        self.items.get(self.active_index).map(String::as_str)
    }

    /// Confirm active item (`Enter`/`Space`), closing the menu and returning the selected ID.
    pub fn confirm(&mut self) -> Option<String> {
        if !self.open {
            return None;
        }
        self.open = false;
        self.items.get(self.active_index).cloned()
    }

    /// Dismiss menu (`Esc`).
    pub fn dismiss(&mut self) {
        self.open = false;
    }
}

/// Props for [`Menu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Uncontrolled initial open state.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Whether pressing `Esc` closes the menu.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether clicking outside closes the menu.
    #[prop(default = true)]
    pub close_on_press_outside: Prop<bool>,
    /// Horizontal alignment of the desktop popup relative to its trigger (`start` [default] | `center` | `end`).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Trigger slot that opens the menu.
    pub trigger: Prop<Option<Slot>>,
    /// Accessible label for the menu list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Menu items (lazily instantiated on open so repeated toggles never fail).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Menu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuEvent {
    /// Emitted when open state changes.
    #[args(open)]
    OpenChange(bool),
}

/// OreUI semantic cross-platform Menu (Desktop anchored Popover / Mobile Bottom Sheet).
#[component]
pub fn Menu(props: MenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let st = t.component.surface;
    let internal = signal(props.default_open.get());
    let open_prop = props.open;
    let is_open = move || open_prop.get().unwrap_or_else(|| internal.get());

    let desktop = is_desktop();
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let items = props.children;
    let label = props.accessibility_label;
    let align_prop = props.align;
    let close_esc = props.close_on_escape;
    let close_out = props.close_on_press_outside;

    let hovered_value = signal(None::<SharedString>);
    let set_open = move |next: bool| {
        if !next {
            hovered_value.set(None);
        }
        internal.set(next);
        cx.emit(MenuEvent::OpenChange(next));
    };

    provide_context(MenuListContext {
        selected_value: Rc::new(|| None),
        hovered_value,
        item_min_height: Rc::new(|| None),
        item_padding_x: Rc::new(|| None),
        item_font_size: Rc::new(|| None),
        filter_query: signal(SharedString::from("")),
        on_select: Rc::new(move |_| {
            set_open(false);
        }),
    });

    let anchor_ref = element_ref();
    let trigger_wrapper = view()
        .element_ref(&anchor_ref)
        .on_press(move |_: &()| {
            // In uncontrolled mode (`open` omitted), clicking the trigger wrapper toggles the menu.
            // In controlled mode (`open={...}`), the caller's trigger button owns `onPress`.
            if open_prop.get().is_none() {
                set_open(!internal.get());
            }
        })
        .child(props.trigger.get().map(Slot::element));

    if desktop {
        return view()
            .flex_col()
            .child(trigger_wrapper)
            .child(when(is_open, move || {
                overlay()
                    .anchor_or_trigger(None::<nsh_core::element::ElementTarget>, &anchor_ref)
                    .placement(Placement::Bottom)
                    .align(align_prop.get())
                    .offset(px(unit * 2.0))
                    .on_press_outside(move |_: &Point<Points>| {
                        if close_out.get() {
                            set_open(false);
                        }
                    })
                    .on_cancel(move |_: &()| {
                        if close_esc.get() {
                            set_open(false);
                        }
                    })
                    .child(
                        view()
                            .flex_col()
                            .min_w(px(200.0 * scale))
                            .bg(ot.menu_bg)
                            .border(px(st.border_width))
                            .border_color(ot.panel_border)
                            .p(px(unit))
                            .optional_label(label)
                            .child(items),
                    )
            }))
            .into_element();
    }

    // Mobile: trigger + Bottom Sheet over scrim backdrop.
    view()
        .flex_col()
        .child(trigger_wrapper)
        .child(when(is_open, move || {
            nsh_base::dialog()
                .close_on_escape(move || close_esc.get())
                .close_on_backdrop_press(move || close_out.get())
                .on_cancel(move |_: &()| set_open(false))
                .on_close(move |_: &()| set_open(false))
                .child(
                    view()
                        .flex_col()
                        .justify_end()
                        .w_full()
                        .h_full()
                        .bg(ot.scrim)
                        .on_press(move |_: &()| {
                            if close_out.get() {
                                set_open(false);
                            }
                        })
                        .child(
                            view()
                                .flex_col()
                                .w_full()
                                .bg(ot.menu_bg)
                                .border_t(px(st.border_width))
                                .border_color(ot.panel_border)
                                .p(px(space_step * 3.0))
                                .pb(px(space_step * 5.0))
                                .gap(px(unit))
                                .optional_label(label)
                                .on_press(move |_: &()| {})
                                .child(items),
                        ),
                )
        }))
        .into_element()
}

/// Crisp 7-block pixel-art checkmark (`14×10pt` at `unit = 2px`), matching
/// `preview.html` `.ore-check-icon` (`M12 0h2v2...M0 4h2v2H0z`) 1:1.
fn pixel_check_icon(unit: f32, color: Color) -> View {
    const BLOCKS: [(f32, f32); 7] = [
        (0.0, 2.0),
        (1.0, 3.0),
        (2.0, 4.0),
        (3.0, 3.0),
        (4.0, 2.0),
        (5.0, 1.0),
        (6.0, 0.0),
    ];
    let mut box_view = view()
        .relative()
        .w(px(unit * 7.0))
        .h(px(unit * 5.0))
        .flex_shrink_0();
    for (gx, gy) in BLOCKS {
        box_view = box_view.child(
            view()
                .absolute()
                .left(px(gx * unit))
                .top(px(gy * unit))
                .w(px(unit))
                .h(px(unit))
                .bg(color),
        );
    }
    box_view
}

/// Props for [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuItemProps {
    /// Item identifier emitted on selection.
    pub value: Prop<SharedString>,
    /// Disables this item.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Highlights this item with semantic danger foreground color for destructive actions.
    #[prop(default)]
    pub is_destructive: Prop<bool>,
    /// Explicit active/checked override (auto-derived when inside [`crate::Select`]).
    pub is_active: Prop<Option<bool>>,
    /// Item content.
    pub children: Prop<Children>,
}

/// Events emitted by [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuItemEvent {
    /// Emitted when activated via click or `Enter`/`Space`.
    #[args(value)]
    Select(SharedString),
}

/// Individual OreUI dropdown/menu item matching `katorlys/OreUI` `dropdown.css` & `preview.html`:
/// - Full-width `#313233` (`GRAY_80`) dark row (`min-height: 36px`, `padding: 6px 14px`)
/// - Unchanged `#313233` fill on hover/focus with a crisp `2px` `#6d6e6f` outline border
/// - 7-block pixel-art checkmark (`✓`) shown exclusively on the active/selected item
#[component]
pub fn MenuItem(props: MenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let is_disabled = props.is_disabled;
    let is_destructive = props.is_destructive;
    let active_prop = props.is_active;
    let value_prop = props.value;
    let local_hovered = signal(false);
    let focused = signal(false);

    let list_ctx = use_context::<MenuListContext>();
    let ctx_for_active = list_ctx.clone();
    let is_active = move || {
        if let Some(explicit) = active_prop.get() {
            explicit
        } else if let Some(ref c) = ctx_for_active {
            (c.selected_value)().as_ref() == Some(&value_prop.get())
        } else {
            false
        }
    };

    let ctx_for_hover = list_ctx.clone();
    let is_hovered = move || {
        if is_disabled.get() {
            return false;
        }
        if let Some(ref c) = ctx_for_hover {
            c.hovered_value.get().as_ref() == Some(&value_prop.get())
        } else {
            local_hovered.get()
        }
    };

    let default_font_size = t.semantic.font_size_body;
    let menu_fg = ot.menu_fg;
    let danger_fg = if matches!(t.signals.color_scheme, ColorScheme::Light) {
        t.semantic.status_danger_bg
    } else {
        t.semantic.tag_danger_bg
    };
    let disabled_fg = ot.menu_disabled_fg;
    let focus_border = t.semantic.border_focus;
    let unit = t.semantic.unit;

    let ctx_for_h = list_ctx.clone();
    let row_min_h = move || {
        ctx_for_h
            .as_ref()
            .and_then(|c| (c.item_min_height)())
            .unwrap_or(unit * 18.0)
    };
    let ctx_for_px = list_ctx.clone();
    let row_px = move || {
        ctx_for_px
            .as_ref()
            .and_then(|c| (c.item_padding_x)())
            .unwrap_or(unit * 7.0)
    };
    let ctx_for_fs = list_ctx.clone();
    let row_font_size = move || {
        ctx_for_fs
            .as_ref()
            .and_then(|c| (c.item_font_size)())
            .unwrap_or(default_font_size)
    };

    let is_hovered_bg = is_hovered.clone();
    let is_hovered_bd = is_hovered;
    let is_active_mark = is_active.clone();

    let row = view()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .h(move || px(row_min_h()))
        .px(move || px(row_px()))
        .gap(px(unit * 4.0))
        .bg(move || {
            if is_hovered_bg() {
                ot.item_hover_bg
            } else {
                ot.menu_bg
            }
        })
        .border(px(unit))
        .border_color(move || {
            if !is_disabled.get() && crate::foundation::is_focus_ring_visible(focused) {
                focus_border
            } else if is_hovered_bd() {
                ot.item_hover_border
            } else {
                ot.item_rest_border
            }
        })
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let fs_fn = row_font_size.clone();
                text("")
                    .text_color(move || {
                        if is_disabled.get() {
                            disabled_fg
                        } else if is_destructive.get() {
                            danger_fg
                        } else {
                            menu_fg
                        }
                    })
                    .text_size(move || px(fs_fn()))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
        .child(
            view()
                .w(px(unit * 7.0))
                .h(px(unit * 5.0))
                .flex_shrink_0()
                .child(when(is_active_mark, move || {
                    pixel_check_icon(unit, menu_fg)
                })),
        );

    let ctx_enter = list_ctx.clone();
    let ctx_move = list_ctx.clone();
    let ctx_leave = list_ctx.clone();
    let ctx_filter = list_ctx.clone();

    let is_visible = move || {
        let Some(ref c) = ctx_filter else {
            return true;
        };
        let q = c.filter_query.get();
        let needle = q.trim();
        if needle.is_empty() {
            return true;
        }
        value_prop
            .get()
            .to_lowercase()
            .contains(&needle.to_lowercase())
    };

    crate::foundation::bind_component_focus(nsh_base::button(), focused, move || is_disabled.get())
        .w_full()
        .style_with(move |s| {
            if is_visible() {
                s
            } else {
                s.h(px(0.0))
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .opacity(0.0)
                    .pointer_events(PointerEvents::None)
            }
        })
        .disabled(move || is_disabled.get())
        .cursor(move || {
            if is_disabled.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .selected(is_active)
        .on_mouse_enter(move |_: &MouseEvent| {
            if !is_disabled.get() {
                local_hovered.set(true);
                if let Some(ref c) = ctx_enter {
                    c.hovered_value.set(Some(value_prop.get()));
                }
            }
        })
        .on_mouse_move(move |_: &MouseEvent| {
            if !is_disabled.get() {
                local_hovered.set(true);
                if let Some(ref c) = ctx_move {
                    let v = value_prop.get();
                    if c.hovered_value.get().as_ref() != Some(&v) {
                        c.hovered_value.set(Some(v));
                    }
                }
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            local_hovered.set(false);
            if let Some(ref c) = ctx_leave {
                let v = value_prop.get();
                if c.hovered_value.get().as_ref() == Some(&v) {
                    c.hovered_value.set(None);
                }
            }
        })
        .on_press(move |_: &()| {
            if !is_disabled.get() {
                let v = value_prop.get();
                cx.emit(MenuItemEvent::Select(v.clone()));
                if let Some(ref c) = list_ctx {
                    (c.on_select)(v);
                }
            }
        })
        .child(row)
}

/// Terminal (Cells) representation of [`Menu`] with active highlight marker.
pub fn terminal_menu_snapshot(items: &[&str], active_index: usize, width: usize) -> String {
    let rows: Vec<String> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if i == active_index {
                format!("> {item}")
            } else {
                format!("  {item}")
            }
        })
        .collect();
    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
    render_box(None, &refs, BoxBorder::Rounded, width)
}
