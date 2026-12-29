//! `EmptyState`: Official Minecraft Bedrock 1.27 standardized empty-list / no-results panel
//! (`PlayerAccordionEmptyPanel` / `EmptySearchResults`).
//!
//! Renders a recessed pixel-framed placeholder with optional custom `icon` slot (or default
//! procedural Bedrock pixel-cube emblem), bold heading (`24pt` line-height), muted guidance
//! description (`20pt` line-height), and optional centered CTA `action` slot.

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, render_box},
    theme::theme,
};

/// Props for [`EmptyState`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyStateProps {
    /// Primary empty-state heading (e.g. `"未找到匹配的世界"`).
    pub title: Prop<SharedString>,
    /// Optional supporting description explaining how to populate or reset.
    pub description: Prop<Option<SharedString>>,
    /// Optional leading icon / illustration slot (falls back to a procedural pixel emblem).
    pub icon: Prop<Option<Slot>>,
    /// Optional primary action slot (e.g. `"重置筛选"` or `"创建新世界"` `Button`).
    pub action: Prop<Option<Slot>>,
    /// Uses tighter vertical padding suitable for inline panels / accordions.
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Draws a recessed pixel border and background container (default `true`).
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    /// Optional extra content rendered below `description`.
    pub children: Prop<Children>,
}

/// Official Bedrock 1.27 standardized `EmptyState` placeholder panel.
#[component]
pub fn EmptyState(props: EmptyStateProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let title_prop = props.title;
    let desc_prop = props.description;
    let compact_prop = props.compact;
    let bordered_prop = props.bordered;

    let heading_fg = t.semantic.text_primary;
    let muted_fg = t.semantic.text_muted;
    let heading_size = t.semantic.font_size_heading;
    let body_size = t.semantic.font_size_body;
    let sm_size = t.semantic.font_size_sm;
    let transparent = crate::theme::primitive::TRANSPARENT;

    // Default procedural pixel-art empty box emblem when no custom icon slot is provided.
    let emblem_size = 40.0 * scale;
    let icon_node = match props.icon.get() {
        Some(slot) => slot.element().into_element(),
        None => view()
            .relative()
            .flex_row()
            .items_center()
            .justify_center()
            .w(px(emblem_size))
            .h(px(emblem_size))
            .bg(st.bg_sunken)
            .border(px(st.border_width))
            .border_color(st.border)
            .child(
                view()
                    .w(px(emblem_size * 0.45))
                    .h(px(emblem_size * 0.45))
                    .border(px(unit))
                    .border_color(st.divider)
                    .bg(st.bg),
            )
            .child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .h(px(unit))
                    .pointer_events(PointerEvents::None)
                    .bg(st.shadow),
            )
            .into_element(),
    };

    view()
        .flex_col()
        .items_center()
        .justify_center()
        .w_full()
        .gap(move || {
            if compact_prop.get() {
                px(space_step * 2.0)
            } else {
                px(space_step * 3.0)
            }
        })
        .px(px(space_step * 6.0))
        .py(move || {
            if compact_prop.get() {
                px(space_step * 4.0)
            } else {
                px(space_step * 7.0)
            }
        })
        .bg(move || {
            if bordered_prop.get() {
                st.bg_raised
            } else {
                transparent
            }
        })
        .border(move || {
            if bordered_prop.get() {
                px(st.border_width)
            } else {
                px(0.0)
            }
        })
        .border_color(st.border)
        .child(icon_node)
        .child(
            text(move || title_prop.get())
                .text_color(heading_fg)
                .text_size(move || {
                    if compact_prop.get() {
                        px(body_size)
                    } else {
                        px(heading_size)
                    }
                })
                .line_height(move || {
                    if compact_prop.get() {
                        px(20.0 * scale)
                    } else {
                        px(24.0 * scale)
                    }
                })
                .font_weight(FontWeight::BOLD),
        )
        .child(when(
            move || desc_prop.get().is_some(),
            move || {
                text(move || desc_prop.get().unwrap_or_default())
                    .text_color(muted_fg)
                    .text_size(px(sm_size))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(props.children)
        .child(props.action.get().map(|slot| {
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .w_full()
                .pt(px(space_step))
                .child(slot.element())
        }))
}

/// Terminal (Cells) representation of [`EmptyState`].
pub fn terminal_empty_state_snapshot(
    title: &str,
    description: Option<&str>,
    width: usize,
) -> String {
    let mut rows = vec![format!("◇ {title}")];
    if let Some(d) = description {
        rows.push(d.to_owned());
    }
    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
    render_box(None, &refs, BoxBorder::Single, width)
}
