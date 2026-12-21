//! `Navigation`: OreUI semantic navigation bar (`ore-navbar`).
//!
//! Cross-platform form mapping (`docs/nsh-ui-development.md` §2):
//! - Desktop / GPUI / Web: Top bar with `leading`, `title`, center `children`, and `trailing` slots.
//! - Mobile (iOS / Android): Adapts automatically to a top header or bottom Tab Bar (`placement="bottom"`).
//! - Terminal: Shortcut-annotated tab bar (`[1] Home  [2] Worlds`).

use nsh_core::{element::is_desktop, prelude::*};

use crate::theme::theme;

/// Placement mode for [`Navigation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavigationPlacement {
    /// Automatic platform default (top header bar, or bottom bar when `mobile_bottom_bar` is set).
    #[default]
    Auto,
    /// Top header bar.
    Top,
    /// Bottom navigation / tab bar (with top border instead of bottom border).
    Bottom,
}

/// Props for [`Navigation`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationProps {
    /// Page / section title shown in the navigation bar (reactive).
    pub title: Prop<Option<SharedString>>,
    /// Bar placement (`auto` | `top` | `bottom`).
    #[prop(default)]
    pub placement: Prop<NavigationPlacement>,
    /// Optional leading slot (e.g. Back button or Menu toggle).
    pub leading: Prop<Option<Slot>>,
    /// Optional trailing action slot.
    pub trailing: Prop<Option<Slot>>,
    /// Accessible label for the navigation landmark.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Navigation items.
    pub children: Prop<Children>,
}

/// OreUI semantic cross-platform navigation bar.
#[component]
pub fn Navigation(props: NavigationProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let desktop = is_desktop();
    let title_prop = props.title;
    let placement_prop = props.placement;
    let text_primary = t.semantic.text_primary;
    let heading_size = t.semantic.font_size_heading;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let is_bottom = move || match placement_prop.get() {
        NavigationPlacement::Bottom => true,
        NavigationPlacement::Top => false,
        NavigationPlacement::Auto => false,
    };

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .min_h(px(52.0 * scale))
        .gap(px(space_step * 3.0))
        .px(px(space_step * 4.0))
        .py(px(if desktop {
            space_step * 2.0
        } else {
            space_step * 3.0
        }))
        .bg(st.bg_raised)
        .style_with(move |s| {
            if is_bottom() {
                s.border_t(px(st.border_width)).border_color(st.border)
            } else {
                s.border_b(px(st.border_width)).border_color(st.border)
            }
        })
        .optional_label(props.accessibility_label)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(space_step * 3.0))
                .child(props.leading.get().map(Slot::element))
                .child(when(
                    move || title_prop.get().is_some(),
                    move || {
                        text(move || title_prop.get().unwrap_or_default())
                            .text_color(text_primary)
                            .text_size(px(heading_size))
                            .line_height(px(24.0 * scale))
                            .font_weight(FontWeight::BOLD)
                    },
                )),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(space_step * 2.0))
                .child(props.children),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .child(props.trailing.get().map(Slot::element)),
        )
}

/// Terminal (Cells) representation of [`Navigation`] with keyboard shortcut hints.
pub fn terminal_navigation_snapshot(items: &[&str], active_index: usize) -> String {
    items
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let num = i + 1;
            if i == active_index {
                format!("[{num}:{label}*]")
            } else {
                format!(" {num}:{label} ")
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}
