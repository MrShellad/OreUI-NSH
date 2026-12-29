//! `ListItem`: Official Minecraft Bedrock 1.27 interactive list row (`listItemAction` + `listItemAdditionalAction`).
//!
//! Matches `menus-theme` / `menus-atlas` (`WorldListItem`, `PackListItem`, `PlayerListItem`):
//! - Full-width 3D beveled row (`#48494A` rest -> `#58585A` hover -> `#313233` pressed) with
//!   flush `2px` white focus ring, leading thumbnail/icon slot, title + description/metadata,
//!   and optional right-side separated `additional_action` button slot (e.g., "Activate", "Edit").

use nsh_core::{KeyEvent, element::is_desktop, prelude::*};

use crate::{
    foundation::{BoxBorder, MIN_TOUCH_TARGET_PT, render_box},
    theme::theme,
};

/// Props for [`ListItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListItemProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional secondary subtitle or metadata line.
    pub description: Prop<Option<SharedString>>,
    /// Marks the row as currently selected / active.
    #[prop(default)]
    pub is_selected: Prop<bool>,
    /// Fills the selected row with the semantic primary accent ramp and high-contrast foreground
    /// text instead of only showing the thin left accent bar.
    #[prop(default)]
    pub selected_accent: Prop<bool>,
    /// Disables pointer and keyboard interaction.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional leading slot (e.g. `Avatar`, pack icon, world thumbnail).
    pub leading: Prop<Option<Slot>>,
    /// Optional inline trailing slot inside the main row (e.g. `Tag`, chevron, status text).
    pub trailing: Prop<Option<Slot>>,
    /// Optional separated right-hand action slot (`listItemAdditionalAction`, e.g. Activate/Settings button).
    pub additional_action: Prop<Option<Slot>>,
    /// Accessible label override (defaults to `title`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional extra body content rendered below `description`.
    pub children: Prop<Children>,
}

/// Events emitted by [`ListItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListItemEvent {
    /// Emitted when the main row action is activated.
    Press,
}

/// Official Bedrock 1.27 `listItem` interactive row with separated optional `additional_action`.
#[component]
pub fn ListItem(props: ListItemProps, cx: Scope<ListItemEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let desktop = is_desktop();

    let title_prop = props.title;
    let desc_prop = props.description;
    let selected_prop = props.is_selected;
    let selected_accent_prop = props.selected_accent;
    let disabled_prop = props.is_disabled;
    let a11y_prop = props.accessibility_label;

    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);

    let bg_rest = t.semantic.neutral.bg;
    let bg_hover = t.semantic.neutral.bg_hover;
    let bg_press = t.semantic.neutral.bg_pressed;
    let bg_disabled = t.semantic.bg_surface_raised;
    let accent_bg_rest = t.semantic.primary.bg_hover;
    let accent_bg_hover = t.semantic.primary.bg;
    let accent_bg_press = t.semantic.primary.bg_pressed;
    let accent_fg = t.semantic.primary.fg;
    let accent_desc = st.item_accent_desc;
    let accent_stripe = t.semantic.status_success_fg;
    let border_default = t.semantic.border_default;
    let focus_color = t.semantic.border_focus;
    let text_primary = t.semantic.text_primary;
    let text_secondary = t.semantic.text_secondary;
    let text_disabled = t.semantic.text_disabled;
    let primary_accent = t.semantic.primary.bg;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    // Official Bedrock 1.27 `eX.listItem` height (`7.2rem` = 72pt, inner face 68pt + 4pt border),
    // establishing the authentic ~1 : 1.64 proportion against `4.4rem` (44pt) `Accordion` headers.
    let min_h = if desktop {
        68.0_f32 * scale
    } else {
        (68.0_f32 * scale).max(MIN_TOUCH_TARGET_PT)
    };

    let text_col = view()
        .flex_1()
        .flex_col()
        .justify_center()
        .gap(px(space_step))
        .child(
            text(move || title_prop.get())
                .text_color(move || {
                    if disabled_prop.get() {
                        text_disabled
                    } else if selected_prop.get() && selected_accent_prop.get() {
                        accent_fg
                    } else {
                        text_primary
                    }
                })
                .text_size(px(body_font))
                .line_height(px(20.0 * scale)),
        )
        .child(when(
            move || desc_prop.get().is_some(),
            move || {
                text(move || desc_prop.get().unwrap_or_default())
                    .text_color(move || {
                        if disabled_prop.get() {
                            text_disabled
                        } else if selected_prop.get() && selected_accent_prop.get() {
                            accent_desc
                        } else {
                            text_secondary
                        }
                    })
                    .text_size(px(sm_font))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(props.children);

    let main_face = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .justify_between()
        .min_h(px(min_h))
        .px(px(space_step * 4.0))
        .py(px(space_step * 3.0))
        .gap(px(space_step * 3.0))
        .bg(move || {
            if disabled_prop.get() {
                bg_disabled
            } else if selected_prop.get() && selected_accent_prop.get() {
                if pressed.get() {
                    accent_bg_press
                } else if hovered.get() {
                    accent_bg_hover
                } else {
                    accent_bg_rest
                }
            } else if pressed.get() {
                bg_press
            } else if hovered.get() {
                bg_hover
            } else {
                bg_rest
            }
        })
        // Selected left accent indicator bar
        .child(when(
            move || selected_prop.get() && !disabled_prop.get(),
            move || {
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .left(px(0.0))
                    .w(px(unit * 2.0))
                    .bg(move || {
                        if selected_accent_prop.get() {
                            accent_stripe
                        } else {
                            primary_accent
                        }
                    })
            },
        ))
        // Official Bedrock 1.27 `listItemAction` directional inner bevels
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
                    } else if selected_prop.get() && selected_accent_prop.get() {
                        st.item_accent_bevel_tl
                    } else if pressed.get() {
                        st.item_press_bevel_tl
                    } else if hovered.get() {
                        st.item_hover_bevel_tl
                    } else {
                        st.item_bevel_tl
                    }
                }),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else if selected_prop.get() && selected_accent_prop.get() {
                        st.item_accent_bevel_tl
                    } else if pressed.get() {
                        st.item_press_bevel_tl
                    } else if hovered.get() {
                        st.item_hover_bevel_tl
                    } else {
                        st.item_bevel_tl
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
                    } else if selected_prop.get() && selected_accent_prop.get() {
                        st.item_accent_bevel_br
                    } else if pressed.get() {
                        st.item_press_bevel_br
                    } else if hovered.get() {
                        st.item_hover_bevel_br
                    } else {
                        st.item_bevel_br
                    }
                }),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else if selected_prop.get() && selected_accent_prop.get() {
                        st.item_accent_bevel_br
                    } else if pressed.get() {
                        st.item_press_bevel_br
                    } else if hovered.get() {
                        st.item_hover_bevel_br
                    } else {
                        st.item_bevel_br
                    }
                }),
        )
        .child(props.leading.get().map(Slot::element))
        .child(text_col)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(space_step * 2.0))
                .flex_shrink_0()
                .child(props.trailing.get().map(Slot::element)),
        );

    let has_additional = props.additional_action.get().is_some();

    let main_btn_base = nsh_base::button()
        .flex_1()
        .disabled(move || disabled_prop.get())
        .selected(move || selected_prop.get())
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            }
        })
        .accessibility_label(move || a11y_prop.get().unwrap_or_else(|| title_prop.get()))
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
            crate::foundation::set_external_focus_visible(false);
            focused.set(false);
            if !disabled_prop.get() {
                pressed.set(true);
            }
        })
        .on_press_up(move |_: &()| pressed.set(false))
        .on_press(move |_: &()| {
            pressed.set(false);
            if !disabled_prop.get() {
                cx.emit(ListItemEvent::Press);
            }
        })
        .child(
            view()
                .flex_1()
                .flex_col()
                .border(px(unit))
                .border_color(move || {
                    if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
                        focus_color
                    } else {
                        border_default
                    }
                })
                .child(main_face),
        );

    if !has_additional {
        return crate::foundation::bind_component_focus(
            main_btn_base.w_full().z_index(move || {
                if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
                    2
                } else {
                    0
                }
            }),
            focused,
            move || disabled_prop.get(),
        )
        .into_element();
    }

    let main_btn = main_btn_base.focusable(false);
    let mut row = view()
        .flex_row()
        .items_stretch()
        .w_full()
        .z_index(move || {
            if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
                2
            } else {
                0
            }
        })
        .focusable(move || !disabled_prop.get())
        .on_focus(move |_: &()| {
            if !disabled_prop.get() && crate::foundation::focus_ring_allowed() {
                focused.set(true);
            }
        })
        .on_blur(move |_: &()| focused.set(false))
        .on_key_down(move |ev: &KeyEvent| {
            if focused.get_untracked()
                && !disabled_prop.get_untracked()
                && matches!(ev.key.as_str(), "Enter" | " ")
            {
                cx.emit(ListItemEvent::Press);
            }
        })
        .child(main_btn);

    if has_additional {
        let add_hovered = signal(false);
        row = row.child(
            view()
                .relative()
                .flex_row()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .ml(px(-unit))
                .px(px(space_step * 2.5))
                .bg(move || if add_hovered.get() { bg_hover } else { bg_rest })
                .border(px(unit))
                .border_color(border_default)
                .on_mouse_enter(move |_: &MouseEvent| add_hovered.set(true))
                .on_mouse_leave(move |_: &MouseEvent| add_hovered.set(false))
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .h(px(unit))
                        .pointer_events(PointerEvents::None)
                        .bg(move || {
                            if add_hovered.get() {
                                st.item_hover_bevel_tl
                            } else {
                                st.item_bevel_tl
                            }
                        }),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(px(0.0))
                        .w(px(unit))
                        .pointer_events(PointerEvents::None)
                        .bg(move || {
                            if add_hovered.get() {
                                st.item_hover_bevel_tl
                            } else {
                                st.item_bevel_tl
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
                            if add_hovered.get() {
                                st.item_hover_bevel_br
                            } else {
                                st.item_bevel_br
                            }
                        }),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .right(px(0.0))
                        .w(px(unit))
                        .pointer_events(PointerEvents::None)
                        .bg(move || {
                            if add_hovered.get() {
                                st.item_hover_bevel_br
                            } else {
                                st.item_bevel_br
                            }
                        }),
                )
                .child(props.additional_action.get().map(Slot::element)),
        );
    }

    row.into_element()
}

/// Terminal (Cells) representation of [`ListItem`].
pub fn terminal_list_item_snapshot(
    title: &str,
    description: Option<&str>,
    selected: bool,
    width: usize,
) -> String {
    let head = if selected {
        format!("> {title}")
    } else {
        format!("  {title}")
    };
    let mut rows = vec![head];
    if let Some(desc) = description {
        rows.push(format!("  {desc}"));
    }
    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
    render_box(None, &refs, BoxBorder::Single, width)
}
