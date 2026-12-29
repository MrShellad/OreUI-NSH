//! `Tag`: OreUI flat semantic tint pill (`ore-tag`).
//!
//! Matches `katorlys/OreUI` `tag.css`: compact borderless (optionally `outlined`)
//! tint badges (`Primary`, `Info`, `Warning`, `Neutral`, `Realms`, `Danger`),
//! 100% reactive to `tone`, `outlined`, and `label`.

use nsh_core::prelude::*;

use crate::theme::theme;

/// Semantic tone for [`Tag`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TagTone {
    /// Neutral dark tag (`gray-100` bg, `white` fg).
    #[default]
    Neutral,
    /// Primary tint tag (`green-30` bg, `gray-100` fg).
    Primary,
    /// Success tint tag.
    Success,
    /// Informative tint tag (`blue-10` bg, `gray-100` fg).
    Info,
    /// Warning / notice tint tag (`yellow-10` bg, `gray-100` fg).
    Warning,
    /// Danger / destructive tint tag (`red-10` bg, `gray-100` fg).
    Danger,
    /// Realms lavender tint tag (`purple-10` bg, `gray-100` fg).
    Realms,
}

/// Props for [`Tag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    /// Semantic color tone (reactive).
    #[prop(default)]
    pub tone: Prop<TagTone>,
    /// Optional 2px outer border (`data-outlined` in OreUI, reactive).
    #[prop(default)]
    pub outlined: Prop<bool>,
    /// Text label displayed inside the tag (reactive).
    pub label: Prop<SharedString>,
}

/// OreUI compact semantic tint tag.
#[component]
pub fn Tag(props: TagProps) -> impl IntoElement {
    let t = theme();
    let s = &t.semantic;
    let tone_prop = props.tone;
    let outlined_prop = props.outlined;
    let label = props.label;

    let p_neutral = (s.tag_neutral_bg, s.tag_neutral_fg);
    let p_primary = (s.tag_primary_bg, s.tag_primary_fg);
    let p_info = (s.tag_info_bg, s.tag_info_fg);
    let p_warn = (s.tag_notice_bg, s.tag_notice_fg);
    let p_danger = (s.tag_danger_bg, s.tag_danger_fg);
    let p_realms = (s.tag_realms_bg, s.tag_realms_fg);
    let border_col = s.border_default;
    let unit = s.unit;
    let scale = s.ui_scale;
    let font_sm = s.font_size_sm;

    let resolve_pair = move || match tone_prop.get() {
        TagTone::Neutral => p_neutral,
        TagTone::Primary | TagTone::Success => p_primary,
        TagTone::Info => p_info,
        TagTone::Warning => p_warn,
        TagTone::Danger => p_danger,
        TagTone::Realms => p_realms,
    };

    view()
        .flex_row()
        .flex_shrink_0()
        .self_start()
        .items_center()
        .justify_center()
        .px(px(unit * 3.0))
        .py(px(unit))
        .bg(move || resolve_pair().0)
        .border(move || px(if outlined_prop.get() { unit } else { 0.0 }))
        .border_color(border_col)
        .child(
            text(move || label.get())
                .whitespace_nowrap()
                .text_color(move || resolve_pair().1)
                .text_size(px(font_sm))
                .line_height(px((font_sm * 1.35).ceil().max(18.0 * scale)))
                .font_weight(FontWeight::BOLD),
        )
}

/// Terminal (Cells) representation of [`Tag`].
pub fn terminal_tag_snapshot(label: &str) -> String {
    format!("<{label}>")
}
