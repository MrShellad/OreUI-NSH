//! `SideMenu` & `SideMenuItem`: Official Minecraft Bedrock 1.27 (`CreateNewWorld` / `EditWorld`)
//! `neutral80` left sidebar navigation panel and seamless beveled menu rows.
//!
//! Geometry & interaction contract extracted directly from Bedrock 1.27 OreUI (`SideMenu` / `LX`):
//! - Container (`neutral80`): `#313233` surface fill, `2px` (`0.2rem`) `#1E1E1F` outer pixel border,
//!   `16px` (`1.6rem`) top & bottom spacing (`hu size=4`), pinned header slot (`16px` horizontal
//!   padding aligned flush with item icons below, zero hard horizontal divider bar).
//! - Independent vertical scrolling with Bedrock 3D scrollbar placed cleanly alongside the panel
//!   so active/hovered menu rows always span 100% of the inner sidebar width without right-side gaps.
//! - `SideMenuItem` (`48px` / `4.8rem` height, `16px` / `1.6rem` horizontal padding, `8px` / `0.8rem`
//!   icon-to-label gap, `16px` / `1.6rem` Regular body typography, **zero divider lines** between
//!   unselected items):
//!   - Default (unselected): `#313233` seamless fill, no top/bottom bevel borders.
//!   - Selected: `#48494A` fill with recessed `2px` bevel (`top: rgba(0,0,0,0.4)`, `bottom: rgba(255,255,255,0.1)`).
//!   - Hovered (unselected): `#48494A` fill with raised `2px` bevel (`top: rgba(255,255,255,0.1)`, `bottom: rgba(0,0,0,0.4)`).
//!   - Pressed: `#242425` fill with deep recessed `2px` bevel (`top: rgba(0,0,0,0.8)`, `bottom: rgba(255,255,255,0.1)`).
//!   - Focused (keyboard / gamepad): flush `2px` `#FFFFFF` focus ring around the full row.

use nsh_core::{
    ScrollbarSetting,
    element::{ScrollEvent, is_desktop},
    prelude::*,
};

use crate::{
    foundation::{BevelState, BevelStyle, BoxBorder, bind_component_focus, render_box},
    theme::{Direction, OreVariant, theme},
};

/// Props for [`SideMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SideMenuProps {
    /// Optional pinned header slot above the menu list (e.g. 16:9 preview artwork + action buttons).
    /// Receives official `16px` top/horizontal padding aligned flush with `SideMenuItem` icons.
    pub header: Prop<Option<Slot>>,
    /// Optional pinned footer slot below the menu list.
    pub footer: Prop<Option<Slot>>,
    /// Whether the list body scrolls independently (default `true`).
    /// Set to `false` for static sidebar panels (e.g. instance summary panel).
    #[prop(default = true)]
    pub scrollable: Prop<bool>,
    /// Removes outer top/left/bottom framing borders for flush edge-to-edge mobile split panes,
    /// keeping only the trailing `2px` divider seam (default `false`).
    #[prop(default)]
    pub flush: Prop<bool>,
    /// Accessible label for the sidebar navigation landmark.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Sidebar menu items (`SideMenuItem`) or custom body content.
    pub children: Prop<Children>,
}

/// Official Bedrock 1.27 `SideMenu` (`neutral80`) sidebar container with pinned header and
/// independent vertical scrolling.
#[component]
pub fn SideMenu(props: SideMenuProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let it = t.component.input;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let rtl = t.signals.direction == Direction::Rtl;
    let scrollable = props.scrollable.get();
    let flush = props.flush.get();
    let desktop = is_desktop();

    let pad_x = if flush || !desktop {
        space_step * 2.5
    } else {
        space_step * 4.0 // 1.6rem = 16px
    };
    let header_gap = space_step * 3.0; // 1.2rem breathing room below header (no hard divider)
    let scroll_ref = element_ref();
    let rail_hovered = signal(false);
    let needs_scroll = signal(false);
    if scrollable && desktop {
        watch_scroll(
            move || scroll_ref.node(),
            move |e: &ScrollEvent| {
                let overflows = (e.content_size.height.0 - e.size.height.0) > 1.0;
                if needs_scroll.get_untracked() != overflows {
                    needs_scroll.set(overflows);
                }
            },
        );
    }

    let header_slot = props.header.get();
    let footer_slot = props.footer.get();
    let has_header = header_slot.is_some();

    let panel_base = view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .h_full()
        .flex_col()
        .overflow_hidden()
        .bg(st.side_menu_bg);
    let mut panel = if flush {
        let p = panel_base.border_color(st.border);
        if rtl {
            p.border_l(px(st.border_width))
        } else {
            p.border_r(px(st.border_width))
        }
    } else {
        panel_base
            .border(px(st.border_width))
            .border_color(st.border)
    };

    if let Some(hdr) = header_slot {
        panel = panel.child(
            view()
                .flex_shrink_0()
                .w_full()
                .flex_col()
                .pt(px(pad_x))
                .px(px(pad_x))
                .pb(px(header_gap))
                .child(hdr.element()),
        );
    }

    if scrollable {
        let top_pad = if has_header { 0.0 } else { pad_x };
        let sv = scroll()
            .element_ref(&scroll_ref)
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .scrollbar(ScrollbarSetting::Hidden)
            .optional_label(props.accessibility_label)
            .child(
                view()
                    .w_full()
                    .flex_col()
                    .pt(px(top_pad))
                    .pb(px(pad_x))
                    .child(props.children),
            );
        panel = panel.child(view().flex_1().min_h(px(0.0)).w_full().flex_col().child(sv));
    } else {
        let top_pad = if has_header { 0.0 } else { pad_x };
        panel = panel.child(
            view()
                .w_full()
                .flex_col()
                .pt(px(top_pad))
                .pb(px(pad_x))
                .optional_label(props.accessibility_label)
                .child(props.children),
        );
    }

    if let Some(ftr) = footer_slot {
        panel = panel.child(
            view()
                .flex_shrink_0()
                .w_full()
                .px(px(pad_x))
                .pb(px(pad_x))
                .child(ftr.element()),
        );
    }

    if !scrollable || !desktop {
        return view()
            .w_full()
            .h_full()
            .min_h(px(0.0))
            .flex_col()
            .child(panel);
    }

    let b_hover = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Hover);
    let rail_w = 12.0 * scale;
    let rail = view()
        .relative()
        .flex_shrink_0()
        .h_full()
        .flex_col()
        .items_center()
        .style_with(move |s| {
            if needs_scroll.get() {
                let s = s
                    .w(px(rail_w))
                    .opacity(1.0)
                    .pointer_events(PointerEvents::Auto);
                if rtl { s.mr(px(unit)) } else { s.ml(px(unit)) }
            } else {
                s.w(px(0.0))
                    .ml(px(0.0))
                    .mr(px(0.0))
                    .opacity(0.0)
                    .overflow_hidden()
                    .pointer_events(PointerEvents::None)
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| rail_hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| rail_hovered.set(false))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(space_step))
                .bg(it.scrollbar_track_bg),
        )
        .child(
            nsh_base::scrollbar()
                .scroll(scroll_ref)
                .mode(nsh_base::ScrollbarMode::Always)
                .min_thumb_length(px(40.0 * scale))
                .thumb_style(move |s| {
                    let fill = if rail_hovered.get() {
                        b_hover.fill
                    } else {
                        it.scrollbar_thumb_bg
                    };
                    s.w_full()
                        .cursor(Cursor::Grab)
                        .bg(fill)
                        .border(px(unit))
                        .border_color(it.scrollbar_thumb_border)
                        .border_b(px(unit * 3.0))
                })
                .w_full()
                .h_full(),
        );

    let mut root = view()
        .w_full()
        .h_full()
        .min_h(px(0.0))
        .flex_row()
        .items_stretch();

    if rtl {
        root = root.child(rail).child(panel);
    } else {
        root = root.child(panel).child(rail);
    }

    root
}

/// Props for [`SideMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SideMenuItemProps {
    /// Primary navigation item label (`16px` Regular matching Bedrock `Tu type="body"`).
    pub label: Prop<SharedString>,
    /// Marks this menu item as currently selected (recessed `#48494A` surface with dark-top/light-bottom bevel).
    #[prop(default)]
    pub is_selected: Prop<bool>,
    /// Disables pointer and keyboard interaction.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional leading `24×24` icon slot (`8px` gap to label).
    pub leading: Prop<Option<Slot>>,
    /// Optional subtle trailing metadata slot (e.g. version count).
    pub trailing: Prop<Option<Slot>>,
    /// Accessible label override (defaults to `label`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`SideMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SideMenuItemEvent {
    /// Emitted when the sidebar item is activated via click, Enter, Space, or gamepad A.
    Press,
}

/// Official Bedrock 1.27 `SideMenu.ListItem` (`neutral80` seamless row with directional 2px bevels).
#[component]
pub fn SideMenuItem(props: SideMenuItemProps, cx: Scope<SideMenuItemEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let label_prop = props.label;
    let selected_prop = props.is_selected;
    let disabled_prop = props.is_disabled;
    let a11y_prop = props.accessibility_label;

    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);

    let bg_rest = st.side_menu_bg;
    let bg_active = st.side_menu_item_active_bg;
    let bg_press = st.side_menu_item_press_bg;
    let bevel_light = st.side_menu_bevel_light;
    let bevel_dark = st.side_menu_bevel_dark;
    let bevel_press_dark = st.side_menu_bevel_press_dark;
    let focus_color = t.semantic.border_focus;
    let text_primary = t.semantic.text_primary;
    let text_disabled = t.semantic.text_disabled;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let desktop = is_desktop();
    let body_font = if desktop {
        t.semantic.font_size_body
    } else {
        t.semantic.font_size_sm
    };
    let row_height = if desktop {
        48.0_f32 * scale // Official Bedrock 4.8rem
    } else {
        (40.0_f32 * scale).max(40.0)
    };
    let pad_x = if desktop {
        space_step * 4.0 // Official Bedrock 1.6rem (16px)
    } else {
        space_step * 2.5 // Compact 10px side padding on mobile landscape
    };
    let icon_gap = space_step * 2.0; // Official Bedrock 0.8rem (8px)

    let face = view()
        .relative()
        .w_full()
        .min_h(px(row_height))
        .px(px(pad_x))
        .py(px(space_step * 2.0))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(icon_gap))
        .bg(move || {
            if disabled_prop.get() {
                bg_rest
            } else if pressed.get() {
                bg_press
            } else if selected_prop.get() || hovered.get() {
                bg_active
            } else {
                bg_rest
            }
        })
        // Top 2px directional bevel strip (dark when selected/pressed, light when hovered, none at rest)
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
                    } else if pressed.get() {
                        bevel_press_dark
                    } else if selected_prop.get() {
                        bevel_dark
                    } else if hovered.get() {
                        bevel_light
                    } else {
                        transparent
                    }
                }),
        )
        // Bottom 2px directional bevel strip (light when selected/pressed, dark when hovered, none at rest)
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
                    } else if pressed.get() || selected_prop.get() {
                        bevel_light
                    } else if hovered.get() {
                        bevel_dark
                    } else {
                        transparent
                    }
                }),
        )
        // Flush keyboard / gamepad focus frame
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .border(px(unit))
                .pointer_events(PointerEvents::None)
                .border_color(move || {
                    if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
                        focus_color
                    } else {
                        transparent
                    }
                }),
        )
        // Leading icon + primary body label
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .items_center()
                .gap(px(icon_gap))
                .child(props.leading.get().map(Slot::element))
                .child(
                    text(move || label_prop.get())
                        .flex_1()
                        .min_w(px(0.0))
                        .truncate()
                        .text_size(px(body_font))
                        .line_height(px((body_font * 1.35).ceil()))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(move || {
                            if disabled_prop.get() {
                                text_disabled
                            } else {
                                text_primary
                            }
                        }),
                ),
        )
        .child(
            view()
                .flex_shrink_0()
                .flex_row()
                .items_center()
                .child(props.trailing.get().map(Slot::element)),
        );

    bind_component_focus(nsh_base::button(), focused, move || disabled_prop.get())
        .w_full()
        .z_index(move || {
            if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
                2
            } else {
                0
            }
        })
        .disabled(move || disabled_prop.get())
        .selected(move || selected_prop.get())
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else if selected_prop.get() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .accessibility_label(move || a11y_prop.get().unwrap_or_else(|| label_prop.get()))
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled_prop.get() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_press_down(move |_: &()| {
            if !disabled_prop.get() {
                pressed.set(true);
            }
        })
        .on_press_up(move |_: &()| pressed.set(false))
        .on_press(move |_: &()| {
            pressed.set(false);
            if !disabled_prop.get() {
                cx.emit(SideMenuItemEvent::Press);
            }
        })
        .child(face)
}

/// Terminal (Cells) representation of [`SideMenu`].
pub fn terminal_side_menu_snapshot(items: &[&str], active_index: usize, width: usize) -> String {
    let rows: Vec<String> = items
        .iter()
        .enumerate()
        .map(|(idx, label)| {
            if idx == active_index {
                format!("[> {label}]")
            } else {
                format!("   {label}")
            }
        })
        .collect();
    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
    render_box(None, &refs, BoxBorder::Single, width)
}
