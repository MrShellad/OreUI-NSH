//! `DetailedCard`: Official Minecraft Bedrock 1.27 interactive media card (`detailedCard`).
//!
//! Matches `menus-theme` / `menus-atlas` (`WorldCard`, `TemplateCard`, `ContentCard`, `PlayerCard`):
//! - Flat card container framed by a crisp `2px` `#1E1E1F` black outline (no 3D lip or drop shadow)
//!   with a flush `2px` pure-white outer focus ring for clean gamepad / keyboard spatial navigation.
//! - Top `media` cover slot with optional top-right `badge` and bottom-left `media_tag` overlays,
//!   single-line truncated Bedrock Regular typography (`title` + `subtitle`), and optional `description`.
//! - Non-nested sibling architecture: the primary pressable region (`media` + body) sits as a
//!   sibling above the separated `footer` action bar (`detailedCardAdditionalAction`) so interactive
//!   controls inside `footer` are never nested inside another button (preserving A11y & gamepad focus).

use nsh_core::{KeyEvent, prelude::*};

use crate::{
    foundation::{BoxBorder, render_box},
    theme::theme,
};

/// Props for [`DetailedCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DetailedCardProps {
    /// Card heading title.
    pub title: Prop<SharedString>,
    /// Optional secondary subtitle (e.g., edition, loader, mode, date).
    pub subtitle: Prop<Option<SharedString>>,
    /// Optional body description line.
    pub description: Prop<Option<SharedString>>,
    /// Whether this card is currently selected.
    #[prop(default)]
    pub is_selected: Prop<bool>,
    /// Disables card activation.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Optional cover media slot rendered at top of card.
    pub media: Prop<Option<Slot>>,
    /// Optional top-right overlay badge slot over media (e.g. `Tag`).
    pub badge: Prop<Option<Slot>>,
    /// Optional bottom-left persistent overlay tag over media (e.g. version & loader pill).
    pub media_tag: Prop<Option<Slot>>,
    /// Optional separated footer action slot (`detailedCardAdditionalAction`), rendered as a
    /// non-nested sibling below the primary pressable card body.
    pub footer: Prop<Option<Slot>>,
    /// Accessible label override (defaults to `title`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Extra body content inside the card.
    pub children: Prop<Children>,
}

/// Events emitted by [`DetailedCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DetailedCardEvent {
    /// Emitted when the card's primary area is activated via pointer or keyboard/gamepad.
    Press,
}

/// Official Bedrock 1.27 interactive media card (`detailedCard`).
#[component]
pub fn DetailedCard(props: DetailedCardProps, cx: Scope<DetailedCardEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let title_prop = props.title;
    let sub_prop = props.subtitle;
    let desc_prop = props.description;
    let selected_prop = props.is_selected;
    let disabled_prop = props.is_disabled;
    let a11y_prop = props.accessibility_label;

    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);

    let bg_rest = t.semantic.neutral.bg;
    let bg_hover = t.semantic.neutral.bg_hover;
    let bg_press = t.semantic.neutral.bg_pressed;
    let bg_disabled = t.semantic.bg_surface_raised;
    let border_default = t.semantic.border_default;
    let focus_color = t.semantic.border_focus;
    let primary_accent = t.semantic.primary.bg;
    let primary_fg = t.semantic.primary.fg;
    let text_primary = t.semantic.text_primary;
    let text_secondary = t.semantic.text_secondary;
    let text_muted = t.semantic.text_muted;
    let text_disabled = t.semantic.text_disabled;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    let has_media = props.media.get().is_some();
    let has_badge = props.badge.get().is_some();
    let has_media_tag = props.media_tag.get().is_some();
    let has_footer = props.footer.get().is_some();

    let mut main_surface = view()
        .relative()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.0))
        .bg(move || {
            if disabled_prop.get() {
                bg_disabled
            } else if pressed.get() {
                bg_press
            } else if hovered.get() {
                bg_hover
            } else {
                bg_rest
            }
        });

    if has_media {
        let mut media_wrap = view()
            .relative()
            .w_full()
            .overflow_hidden()
            .border_b(px(unit))
            .border_color(border_default)
            .child(props.media.get().map(Slot::element));
        if has_badge {
            media_wrap = media_wrap.child(
                view()
                    .absolute()
                    .top(px(space_step * 2.0))
                    .right(px(space_step * 2.0))
                    .pointer_events(PointerEvents::None)
                    .child(props.badge.get().map(Slot::element)),
            );
        }
        if has_media_tag {
            media_wrap = media_wrap.child(
                view()
                    .absolute()
                    .bottom(px(space_step * 2.0))
                    .left(px(space_step * 2.0))
                    .pointer_events(PointerEvents::None)
                    .child(props.media_tag.get().map(Slot::element)),
            );
        }
        main_surface = main_surface.child(media_wrap);
    }

    let info_section = view()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.0))
        .p(px(space_step * 3.0))
        .gap(px(unit * 2.0))
        .child(
            text(move || title_prop.get())
                .truncate()
                .text_color(move || {
                    if disabled_prop.get() {
                        text_disabled
                    } else {
                        text_primary
                    }
                })
                .text_size(px(body_font))
                .line_height(px(20.0 * scale)),
        )
        .child(when(
            move || sub_prop.get().is_some(),
            move || {
                text(move || sub_prop.get().unwrap_or_default())
                    .truncate()
                    .text_color(move || {
                        if disabled_prop.get() {
                            text_disabled
                        } else {
                            text_secondary
                        }
                    })
                    .text_size(px(sm_font))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(when(
            move || desc_prop.get().is_some(),
            move || {
                text(move || desc_prop.get().unwrap_or_default())
                    .text_color(move || {
                        if disabled_prop.get() {
                            text_disabled
                        } else {
                            text_muted
                        }
                    })
                    .text_size(px(sm_font))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(props.children);

    main_surface = main_surface.child(info_section);

    // Selected corner pixel checkmark stamp (when no custom top-right badge occupies the corner)
    if !has_badge {
        main_surface = main_surface.child(when(
            move || selected_prop.get() && !disabled_prop.get(),
            move || {
                const CHECK_PIXELS: [(f32, f32); 7] = [
                    (0.0, 2.0),
                    (1.0, 3.0),
                    (2.0, 4.0),
                    (3.0, 3.0),
                    (4.0, 2.0),
                    (5.0, 1.0),
                    (6.0, 0.0),
                ];
                let mut glyph = view().relative().w(px(unit * 7.0)).h(px(unit * 5.0));
                for (cx, cy) in CHECK_PIXELS {
                    glyph = glyph.child(
                        view()
                            .absolute()
                            .left(px(cx * unit))
                            .top(px(cy * unit))
                            .w(px(unit))
                            .h(px(unit))
                            .bg(primary_fg),
                    );
                }
                view()
                    .absolute()
                    .top(px(space_step * 2.0))
                    .right(px(space_step * 2.0))
                    .w(px(unit * 12.0))
                    .h(px(unit * 12.0))
                    .items_center()
                    .justify_center()
                    .pointer_events(PointerEvents::None)
                    .bg(primary_accent)
                    .border(px(unit))
                    .border_color(border_default)
                    .child(glyph)
            },
        ));
    }

    let main_button = nsh_base::button()
        .w_full()
        .flex_1()
        .focusable(false)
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
                cx.emit(DetailedCardEvent::Press);
            }
        })
        .child(main_surface);

    let mut card_stack = view()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.0))
        .child(main_button);

    if has_footer {
        card_stack = card_stack.child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .px(px(space_step * 3.0))
                .py(px(space_step * 2.5))
                .bg(move || {
                    if disabled_prop.get() {
                        bg_disabled
                    } else {
                        bg_rest
                    }
                })
                .border_t(px(unit))
                .border_color(st.divider)
                .gap(px(space_step * 2.0))
                .child(props.footer.get().map(Slot::element)),
        );
    }

    // Flat 2px `#1E1E1F` black-outlined card wrapped in a flush 2px white outer focus ring
    // (no 3D lip, drop shadow, or press depression shift) for clean gamepad spatial focus.
    let bordered = view()
        .flex_col()
        .flex_1()
        .w_full()
        .border(px(unit))
        .border_color(border_default)
        .child(card_stack);

    view()
        .flex_col()
        .flex_1()
        .w_full()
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
                cx.emit(DetailedCardEvent::Press);
            }
        })
        .border(px(unit))
        .border_color(move || {
            if !disabled_prop.get() && crate::foundation::is_focus_ring_visible(focused) {
                focus_color
            } else {
                transparent
            }
        })
        .child(bordered)
}

/// Terminal (Cells) representation of [`DetailedCard`].
pub fn terminal_detailed_card_snapshot(
    title: &str,
    subtitle: Option<&str>,
    selected: bool,
    width: usize,
) -> String {
    let mut rows = Vec::new();
    if let Some(sub) = subtitle {
        rows.push(sub);
    }
    let header = if selected {
        format!("* {title} *")
    } else {
        title.to_owned()
    };
    render_box(Some(&header), &rows, BoxBorder::Double, width)
}
