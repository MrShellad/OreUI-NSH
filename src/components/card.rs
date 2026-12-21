//! `Card`: OreUI structured surface card with optional `header` and `footer` slots (`ore-card`).
//!
//! Only mounts header / footer containers when provided (preventing phantom spacing),
//! reacts dynamically to `title`, and applies a crisp subtle top directional bevel.

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, render_box},
    theme::theme,
};

/// Props for [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// Optional card title string (reactive).
    pub title: Prop<Option<SharedString>>,
    /// Optional custom header slot.
    pub header: Prop<Option<Slot>>,
    /// Optional custom footer slot.
    pub footer: Prop<Option<Slot>>,
    /// Accessibility label for the card region.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Main card body content.
    pub children: Prop<Children>,
}

/// Structured OreUI card panel with header, body, and footer slots.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let title_prop = props.title;
    let header_prop = props.header;
    let footer_prop = props.footer;
    let text_primary = t.semantic.text_primary;
    let heading_size = t.semantic.font_size_heading;

    view()
        .flex_col()
        .bg(st.bg_raised)
        .border(px(st.border_width))
        .border_color(st.border)
        .optional_label(props.accessibility_label)
        .child(when(
            move || title_prop.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .px(px(space_step * 4.0))
                    .py(px(space_step * 3.0))
                    .border_b(px(st.border_width))
                    .border_color(st.divider)
                    .child(
                        text(move || title_prop.get().unwrap_or_default())
                            .text_color(text_primary)
                            .text_size(px(heading_size))
                            .line_height(px(24.0 * scale))
                            .font_weight(FontWeight::BOLD),
                    )
            },
        ))
        .child(when(
            move || header_prop.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .px(px(space_step * 4.0))
                    .py(px(space_step * 3.0))
                    .border_b(px(st.border_width))
                    .border_color(st.divider)
                    .child(header_prop.get().map(Slot::element))
            },
        ))
        .child(
            view()
                .flex_col()
                .p(px(space_step * 4.0))
                .gap(px(space_step * 3.0))
                .child(props.children),
        )
        .child(when(
            move || footer_prop.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .px(px(space_step * 4.0))
                    .py(px(space_step * 3.0))
                    .border_t(px(st.border_width))
                    .border_color(st.divider)
                    .child(footer_prop.get().map(Slot::element))
            },
        ))
}

/// Deterministic Terminal (Cells) snapshot of [`Card`].
pub fn terminal_card_snapshot(
    title: Option<&str>,
    body: &[&str],
    footer: Option<&str>,
    width: usize,
) -> String {
    let mut lines: Vec<String> = body.iter().map(|s| (*s).to_owned()).collect();
    if let Some(f) = footer {
        lines.push("─".repeat(width.max(2)));
        lines.push(f.to_owned());
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    render_box(title, &refs, BoxBorder::Single, width)
}
