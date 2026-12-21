//! `Avatar`: Official Minecraft Bedrock 1.27 pixel player avatar with status badge.
//!
//! Matches `menus-atlas` (`online-badge` `#6CC349`, `away-badge` `#D3791F`, `party-badge` `#2E6BE5`
//! framed with a crisp `2px` `#FFFFFF` border) over a sharp `0px`-radius pixel avatar frame.

use nsh_core::prelude::*;

use crate::{foundation::Size, theme::theme};

/// Presence status indicator shown in the bottom-right corner of [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AvatarStatus {
    /// No status indicator.
    #[default]
    None,
    /// Online (`#6CC349` green badge).
    Online,
    /// Away / idle (`#D3791F` amber badge).
    Away,
    /// In party / multiplayer session (`#2E6BE5` blue badge).
    Party,
    /// Offline (`#8C8D90` gray badge).
    Offline,
}

/// Props for [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// Player / entity name (used to derive initials fallback & accessibility label).
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Explicit initials override (e.g. `"ST"` for Steve).
    pub initials: Prop<Option<SharedString>>,
    /// Avatar dimension preset (`sm` = 32pt, `md` = 44pt, `lg` = 56pt).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Presence status badge (`none` | `online` | `away` | `party` | `offline`).
    #[prop(default)]
    pub status: Prop<AvatarStatus>,
    /// Optional custom avatar visual (e.g. pixel portrait or image element).
    pub children: Prop<Children>,
}

/// Official Bedrock 1.27 sharp-cornered pixel avatar with optional presence badge.
#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;

    let name_prop = props.name;
    let initials_prop = props.initials;
    let size_prop = props.size;
    let status_prop = props.status;

    let side_fn = move || match size_prop.get() {
        Size::Sm => 32.0_f32 * scale,
        Size::Md => 44.0_f32 * scale,
        Size::Lg => 56.0_f32 * scale,
    };
    let badge_side_fn = move || match size_prop.get() {
        Size::Sm => 10.0_f32 * scale,
        Size::Md => 12.0_f32 * scale,
        Size::Lg => 14.0_f32 * scale,
    };

    let bg_fill = t.semantic.neutral.bg;
    let border_col = st.border;
    let fg_col = t.semantic.text_primary;
    let sm_font = t.semantic.font_size_sm;
    let body_font = t.semantic.font_size_body;

    let badge_border = st.badge_border;
    let badge_online = st.badge_online;
    let badge_away = st.badge_away;
    let badge_party = st.badge_party;
    let badge_offline = st.badge_offline;

    let fallback_text = move || {
        if let Some(init) = initials_prop.get() {
            return init;
        }
        let n = name_prop.get();
        let chars: String = n
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .take(2)
            .collect::<String>()
            .to_uppercase();
        if chars.is_empty() {
            SharedString::from("?")
        } else {
            SharedString::from(chars)
        }
    };

    let badge_color = move || match status_prop.get() {
        AvatarStatus::Online => badge_online,
        AvatarStatus::Away => badge_away,
        AvatarStatus::Party => badge_party,
        AvatarStatus::Offline | AvatarStatus::None => badge_offline,
    };

    let frame = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .w(move || px(side_fn()))
        .h(move || px(side_fn()))
        .bg(bg_fill)
        .border(px(unit))
        .border_color(border_col)
        .flex_shrink_0()
        .child(
            text(fallback_text)
                .text_color(fg_col)
                .text_size(move || {
                    px(match size_prop.get() {
                        Size::Sm => sm_font,
                        Size::Md | Size::Lg => body_font,
                    })
                })
                .font_weight(FontWeight::BOLD),
        )
        .child(props.children);

    view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .w(move || px(side_fn()))
        .h(move || px(side_fn()))
        .optional_label(move || {
            let n = name_prop.get();
            if n.is_empty() { None } else { Some(n) }
        })
        .child(frame)
        .child(when(
            move || status_prop.get() != AvatarStatus::None,
            move || {
                view()
                    .absolute()
                    .bottom(px(-unit))
                    .right(px(-unit))
                    .w(move || px(badge_side_fn()))
                    .h(move || px(badge_side_fn()))
                    .bg(badge_color)
                    .border(px(unit))
                    .border_color(badge_border)
            },
        ))
}

/// Terminal (Cells) representation of [`Avatar`].
pub fn terminal_avatar_snapshot(name: &str, status: AvatarStatus) -> String {
    let init: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let dot = match status {
        AvatarStatus::None => "",
        AvatarStatus::Online => "●",
        AvatarStatus::Away => "◐",
        AvatarStatus::Party => "◆",
        AvatarStatus::Offline => "○",
    };
    format!("[{init}]{dot}")
}
