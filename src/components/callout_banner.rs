//! `CalloutBanner`: Official Minecraft Bedrock 1.27 inline notice banner (`calloutBanner`).
//!
//! Matches `menus-theme` / `menus-atlas` (`calloutBanner_default`):
//! - `#313233` (`GRAY_80`) dark fill + `2px` `#1E1E1F` outer border + `2px` `rgba(0,0,0,0.2)`
//!   right/bottom pixel drop shadow.
//! - Semantic tone accent bar (`Info` / `Success` / `Warning` / `Danger` / `Neutral`), title +
//!   description, optional `action` slot, and optional separated dismiss button (`#48494A` fill +
//!   `2px` left divider border matching `--calloutBannerClearButton*`).

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, render_box},
    theme::theme,
};

/// Semantic tone of a [`CalloutBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BannerTone {
    /// Neutral dark banner.
    #[default]
    Neutral,
    /// Informative blue accent.
    Info,
    /// Success green accent.
    Success,
    /// Warning amber accent.
    Warning,
    /// Critical / error red accent.
    Danger,
}

/// Props for [`CalloutBanner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalloutBannerProps {
    /// Banner tone (`neutral` | `info` | `success` | `warning` | `danger`).
    #[prop(default)]
    pub tone: Prop<BannerTone>,
    /// Banner heading text.
    pub title: Prop<SharedString>,
    /// Optional supporting description text.
    pub description: Prop<Option<SharedString>>,
    /// Whether the banner is visible.
    #[prop(default = true)]
    pub open: Prop<bool>,
    /// Whether a separated clear/dismiss button (`✕`) is rendered on the right.
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Optional trailing inline action slot (e.g., `Button`).
    pub action: Prop<Option<Slot>>,
}

/// Events emitted by [`CalloutBanner`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalloutBannerEvent {
    /// Emitted when the user presses the dismiss button.
    Dismiss,
}

/// Official Bedrock 1.27 inline `CalloutBanner` with pixel drop shadow and separated clear button.
#[component]
pub fn CalloutBanner(props: CalloutBannerProps, cx: Scope<CalloutBannerEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let tone_prop = props.tone;
    let title_prop = props.title;
    let desc_prop = props.description;
    let open_prop = props.open;
    let dismiss_prop = props.dismissible;
    let action_prop = props.action;

    let panel_bg = st.bg_raised;
    let border_col = st.border;
    let drop_shadow = st.drop_shadow;
    let clear_bg = t.semantic.neutral.bg;
    let clear_hover = t.semantic.neutral.bg_hover;
    let clear_press = t.semantic.neutral.bg_pressed;
    let text_primary = t.semantic.text_primary;
    let text_secondary = t.semantic.text_secondary;
    let font_body = t.semantic.font_size_body;
    let font_sm = t.semantic.font_size_sm;

    let tone_neutral = t.semantic.neutral.highlight;
    let tone_info = t.semantic.status_info_bg;
    let tone_success = t.semantic.status_success_bg;
    let tone_warn = t.semantic.status_warning_bg;
    let tone_danger = t.semantic.status_danger_bg;

    let accent_color = move || match tone_prop.get() {
        BannerTone::Neutral => tone_neutral,
        BannerTone::Info => tone_info,
        BannerTone::Success => tone_success,
        BannerTone::Warning => tone_warn,
        BannerTone::Danger => tone_danger,
    };

    let clear_hovered = signal(false);
    let clear_pressed = signal(false);

    when(
        move || open_prop.get(),
        move || {
            let icon_badge = view()
                .flex_row()
                .items_center()
                .justify_center()
                .w(px(22.0 * scale))
                .h(px(22.0 * scale))
                .flex_shrink_0()
                .bg(accent_color)
                .border(px(unit))
                .border_color(border_col)
                .child(
                    text(move || match tone_prop.get() {
                        BannerTone::Neutral => "•",
                        BannerTone::Info => "i",
                        BannerTone::Success => "✓",
                        BannerTone::Warning => "!",
                        BannerTone::Danger => "×",
                    })
                    .text_color(text_primary)
                    .text_size(px(font_sm))
                    .font_weight(FontWeight::BOLD),
                );

            let copy = view()
                .flex_1()
                .flex_col()
                .gap(px(unit))
                .child(
                    text(move || title_prop.get())
                        .text_color(text_primary)
                        .text_size(px(font_body))
                        .line_height(px(20.0 * scale))
                        .font_weight(FontWeight::BOLD),
                )
                .child(when(
                    move || desc_prop.get().is_some(),
                    move || {
                        text(move || desc_prop.get().unwrap_or_default())
                            .text_color(text_secondary)
                            .text_size(px(font_sm))
                            .line_height(px(20.0 * scale))
                    },
                ));

            let content_row = view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(space_step * 3.0))
                .py(px(space_step * 2.5))
                .gap(px(space_step * 3.0))
                .child(icon_badge)
                .child(copy)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .child(action_prop.get().map(Slot::element)),
                );

            let banner_box = view()
                .relative()
                .flex_row()
                .items_stretch()
                .w_full()
                .bg(panel_bg)
                .border(px(unit))
                .border_color(border_col)
                // Left semantic accent stripe
                .child(
                    view()
                        .w(px(unit * 2.0))
                        .flex_shrink_0()
                        .bg(accent_color),
                )
                .child(content_row)
                .child(when(
                    move || dismiss_prop.get(),
                    move || {
                        nsh_base::button()
                            .cursor_pointer()
                            .accessibility_label(SharedString::from("Dismiss banner"))
                            .on_mouse_enter(move |_: &MouseEvent| clear_hovered.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| {
                                clear_hovered.set(false);
                                clear_pressed.set(false);
                            })
                            .on_press_down(move |_: &()| clear_pressed.set(true))
                            .on_press_up(move |_: &()| clear_pressed.set(false))
                            .on_press(move |_: &()| {
                                clear_pressed.set(false);
                                cx.emit(CalloutBannerEvent::Dismiss);
                            })
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .h_full()
                                    .px(px(space_step * 3.0))
                                    .border_l(px(unit))
                                    .border_color(border_col)
                                    .bg(move || {
                                        if clear_pressed.get() {
                                            clear_press
                                        } else if clear_hovered.get() {
                                            clear_hover
                                        } else {
                                            clear_bg
                                        }
                                    })
                                    .child(
                                        text("✕")
                                            .text_color(text_primary)
                                            .text_size(px(font_sm)),
                                    ),
                            )
                    },
                ));

            // Official `calloutBanner_default` 2px right & bottom `rgba(0,0,0,0.2)` pixel shadow
            view()
                .relative()
                .flex_col()
                .w_full()
                .pr(px(unit))
                .pb(px(unit))
                .child(
                    view()
                        .absolute()
                        .top(px(unit))
                        .left(px(unit))
                        .right(px(0.0))
                        .bottom(px(0.0))
                        .pointer_events(PointerEvents::None)
                        .bg(drop_shadow),
                )
                .child(banner_box)
        },
    )
}

/// Terminal (Cells) representation of [`CalloutBanner`].
pub fn terminal_callout_banner_snapshot(tone: BannerTone, title: &str, width: usize) -> String {
    let prefix = match tone {
        BannerTone::Neutral => "NOTE",
        BannerTone::Info => "INFO",
        BannerTone::Success => "OK",
        BannerTone::Warning => "WARN",
        BannerTone::Danger => "ALERT",
    };
    render_box(Some(prefix), &[title], BoxBorder::Single, width)
}
