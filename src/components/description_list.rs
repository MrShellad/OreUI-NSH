//! `DescriptionList` & `StatItem`: Official Minecraft Bedrock 1.27 structured key-value
//! metadata and statistics panel (`DescriptionList` / `StatListItem`).
//!
//! Displays aligned key-value pairs (world size, seed, last played, GamerScore `G 10`,
//! server ping, achievements progress) with official `4px` spacing rhythm, `20pt` line-height,
//! optional alternating striped rows, and crisp `2px` OreUI pixel borders.

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, render_box},
    theme::theme,
};

/// Props for [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionListProps {
    /// Optional heading displayed at the top of the description list.
    pub title: Prop<Option<SharedString>>,
    /// Renders an outer OreUI framed container around the rows (default `true`).
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    /// Accessibility label override.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`StatItem`] children.
    pub children: Prop<Children>,
}

/// Official Bedrock 1.27 `DescriptionList` container for [`StatItem`] rows.
#[component]
pub fn DescriptionList(props: DescriptionListProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let title_prop = props.title;
    let bordered_prop = props.bordered;
    let heading_fg = t.semantic.text_primary;
    let heading_size = t.semantic.font_size_body;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let _ = props.accessibility_label.get();

    view()
        .flex_col()
        .w_full()
        .overflow_hidden()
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
        .child(when(
            move || title_prop.get().is_some(),
            move || {
                view()
                    .w_full()
                    .px(px(space_step * 4.0))
                    .py(px(space_step * 2.5))
                    .bg(st.bg_sunken)
                    .border_b(px(st.border_width))
                    .border_color(st.divider)
                    .child(
                        text(move || title_prop.get().unwrap_or_default())
                            .text_color(heading_fg)
                            .text_size(px(heading_size))
                            .line_height(px(22.0 * scale))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
            },
        ))
        .child(view().flex_col().w_full().child(props.children))
}

/// Props for [`StatItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatItemProps {
    /// Left-hand metric / property label (e.g. `"玩家分数"` / `"世界大小"`).
    pub label: Prop<SharedString>,
    /// Right-hand metric value (e.g. `"G 10"` / `"12.4 MB"`).
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Optional muted helper note beneath the label.
    pub description: Prop<Option<SharedString>>,
    /// Uses subtle alternating surface fill for readability in dense lists.
    #[prop(default)]
    pub striped: Prop<bool>,
    /// Highlights the value in Bedrock primary green accent.
    #[prop(default)]
    pub highlight: Prop<bool>,
    /// Draws a bottom pixel divider line (default `true`).
    #[prop(default = true)]
    pub divider: Prop<bool>,
    /// Optional leading icon / badge slot on the left of `label`.
    pub leading: Prop<Option<Slot>>,
    /// Optional custom trailing slot (rendered beside or in place of `value`, e.g. `Tag` or `Rating`).
    pub trailing: Prop<Option<Slot>>,
}

/// Single key-value statistic row inside [`DescriptionList`].
#[component]
pub fn StatItem(props: StatItemProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let label_prop = props.label;
    let value_prop = props.value;
    let desc_prop = props.description;
    let striped_prop = props.striped;
    let highlight_prop = props.highlight;
    let divider_prop = props.divider;

    let text_primary = t.semantic.text_primary;
    let text_secondary = t.semantic.text_secondary;
    let text_muted = t.semantic.text_muted;
    let accent_fg = t.semantic.primary.bg_hover;
    let accent_bright = st.badge_online;
    let sm_font = t.semantic.font_size_sm;
    let transparent = crate::theme::primitive::TRANSPARENT;
    let _ = accent_fg;

    let left = view()
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap(px(space_step * 2.0))
        .child(props.leading.get().map(Slot::element))
        .child(
            view()
                .flex_col()
                .gap(px(space_step * 0.5))
                .child(
                    text(move || label_prop.get())
                        .text_color(text_secondary)
                        .text_size(px(sm_font))
                        .line_height(px(22.0 * scale)),
                )
                .child(when(
                    move || desc_prop.get().is_some(),
                    move || {
                        text(move || desc_prop.get().unwrap_or_default())
                            .text_color(text_muted)
                            .text_size(px(sm_font))
                            .line_height(px(20.0 * scale))
                    },
                )),
        );

    let right = view()
        .flex_1()
        .min_w(px(0.0))
        .flex_row()
        .items_center()
        .justify_end()
        .overflow_hidden()
        .gap(px(space_step * 2.0))
        .child(
            text(move || value_prop.get())
                .flex_1()
                .min_w(px(0.0))
                .text_end()
                .truncate()
                .text_color(move || {
                    if highlight_prop.get() {
                        accent_bright
                    } else {
                        text_primary
                    }
                })
                .text_size(px(sm_font))
                .line_height(px(22.0 * scale))
                .font_weight(FontWeight::MEDIUM),
        )
        .child(props.trailing.get().map(Slot::element));

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .overflow_hidden()
        .gap(px(space_step * 4.0))
        .px(px(space_step * 4.0))
        .py(px(space_step * 2.5))
        .bg(move || {
            if striped_prop.get() {
                st.bg
            } else {
                transparent
            }
        })
        .border_b(move || {
            if divider_prop.get() {
                px(st.border_width)
            } else {
                px(0.0)
            }
        })
        .border_color(st.divider)
        .child(left)
        .child(right)
}

/// Terminal (Cells) representation of [`DescriptionList`].
pub fn terminal_description_list_snapshot(
    title: Option<&str>,
    items: &[(&str, &str)],
    width: usize,
) -> String {
    let rows: Vec<String> = items.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
    render_box(title, &refs, BoxBorder::Single, width)
}
