//! `Toast`: OreUI non-blocking notification banner (`ore-toast`).
//!
//! Features:
//! - 100% reactive `tone`, `title`, `description`, and `open`.
//! - Optional `action` slot (e.g. Undo / Retry button) and directional translucent bevel.
//! - Degrades to a crisp rounded box banner on Terminal.

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, motion::play_toast_enter, render_box},
    theme::theme,
};

/// Semantic status tone for [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToastTone {
    /// Informational notification.
    #[default]
    Info,
    /// Success confirmation.
    Success,
    /// Warning notice.
    Warning,
    /// Error / danger alert.
    Danger,
}

/// Props for [`Toast`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastProps {
    /// Short title for the toast notification.
    pub title: Prop<SharedString>,
    /// Optional supporting description text.
    pub description: Prop<Option<SharedString>>,
    /// Semantic status tone (reactive).
    #[prop(default)]
    pub tone: Prop<ToastTone>,
    /// Optional inline action slot (e.g. Retry / Undo button).
    pub action: Prop<Option<Slot>>,
    /// Whether the toast is visible.
    #[prop(default = true)]
    pub open: Prop<bool>,
}

/// Events emitted by [`Toast`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastEvent {
    /// Emitted when the user dismisses the toast.
    Dismiss,
}

/// OreUI pixel toast notification with reactive tone and optional action slot.
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    let t = theme();
    let s = &t.semantic;
    let is_open = props.open;
    let title = props.title;
    let description = props.description;
    let tone_prop = props.tone;
    let action_prop = props.action;

    let info_pair = (s.status_info_bg, s.status_info_fg);
    let ok_pair = (s.status_success_bg, s.status_success_fg);
    let warn_pair = (s.status_warning_bg, s.status_warning_fg);
    let err_pair = (s.status_danger_bg, s.status_danger_fg);

    let resolve_bg = move || match tone_prop.get() {
        ToastTone::Info => info_pair.0,
        ToastTone::Success => ok_pair.0,
        ToastTone::Warning => warn_pair.0,
        ToastTone::Danger => err_pair.0,
    };
    let resolve_fg = move || match tone_prop.get() {
        ToastTone::Info => info_pair.1,
        ToastTone::Success => ok_pair.1,
        ToastTone::Warning => warn_pair.1,
        ToastTone::Danger => err_pair.1,
    };

    let unit = s.unit;
    let scale = s.ui_scale;
    let reduced = t.signals.reduced_motion;
    let pad = s.space_step * 3.0;
    let border_color = s.border_default;
    let hl_tl = t.component.input.track_highlight_overlay;
    let font_body = s.font_size_body;
    let font_sm = s.font_size_sm;

    when(
        move || is_open.get(),
        move || {
            let toast_opacity = animated_value(1.0);
            let toast_y = animated_value(0.0);
            play_toast_enter(&toast_opacity, &toast_y, -12.0 * scale, reduced);

            let body = view()
                .flex_1()
                .flex_col()
                .gap(px(unit))
                .child(
                    text(move || title.get())
                        .text_color(resolve_fg)
                        .text_size(px(font_body))
                        .line_height(px(20.0 * scale))
                        .font_weight(FontWeight::BOLD),
                )
                .child(when(
                    move || description.get().is_some(),
                    move || {
                        text(move || description.get().unwrap_or_default())
                            .text_color(resolve_fg)
                            .text_size(px(font_sm))
                            .line_height(px(20.0 * scale))
                    },
                ));

            let trailing = view()
                .flex_row()
                .items_center()
                .gap(px(unit * 4.0))
                .flex_shrink_0()
                .child(action_prop.get().map(Slot::element))
                .child(
                    nsh_base::button()
                        .cursor_pointer()
                        .accessibility_label(SharedString::from("Dismiss"))
                        .on_press(move |_: &()| cx.emit(ToastEvent::Dismiss))
                        .child(
                            view()
                                .px(px(unit * 2.0))
                                .py(px(unit))
                                .child(text("✕").text_color(resolve_fg)),
                        ),
                );

            view()
                .relative()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .gap(px(unit * 4.0))
                .p(px(pad))
                .bg(resolve_bg)
                .border(px(unit))
                .border_color(border_color)
                .bind_opacity(&toast_opacity)
                .bind_translate_y(&toast_y)
                .child(body)
                .child(trailing)
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .h(px(unit))
                        .pointer_events(PointerEvents::None)
                        .bg(hl_tl),
                )
        },
    )
}

/// Terminal (Cells) representation of [`Toast`].
pub fn terminal_toast_snapshot(tone: ToastTone, title: &str, width: usize) -> String {
    let prefix = match tone {
        ToastTone::Info => "INFO",
        ToastTone::Success => "OK",
        ToastTone::Warning => "WARN",
        ToastTone::Danger => "ERR",
    };
    render_box(Some(prefix), &[title], BoxBorder::Rounded, width)
}
