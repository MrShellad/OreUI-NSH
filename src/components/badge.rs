//! `Badge`: Minecraft Bedrock OreUI pixel numeric / notification dot badge (`ore-badge`).
//!
//! Supports two composition patterns:
//! - **Standalone inline badge** (when `children` is omitted): crisp `2px`-bordered pixel
//!   counter pill (e.g. `3`, `99+`, `NEW`) or `10×10pt` notification dot.
//! - **Anchored overlay badge** (when `children` is provided): wraps an `IconButton`, `Avatar`,
//!   or `Button` and pins the badge cleanly to its top-right corner (`top-left` in RTL) with
//!   `PointerEvents::None` so it never interferes with pointer clicks.

use nsh_core::prelude::*;

use crate::theme::{Direction, theme};

/// Semantic color tone for [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgeTone {
    /// Signature red notification alert (`#CA3636`, default).
    #[default]
    Danger,
    /// Primary Minecraft green (`#3C8527`).
    Primary,
    /// Informative blue (`#2E6BE5`).
    Info,
    /// Warning / notice orange (`#D3791F`).
    Warning,
    /// Realms purple (`#7345E5`).
    Realms,
    /// Neutral dark surface (`#313233`).
    Neutral,
}

/// Props for [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Optional numeric count (`0` hidden unless `show_zero` is `true`; values `> max_count` render as `"{max_count}+"`).
    pub count: Prop<Option<u32>>,
    /// Upper cap before formatting with `+` suffix (default `99`).
    #[prop(default = 99)]
    pub max_count: Prop<u32>,
    /// Renders a compact square notification dot (`5u × 5u` = `10 × 10pt`) instead of text/count.
    #[prop(default)]
    pub dot: Prop<bool>,
    /// Optional short text override (e.g. `"NEW"`, `"!"`); takes precedence over `count`.
    pub label: Prop<Option<SharedString>>,
    /// Whether to display `"0"` when `count` is `Some(0)` (default `false`).
    #[prop(default)]
    pub show_zero: Prop<bool>,
    /// Semantic color tone (default `Danger`).
    #[prop(default)]
    pub tone: Prop<BadgeTone>,
    /// Draws crisp `2px` `#1E1E1F` pixel border around the badge (default `true`).
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    /// Optional accessibility label override.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional anchored target element (e.g. `Avatar`, `IconButton`). When omitted, renders standalone.
    pub children: Prop<Children>,
}

/// Pure formatting helper shared by GUI rendering, Terminal fallback, and unit tests.
///
/// Returns `None` when the badge should be hidden (`!dot && label.is_none() && count == Some(0) && !show_zero`).
pub fn format_badge_text(
    count: Option<u32>,
    max_count: u32,
    show_zero: bool,
    dot: bool,
    label: Option<&str>,
) -> Option<String> {
    if dot {
        return Some(String::new());
    }
    if let Some(txt) = label
        && !txt.is_empty()
    {
        return Some(txt.to_owned());
    }
    let n = count?;
    if n == 0 && !show_zero {
        return None;
    }
    if n > max_count {
        Some(format!("{max_count}+"))
    } else {
        Some(n.to_string())
    }
}

/// OreUI pixel numeric & dot notification badge (standalone or anchored overlay).
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let t = theme();
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let rtl = t.signals.direction == Direction::Rtl;

    let count_prop = props.count;
    let max_prop = props.max_count;
    let dot_prop = props.dot;
    let label_prop = props.label;
    let show_zero_prop = props.show_zero;
    let tone_prop = props.tone;
    let bordered_prop = props.bordered;

    let status_danger_bg = t.semantic.status_danger_bg;
    let status_danger_fg = t.semantic.status_danger_fg;
    let primary_bg = t.semantic.primary.bg;
    let primary_fg = t.semantic.primary.fg;
    let info_bg = t.semantic.status_info_bg;
    let info_fg = t.semantic.status_info_fg;
    let warn_bg = t.semantic.status_warning_bg;
    let warn_fg = t.semantic.status_warning_fg;
    let realms_bg = t.semantic.realms.bg;
    let realms_fg = t.semantic.realms.fg;
    let neutral_bg = t.semantic.bg_surface_raised;
    let neutral_fg = t.semantic.text_primary;
    let border_col = t.semantic.border_default;
    let specular = t.component.input.track_highlight_overlay;
    let font_size = (11.0_f32 * scale).max(10.0);
    let badge_h = 20.0_f32 * scale;
    let dot_side = unit * 5.0;

    let resolve_bg = move || match tone_prop.get() {
        BadgeTone::Danger => status_danger_bg,
        BadgeTone::Primary => primary_bg,
        BadgeTone::Info => info_bg,
        BadgeTone::Warning => warn_bg,
        BadgeTone::Realms => realms_bg,
        BadgeTone::Neutral => neutral_bg,
    };
    let resolve_fg = move || match tone_prop.get() {
        BadgeTone::Danger => status_danger_fg,
        BadgeTone::Primary => primary_fg,
        BadgeTone::Info => info_fg,
        BadgeTone::Warning => warn_fg,
        BadgeTone::Realms => realms_fg,
        BadgeTone::Neutral => neutral_fg,
    };

    let resolved_text = move || {
        let lbl = label_prop.get();
        format_badge_text(
            count_prop.get(),
            max_prop.get(),
            show_zero_prop.get(),
            dot_prop.get(),
            lbl.as_deref(),
        )
    };

    let is_visible = move || resolved_text().is_some();

    let badge_pill = when(is_visible, move || {
        let is_dot = dot_prop.get();
        let pill = view()
            .relative()
            .flex_row()
            .items_center()
            .justify_center()
            .bg(resolve_bg)
            .border(move || px(if bordered_prop.get() { unit } else { 0.0 }))
            .border_color(border_col)
            .child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .h(px(unit))
                    .pointer_events(PointerEvents::None)
                    .bg(specular),
            );

        if is_dot {
            pill.w(px(dot_side)).h(px(dot_side))
        } else {
            pill.min_w(px(badge_h))
                .h(px(badge_h))
                .px(px(unit * 2.5))
                .child(
                    text(move || resolved_text().unwrap_or_default())
                        .text_color(resolve_fg)
                        .text_size(px(font_size))
                        .line_height(px(14.0 * scale))
                        .font_weight(FontWeight::BOLD),
                )
        }
    });

    let has_anchor = !props.children.get().is_empty();
    if has_anchor {
        let overlay_offset = -unit * 3.0;
        let mut badge_layer = view()
            .absolute()
            .top(px(overlay_offset))
            .z_index(2)
            .pointer_events(PointerEvents::None)
            .child(badge_pill);
        badge_layer = if rtl {
            badge_layer.left(px(overlay_offset))
        } else {
            badge_layer.right(px(overlay_offset))
        };

        view()
            .relative()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .optional_label(props.accessibility_label)
            .child(props.children)
            .child(badge_layer)
    } else {
        view()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .optional_label(props.accessibility_label)
            .child(badge_pill)
    }
}

/// Terminal (Cells) representation of [`Badge`].
pub fn terminal_badge_snapshot(
    count: Option<u32>,
    max_count: u32,
    dot: bool,
    label: Option<&str>,
) -> String {
    match format_badge_text(count, max_count, false, dot, label) {
        None => String::new(),
        Some(s) if dot => {
            let _ = s;
            "(●)".to_owned()
        }
        Some(s) => format!("({s})"),
    }
}
