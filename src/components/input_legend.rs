//! `Keycap` & `InputLegend`: Official Minecraft Bedrock 1.27 keyboard/gamepad keycap badges
//! and bottom shortcut legend bar (`buttonIconKeyboard` + `inputLegend`).
//!
//! Matches `menus-theme` / `menus-atlas`:
//! - `Keycap`: `#E6E8EB` raised key face + `#FFFFFF` top highlight + `4px` `#B1B2B5` bottom 3D lip +
//!   `2px` `#242425` border + `#313233` crisp bold key label.
//! - `InputLegend`: `#1E1E1F` bottom legend bar + top `2px` `rgba(255,255,255,0.2)` hairline +
//!   `20pt` horizontal padding + `24pt` gap between key-action pairs (`--inputLegend*`).

use nsh_core::prelude::*;

use crate::theme::theme;

/// Props for [`Keycap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeycapProps {
    /// Key label text (e.g. `"Esc"`, `"Enter"`, `"Tab"`, `"A"`).
    pub label: Prop<SharedString>,
    /// Optional action hint rendered immediately to the right of the keycap (`8pt` gap).
    pub hint: Prop<Option<SharedString>>,
}

/// Official Bedrock 1.27 3D beveled keyboard/gamepad keycap badge (`buttonIconKeyboard`).
#[component]
pub fn Keycap(props: KeycapProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let label_prop = props.label;
    let hint_prop = props.hint;

    let keycap_bg = st.keycap_bg;
    let keycap_hi = st.keycap_highlight;
    let keycap_lip = st.keycap_lip;
    let keycap_border = st.keycap_border;
    let keycap_fg = st.keycap_fg;
    let hint_fg = t.semantic.text_primary;
    let sm_font = t.semantic.font_size_sm;
    let body_font = t.semantic.font_size_body;

    let cap = view()
        .flex_col()
        .bg(keycap_lip)
        .border(px(unit))
        .border_color(keycap_border)
        .pb(px(unit * 2.0))
        .flex_shrink_0()
        .child(
            view()
                .relative()
                .flex_row()
                .items_center()
                .justify_center()
                .min_w(px(26.0 * scale))
                .px(px(space_step * 2.0))
                .py(px(unit * 1.5))
                .bg(keycap_bg)
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .h(px(unit))
                        .pointer_events(PointerEvents::None)
                        .bg(keycap_hi),
                )
                .child(
                    text(move || label_prop.get())
                        .text_color(keycap_fg)
                        .text_size(px(sm_font))
                        .line_height(px(16.0 * scale))
                        .font_weight(FontWeight::BOLD),
                ),
        );

    view()
        .flex_row()
        .items_center()
        .gap(px(space_step * 2.0))
        .flex_shrink_0()
        .child(cap)
        .child(when(
            move || hint_prop.get().is_some(),
            move || {
                text(move || hint_prop.get().unwrap_or_default())
                    .text_color(hint_fg)
                    .text_size(px(body_font))
                    .line_height(px(20.0 * scale))
            },
        ))
}

/// Props for [`InputLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputLegendProps {
    /// Accessible label for the shortcut bar.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`Keycap`] items (with optional `hint` text) displayed across the legend bar.
    pub children: Prop<Children>,
}

/// Official Bedrock 1.27 bottom shortcut legend bar (`inputLegend`).
#[component]
pub fn InputLegend(props: InputLegendProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .w_full()
        .min_h(px(40.0 * scale))
        .px(px(space_step * 5.0))
        .py(px(space_step * 2.0))
        .gap(px(space_step * 6.0))
        .bg(t.semantic.bg_surface_deep)
        .border_t(px(unit))
        .border_color(st.legend_top_border)
        .optional_label(props.accessibility_label)
        .child(props.children)
}

/// Terminal (Cells) representation of [`InputLegend`].
pub fn terminal_input_legend_snapshot(hints: &[(&str, &str)]) -> String {
    hints
        .iter()
        .map(|(k, h)| format!("[{k}] {h}"))
        .collect::<Vec<_>>()
        .join("   ")
}
