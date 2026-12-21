//! `Tooltip`: OreUI semantic hint layer (`ore-tooltip`).
//!
//! Cross-platform form mapping (`docs/nsh-ui-development.md` §2):
//! - Desktop / GPUI / Web: True floating hint overlay (`overlay().hint(...)`) that opens
//!   automatically on pointer hover and keyboard focus (or controlled via `open`), never
//!   shifting page layout.
//! - Mobile: Helper hint or controlled disclosure.
//! - Terminal: Framed hint overlay / bottom status bar hint line.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::theme::theme;

/// Props for [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// Hint text shown in the tooltip / status bar.
    pub content: Prop<SharedString>,
    /// Optional controlled visibility (`None` = automatic hover & keyboard focus!).
    pub open: Prop<Option<bool>>,
    /// Hover delay in milliseconds before showing automatically (default `350.0`).
    #[prop(default = 350.0)]
    pub delay_ms: Prop<f64>,
    /// Preferred side relative to the trigger (default `Top`).
    #[prop(default = Placement::Top)]
    pub placement: Prop<Placement>,
    /// Disables showing the tooltip.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Trigger element wrapped by the tooltip.
    pub children: Prop<Children>,
}

/// OreUI semantic floating tooltip wrapper with automatic hover & keyboard focus support.
#[component]
pub fn Tooltip(props: TooltipProps) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let st = t.component.surface;
    let open_prop = props.open;
    let is_disabled = props.is_disabled;
    let delay_prop = props.delay_ms;
    let placement_prop = props.placement;
    let content = props.content;
    let pad_x = t.semantic.space_step * 2.5;
    let pad_y = t.semantic.space_step * 1.5;
    let font_size = t.semantic.font_size_sm;
    let anchor = element_ref();

    view()
        .element_ref(&anchor)
        .child(props.children)
        .child(
            overlay()
                .anchor_or_trigger(None::<nsh_core::element::ElementTarget>, &anchor)
                .placement(move || placement_prop.get())
                .offset(px(t.semantic.space_step))
                .pointer_events(PointerEvents::None)
                .hint(move || Duration::from_millis(delay_prop.get().max(0.0) as u64))
                .hint_open(move || {
                    if is_disabled.get() {
                        Some(false)
                    } else {
                        open_prop.get()
                    }
                })
                .child(
                    view()
                        .px(px(pad_x))
                        .py(px(pad_y))
                        .bg(ot.tooltip_bg)
                        .border(px(st.border_width))
                        .border_color(ot.panel_border)
                        .child(
                            text(move || content.get())
                                .text_color(ot.tooltip_fg)
                                .text_size(px(font_size)),
                        ),
                ),
        )
}

/// Terminal (Cells) degradation: renders tooltip as a bottom status bar hint.
pub fn terminal_tooltip_status_bar(content: &str) -> String {
    format!("Hint: {content}")
}
