//! `Divider`: OreUI pixel two-tone separator (`ore-divider`).

use nsh_core::prelude::*;

use crate::theme::theme;

/// Orientation of [`Divider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DividerOrientation {
    /// Horizontal dividing line.
    #[default]
    Horizontal,
    /// Vertical dividing line.
    Vertical,
}

/// Props for [`Divider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DividerProps {
    /// Line orientation (`horizontal` | `vertical`).
    #[prop(default)]
    pub orientation: Prop<DividerOrientation>,
}

/// OreUI pixel divider line.
#[component]
pub fn Divider(props: DividerProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let thickness = st.border_width;

    match props.orientation.get() {
        DividerOrientation::Horizontal => view().w_full().h(px(thickness)).bg(st.divider),
        DividerOrientation::Vertical => view().h_full().w(px(thickness)).bg(st.divider),
    }
}

/// Terminal (Cells) representation of [`Divider`].
pub fn terminal_divider_snapshot(orientation: DividerOrientation, length: usize) -> String {
    match orientation {
        DividerOrientation::Horizontal => "─".repeat(length),
        DividerOrientation::Vertical => vec!["│"; length].join("\n"),
    }
}
