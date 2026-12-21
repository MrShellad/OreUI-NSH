//! `Container`: OreUI beveled panel container (`ore-container`).
//!
//! Reacts dynamically to `variant`, `padding` (scaled by `ui_scale`), and `bordered`,
//! and degrades cleanly to a Unicode `┌─┐` frame on Terminal.

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, collapse_spacing, render_box},
    theme::theme,
};

/// Surface elevation variant for [`Container`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ContainerVariant {
    /// Standard OreUI panel surface (`bg.surface`).
    #[default]
    Surface,
    /// Raised panel surface (`bg.surface.raised`).
    Raised,
    /// Recessed / sunken panel surface (`bg.surface.sunken`).
    Sunken,
    /// Deepest backdrop surface (`bg.surface.deep`).
    Deep,
}

/// Props for [`Container`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContainerProps {
    /// Surface elevation variant (reactive).
    #[prop(default)]
    pub variant: Prop<ContainerVariant>,
    /// Optional inner padding in points (scaled by `ui_scale`; defaults to semantic surface padding).
    pub padding: Prop<Option<f32>>,
    /// Whether to show the OreUI pixel border (reactive).
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    /// Accessibility label for landmark / region identification.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Container content.
    pub children: Prop<Children>,
}

/// OreUI beveled surface container with reactive elevation and `ui_scale` padding.
#[component]
pub fn Container(props: ContainerProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let deep_bg = t.semantic.bg_surface_deep;
    let scale = t.semantic.ui_scale;
    let variant_prop = props.variant;
    let pad_prop = props.padding;
    let bordered_prop = props.bordered;

    view()
        .flex_col()
        .bg(move || match variant_prop.get() {
            ContainerVariant::Surface => st.bg,
            ContainerVariant::Raised => st.bg_raised,
            ContainerVariant::Sunken => st.bg_sunken,
            ContainerVariant::Deep => deep_bg,
        })
        .p(move || px(pad_prop.get().map_or(st.padding, |p| p * scale)))
        .border(move || {
            px(if bordered_prop.get() {
                st.border_width
            } else {
                0.0
            })
        })
        .border_color(st.border)
        .optional_label(props.accessibility_label)
        .child(props.children)
}

/// Deterministic Terminal (Cells) representation of [`Container`] for snapshot testing.
pub fn terminal_container_snapshot(
    title: Option<&str>,
    lines: &[&str],
    width: usize,
    padding_px: f32,
) -> String {
    let pad_cells = collapse_spacing(padding_px) as usize;
    let pad_str = " ".repeat(pad_cells);
    let padded: Vec<String> = lines
        .iter()
        .map(|l| format!("{pad_str}{l}{pad_str}"))
        .collect();
    let refs: Vec<&str> = padded.iter().map(String::as_str).collect();
    render_box(title, &refs, BoxBorder::Single, width)
}
