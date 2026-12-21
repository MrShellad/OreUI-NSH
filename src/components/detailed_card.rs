//! `DetailedCard`: Official Minecraft Bedrock 1.27 interactive media card (`detailedCard`).
//!
//! Matches `menus-theme` / `menus-atlas` (`WorldCard`, `TemplateCard`, `ContentCard`, `PlayerCard`):
//! - Elevated media container with `2px` `#1E1E1F` border, bottom `4px` `#313233` 3D lip, and
//!   subtle `rgba(0,0,0,0.2)` right/bottom pixel drop shadow.
//! - Top `media` cover slot with optional `badge` overlay, title + subtitle + description body,
//!   and interactive hover (`#48494A` -> `#58585A`) / press depression (`4px`) / flush white focus ring.
//! - Optional separated `footer` / `additional_action` bar along the bottom edge.

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, render_box},
    theme::theme,
};

/// Props for [`DetailedCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DetailedCardProps {
    /// Card heading title.
    pub title: Prop<SharedString>,
    /// Optional secondary subtitle (e.g., author, mode, date).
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
    /// Optional footer action slot (`detailedCardAdditionalAction`).
    pub footer: Prop<Option<Slot>>,
    /// Accessible label override (defaults to `title`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Extra body content inside the card.
    pub children: Prop<Children>,
}

/// Events emitted by [`DetailedCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DetailedCardEvent {
    /// Emitted when the card is activated via pointer or keyboard.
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
    let reduced = t.signals.reduced_motion;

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
    let lip_bg = t.semantic.neutral.shadow;
    let border_default = t.semantic.border_default;
    let focus_color = t.semantic.border_focus;
    let primary_accent = t.semantic.primary.bg;
    let text_primary = t.semantic.text_primary;
    let text_secondary = t.semantic.text_secondary;
    let text_muted = t.semantic.text_muted;
    let text_disabled = t.semantic.text_disabled;
    let drop_shadow = st.drop_shadow;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    let lip_h = unit * 2.0;

    let has_media = props.media.get().is_some();
    let has_badge = props.badge.get().is_some();
    let has_footer = props.footer.get().is_some();

    let mut card_inner = view()
        .relative()
        .flex_col()
        .w_full()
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
                    .child(props.badge.get().map(Slot::element)),
            );
        }
        card_inner = card_inner.child(media_wrap);
    }

    let info_section = view()
        .flex_col()
        .w_full()
        .p(px(space_step * 3.0))
        .gap(px(unit * 2.0))
        .child(
            text(move || title_prop.get())
                .text_color(move || {
                    if disabled_prop.get() {
                        text_disabled
                    } else {
                        text_primary
                    }
                })
                .text_size(px(body_font))
                .line_height(px(20.0 * scale))
                .font_weight(FontWeight::BOLD),
        )
        .child(when(
            move || sub_prop.get().is_some(),
            move || {
                text(move || sub_prop.get().unwrap_or_default())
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

    card_inner = card_inner.child(info_section);

    if has_footer {
        card_inner = card_inner.child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .px(px(space_step * 3.0))
                .py(px(space_step * 2.0))
                .border_t(px(unit))
                .border_color(st.divider)
                .gap(px(space_step * 2.0))
                .child(props.footer.get().map(Slot::element)),
        );
    }

    // Selected top indicator strip
    card_inner = card_inner.child(when(
        move || selected_prop.get() && !disabled_prop.get(),
        move || {
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit * 2.0))
                .pointer_events(PointerEvents::None)
                .bg(primary_accent)
        },
    ));

    let bordered = view()
        .flex_col()
        .w_full()
        .bg(lip_bg)
        .border(px(unit))
        .border_color(border_default)
        .pb(move || {
            if disabled_prop.get() || pressed.get() {
                px(0.0)
            } else {
                px(lip_h)
            }
        })
        .child(card_inner);

    let depressed = view()
        .flex_col()
        .w_full()
        .pt(move || {
            if !disabled_prop.get() && pressed.get() && !reduced {
                px(lip_h)
            } else {
                px(0.0)
            }
        })
        .child(bordered);

    // Subtle right & bottom `rgba(0,0,0,0.2)` official Bedrock 1.27 pixel shadow
    let shadowed = view()
        .relative()
        .flex_col()
        .w_full()
        .pr(px(unit))
        .pb(px(unit))
        .child(
            view()
                .absolute()
                .top(px(unit))
                .left(px(unit))
                .right(px(0.0))
                .bottom(px(0.0))
                .pointer_events(PointerEvents::None)
                .bg(drop_shadow),
        )
        .child(
            view()
                .flex_col()
                .w_full()
                .border(px(unit))
                .border_color(move || {
                    if !disabled_prop.get() && focused.get() {
                        focus_color
                    } else {
                        transparent
                    }
                })
                .on_focus(move |_: &()| {
                    if !disabled_prop.get() {
                        focused.set(true);
                    }
                })
                .on_blur(move |_: &()| focused.set(false))
                .child(depressed),
        );

    nsh_base::button()
        .w_full()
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
        .child(shadowed)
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
