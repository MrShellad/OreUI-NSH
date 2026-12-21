//! `Select`: OreUI semantic option selector (`ore-select`).
//!
//! Cross-platform form mapping (`docs/nsh-ui-development.md` §2 & `gallery/preview.html` §2):
//! - Desktop / GPUI / Web: 5-state 3D Secondary trigger button (`ore-btn secondary ore-select-btn`)
//!   with crisp 5-block pixel chevron + full-width `#313233` (`GRAY_80`) dark dropdown overlay
//!   covering the trigger in-place from `top: 0; inset-inline: 0;` (`overlay()`).
//! - Mobile (iOS / Android): Bottom Sheet option picker over scrim backdrop.
//! - Terminal: Keyboard up/down filterable option list.

use std::rc::Rc;

use nsh_core::{
    Color,
    element::is_desktop,
    geometry::Size as GeoSize,
    prelude::*,
};

use crate::{
    components::menu::MenuListContext,
    foundation::{BevelState, BevelStyle, BoxBorder, Size, ore_bevel_box_reactive, render_box},
    theme::{OreVariant, theme},
};

/// Pure Rust state machine for [`Select`] (supports filtering & keyboard arrow navigation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectState {
    /// Available option labels.
    pub options: Vec<String>,
    /// Currently selected option value.
    pub selected: Option<String>,
    /// Active filter query (used in Terminal filterable list & Combobox).
    pub filter: String,
    /// Highlighted index among filtered results.
    pub highlighted: usize,
    /// Whether the popup/sheet is open.
    pub open: bool,
}

impl SelectState {
    /// Create a new select state machine.
    pub fn new(options: Vec<String>, selected: Option<String>) -> Self {
        Self {
            options,
            selected,
            filter: String::new(),
            highlighted: 0,
            open: false,
        }
    }

    /// Return options matching the current case-insensitive filter.
    pub fn filtered_options(&self) -> Vec<&str> {
        let q = self.filter.to_lowercase();
        self.options
            .iter()
            .filter(|o| q.is_empty() || o.to_lowercase().contains(&q))
            .map(String::as_str)
            .collect()
    }

    /// Move highlight up (`-1`) or down (`+1`) within filtered options.
    pub fn move_highlight(&mut self, delta: isize) {
        let count = self.filtered_options().len();
        if count == 0 {
            self.highlighted = 0;
            return;
        }
        self.highlighted =
            (self.highlighted as isize + delta).rem_euclid(count as isize) as usize;
    }

    /// Confirm the currently highlighted filtered option.
    pub fn confirm(&mut self) -> Option<String> {
        let filtered = self.filtered_options();
        let chosen = filtered.get(self.highlighted).map(|s| (*s).to_owned());
        if let Some(ref val) = chosen {
            self.selected = Some(val.clone());
        }
        self.open = false;
        chosen
    }
}

/// Crisp 5-block pixel-art V-chevron (`12×6pt` at `unit = 2px`), matching
/// `preview.html` `<svg width="12" height="8" viewBox="0 0 12 8">` 1:1.
fn pixel_select_chevron(
    unit: f32,
    flipped: impl Fn() -> bool + Clone + 'static,
    color: impl Fn() -> Color + Clone + 'static,
) -> View {
    const COLS: [(f32, f32, f32); 5] = [
        (0.0, 1.0, 0.0),
        (1.0, 1.0, 1.0),
        (2.0, 2.0, 2.0),
        (4.0, 1.0, 1.0),
        (5.0, 1.0, 0.0),
    ];
    let mut box_view = view()
        .relative()
        .w(px(unit * 6.0))
        .h(px(unit * 3.0))
        .flex_shrink_0();
    for (gx, gw, gy_down) in COLS {
        let f = flipped.clone();
        let c = color.clone();
        box_view = box_view.child(
            view()
                .absolute()
                .left(px(gx * unit))
                .top(move || {
                    let gy = if f() { 2.0 - gy_down } else { gy_down };
                    px(gy * unit)
                })
                .w(px(gw * unit))
                .h(px(unit))
                .bg(c),
        );
    }
    box_view
}

/// Props for [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// Controlled selected value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled initial selected value.
    pub default_value: Prop<Option<SharedString>>,
    /// Placeholder text when nothing is selected.
    pub placeholder: Prop<Option<SharedString>>,
    /// Control size (`sm` | `md` | `lg` | `xl`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables opening and selection.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Controlled open state (`None` = uncontrolled).
    pub open: Prop<Option<bool>>,
    /// Uncontrolled initial open state.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Accessible label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Option items (`MenuItem`) rendered when open (lazily instantiated per opening).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Select`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// Emitted when the selected option changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted when open state toggles.
    #[args(open)]
    OpenChange(bool),
}

/// OreUI semantic Select control (`ore-select-btn` + `ore-dropdown-list`):
/// - Closed: 5-state 3D Secondary beveled button with pixel-art chevron.
/// - Open (Desktop): Full-width `#313233` dark dropdown panel covering the trigger in-place
///   (`top: 0; inset-inline: 0;`) with `2px` `#1e1e1f` outer border and `2px` inner padding.
/// - Open (Mobile): Bottom Sheet picker over scrim backdrop.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let ot = t.component.overlay;
    let desktop = is_desktop();
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let internal_open = signal(props.default_open.get());
    let internal_val = signal(props.default_value.get());
    let open_prop = props.open;
    let value_prop = props.value;
    let placeholder_prop = props.placeholder;
    let is_disabled = props.is_disabled;
    let size_prop = props.size;
    let a11y_label = props.accessibility_label;
    let items = props.children;

    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);
    let hovered_item = signal(None::<SharedString>);
    let trigger_ref = element_ref();
    let trigger_size = signal(None::<GeoSize<Points>>);
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    let is_open = move || open_prop.get().unwrap_or_else(|| internal_open.get());
    let current_val = move || value_prop.get().or_else(|| internal_val.get());

    let set_open = move |next: bool| {
        if !next {
            hovered_item.set(None);
        }
        internal_open.set(next);
        cx.emit(SelectEvent::OpenChange(next));
    };

    provide_context(MenuListContext {
        selected_value: Rc::new(current_val),
        hovered_value: hovered_item,
        item_min_height: Rc::new(move || {
            if desktop {
                // `trigger_size.height` includes the flush `2u` (`1u` top + `1u` bottom) outer focus ring,
                // so `visible_h = trigger_h - 2u`. Subtracting the dropdown panel's `2u` top + `2u` bottom
                // border+padding (`4u`) makes each `MenuItem` row match the trigger's inner face height 1:1
                // (`visible_h - 4u` = `trigger_h - 6u`).
                Some(
                    trigger_size
                        .get()
                        .map(|s| (s.height.0 - unit * 6.0).max(unit * 18.0))
                        .unwrap_or_else(|| {
                            (size_prop.get().scaled_height(true, scale) - unit * 4.0)
                                .max(unit * 18.0)
                        }),
                )
            } else {
                Some(size_prop.get().scaled_height(false, scale))
            }
        }),
        item_padding_x: Rc::new(move || {
            if desktop {
                // Panel border (1u) + panel padding (1u) + item border (1u) + item px (5u) = 8u (16pt),
                // matching closed trigger border (1u) + trigger px (7u) = 8u (16pt) so text & icon X align 1:1.
                Some(unit * 5.0)
            } else {
                None
            }
        }),
        item_font_size: Rc::new(move || Some(size_prop.get().font_size(body_font, sm_font))),
        on_select: Rc::new(move |val: SharedString| {
            internal_val.set(Some(val.clone()));
            cx.emit(SelectEvent::Change(val));
            set_open(false);
        }),
    });

    let s_rest = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Rest);
    let s_hover = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Hover);
    let s_press = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Pressed);
    let s_disabled = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Disabled);

    let active_bevel = move || {
        if is_disabled.get() {
            s_disabled
        } else if pressed.get() {
            s_press
        } else if hovered.get() {
            s_hover
        } else {
            s_rest
        }
    };
    let is_focused = move || !is_disabled.get() && focused.get();
    let focus_ring_color = t.semantic.border_focus;

    let build_trigger = move || {
        let content = view()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .px(px(unit * 7.0))
            .py(move || px(size_prop.get().padding_y(space_step) + unit))
            .gap(px(space_step * 2.0))
            .child(
                text(move || {
                    current_val()
                        .or_else(|| placeholder_prop.get())
                        .unwrap_or_else(|| SharedString::from("Select..."))
                })
                .text_color(move || active_bevel().foreground)
                .text_size(move || px(size_prop.get().font_size(body_font, sm_font))),
            )
            .child(pixel_select_chevron(
                unit,
                is_open,
                move || active_bevel().foreground,
            ));

        let mut btn = nsh_base::button()
            .w_full()
            .disabled(move || is_disabled.get())
            .cursor(move || {
                if is_disabled.get() {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                }
            })
            .expanded(move || Some(is_open()))
            .has_popup(true)
            .on_mouse_enter(move |_: &MouseEvent| {
                if !is_disabled.get() {
                    hovered.set(true);
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                hovered.set(false);
                pressed.set(false);
            })
            .on_press_down(move |_: &()| {
                if !is_disabled.get() {
                    pressed.set(true);
                }
            })
            .on_press_up(move |_: &()| pressed.set(false))
            .on_press(move |_: &()| {
                pressed.set(false);
                if !is_disabled.get() {
                    set_open(!is_open());
                }
            });
        if let Some(lbl) = a11y_label.get() {
            btn = btn.accessibility_label(lbl);
        }
        btn.child(
            view()
                .flex_col()
                .w_full()
                .min_h(move || px(size_prop.get().scaled_height(desktop, scale)))
                .on_focus(move |_: &()| {
                    if !is_disabled.get() {
                        focused.set(true);
                    }
                })
                .on_blur(move |_: &()| focused.set(false))
                .child(ore_bevel_box_reactive(
                    active_bevel,
                    is_focused,
                    focus_ring_color,
                    unit,
                    content,
                )),
        )
    };

    if desktop {
        return view()
            .flex_col()
            .w_full()
            .element_ref(&trigger_ref)
            .on_layout(move |bounds: &Bounds<Points>| {
                trigger_size.set(Some(bounds.size));
            })
            .child(build_trigger())
            .child(when(is_open, move || {
                overlay()
                    .anchor(&trigger_ref)
                    .placement(Placement::Bottom)
                    // Center horizontally on `trigger_ref` while subtracting the `2u` (`1u` left + `1u` right)
                    // flush outer focus ring so the dropdown's outer `#1e1e1f` border aligns 100% flush
                    // with the trigger's visible `#1e1e1f` border in both LTR and RTL.
                    .align(Align::Center)
                    .offset(move || {
                        px(-trigger_size
                            .get()
                            .map(|s| (s.height.0 - unit).max(0.0))
                            .unwrap_or(0.0))
                    })
                    .margin(px(unit * 2.0))
                    .on_press_outside(move |_: &Point<Points>| set_open(false))
                    .on_cancel(move |_: &()| set_open(false))
                    .child(
                        view()
                            .flex_col()
                            .w(move || {
                                trigger_size
                                    .get()
                                    .map(|s| Length::from(px((s.width.0 - unit * 2.0).max(0.0))))
                                    .unwrap_or_else(|| Length::from(px(220.0 * scale)))
                            })
                            .bg(ot.menu_bg)
                            .border(px(it.border_width))
                            .border_color(ot.panel_border)
                            .p(px(unit))
                            .optional_label(a11y_label)
                            .child(items),
                    )
            }))
            .into_element();
    }

    // Mobile: Bottom Sheet picker over scrim backdrop.
    view()
        .flex_col()
        .w_full()
        .child(build_trigger())
        .child(when(is_open, move || {
            nsh_base::dialog()
                .close_on_escape(true)
                .close_on_backdrop_press(true)
                .on_cancel(move |_: &()| set_open(false))
                .on_close(move |_: &()| set_open(false))
                .child(
                    view()
                        .flex_col()
                        .justify_end()
                        .w_full()
                        .h_full()
                        .bg(ot.scrim)
                        .on_press(move |_: &()| set_open(false))
                        .child(
                            view()
                                .flex_col()
                                .w_full()
                                .bg(ot.menu_bg)
                                .border_t(px(it.border_width))
                                .border_color(ot.panel_border)
                                .p(px(space_step * 3.0))
                                .pb(px(space_step * 5.0))
                                .gap(px(unit))
                                .optional_label(a11y_label)
                                .on_press(move |_: &()| {})
                                .child(items),
                        ),
                )
        }))
        .into_element()
}

/// Terminal (Cells) representation of [`Select`] as a keyboard-filterable list.
pub fn terminal_select_snapshot(state: &SelectState, width: usize) -> String {
    let filtered = state.filtered_options();
    let rows: Vec<String> = filtered
        .iter()
        .enumerate()
        .map(|(i, opt)| {
            let mark = if state.selected.as_deref() == Some(*opt) {
                "✓"
            } else {
                " "
            };
            if i == state.highlighted {
                format!(">{mark} {opt}")
            } else {
                format!(" {mark} {opt}")
            }
        })
        .collect();
    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
    let title = if state.filter.is_empty() {
        None
    } else {
        Some(state.filter.as_str())
    };
    render_box(title, &refs, BoxBorder::Single, width)
}
