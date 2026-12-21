//! `Dialog`: OreUI semantic modal dialog (`ore-modal`).
//!
//! Cross-platform form mapping (`docs/nsh-ui-development.md` §2):
//! - Desktop / GPUI: Centered modal over scrim in native `nsh_base::dialog()` portal
//!   with Focus Trap, focus restoration on close, and `Esc` / backdrop dismiss.
//! - Mobile: Native modal / responsive width over scrim with Android back dismiss.
//! - Web: `<dialog>` modal layer.
//! - Terminal: Unicode `╔═╗` double-line centered dialog box.

use nsh_base::terminal::is_terminal;
use nsh_core::{ModalAnimation, TransformOrigin, prelude::*};

use crate::{
    foundation::{
        BoxBorder,
        motion::{DURATION_OVERLAY_MS, play_fade_in, play_modal_center_pop},
        render_box,
    },
    theme::theme,
};

/// Pure Rust state machine for [`Dialog`] Focus Trap & `Esc` focus restoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogState {
    /// Whether the dialog is open.
    pub open: bool,
    /// Identifier of the trigger element to restore focus to on close.
    pub trigger_id: Option<String>,
    /// Focusable element IDs trapped inside the dialog.
    pub focusable_ids: Vec<String>,
    /// Active focused index inside `focusable_ids` while open.
    pub focus_index: usize,
}

impl DialogState {
    /// Create a closed dialog state machine.
    pub fn new(focusable_ids: Vec<String>) -> Self {
        Self {
            open: false,
            trigger_id: None,
            focusable_ids,
            focus_index: 0,
        }
    }

    /// Open the dialog from `trigger`, activating the Focus Trap on the first focusable node.
    pub fn open_from(&mut self, trigger: impl Into<String>) {
        self.open = true;
        self.trigger_id = Some(trigger.into());
        self.focus_index = 0;
    }

    /// Cycle focus inside the Focus Trap (`Tab`: `+1`, `Shift+Tab`: `-1`).
    /// Never escapes outside `focusable_ids` while open.
    pub fn trap_tab(&mut self, reverse: bool) -> Option<&str> {
        if !self.open || self.focusable_ids.is_empty() {
            return None;
        }
        let delta: isize = if reverse { -1 } else { 1 };
        let len = self.focusable_ids.len() as isize;
        self.focus_index = (self.focus_index as isize + delta).rem_euclid(len) as usize;
        self.focusable_ids.get(self.focus_index).map(String::as_str)
    }

    /// Close via `Esc` or dismiss action, returning the trigger ID that should regain focus.
    pub fn close(&mut self) -> Option<String> {
        self.open = false;
        self.trigger_id.take()
    }
}

/// Footer button arrangement for [`Dialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogFooterLayout {
    /// Gamepad-friendly Minecraft Bedrock default: each action button occupies its own full-width row.
    #[default]
    Stacked,
    /// Compact horizontal row aligned to the trailing edge.
    Inline,
}

/// Props for [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Whether the dialog is currently open (controlled).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Dialog heading title.
    pub title: Prop<Option<SharedString>>,
    /// Footer layout (`stacked` = 1 full-width button per row for gamepad navigation [default], `inline` = horizontal row).
    #[prop(default)]
    pub footer_layout: Prop<DialogFooterLayout>,
    /// Optional footer action slot (e.g. Confirm / Cancel buttons).
    pub footer: Prop<Option<Slot>>,
    /// Whether pressing `Esc` (or Android back) closes the dialog.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether clicking the scrim backdrop closes the dialog.
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Maximum dialog panel width in points (scaled by `ui_scale`).
    #[prop(default = 440.0)]
    pub max_width: Prop<f32>,
    /// Dialog body content (created lazily on each opening so repeated open/close never fails).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Emitted when open state changes (`Esc`, scrim tap, close button).
    #[args(open)]
    OpenChange(bool),
}

/// OreUI semantic modal dialog with native Focus Trap, `Esc` & scrim dismiss, and `ui_scale`.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let st = t.component.surface;
    let internal = signal(props.default_open.get());
    let open_prop = props.open;
    let is_open = move || open_prop.get().unwrap_or_else(|| internal.get());

    let title_prop = props.title;
    let footer_layout_prop = props.footer_layout;
    let footer_prop = props.footer;
    let close_esc = props.close_on_escape;
    let close_scrim = props.close_on_backdrop_press;
    let max_w_prop = props.max_width;
    let body_children = props.children;

    let text_primary = t.semantic.text_primary;
    let heading_size = t.semantic.font_size_heading;
    let body_size = t.semantic.font_size_body;
    let space_step = t.semantic.space_step;
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;

    let request_close = move || {
        internal.set(false);
        cx.emit(DialogEvent::OpenChange(false));
    };

    when(is_open, move || {
        if is_terminal() {
            let ttl = title_prop
                .get()
                .unwrap_or_else(|| SharedString::from("Dialog"));
            return nsh_base::dialog()
                .close_on_escape(move || close_esc.get())
                .on_cancel(move |_: &()| {
                    if close_esc.get() {
                        request_close();
                    }
                })
                .child(
                    view()
                        .flex_col()
                        .p(px(space_step))
                        .child(
                            text(terminal_dialog_snapshot(&ttl, &[], 36)).text_color(text_primary),
                        )
                        .child(body_children)
                        .child(footer_prop.get().map(Slot::element)),
                )
                .into_element();
        }

        // Centered Modal motion: disable host bottom-slide (`ModalAnimation::None`), fade the dark
        // scrim in, and pop the modal panel strictly from the center of the window (`scale 0.85 -> 1.0`).
        let reduced = t.signals.reduced_motion;
        let scrim_opacity = animated_value(1.0);
        let panel_opacity = animated_value(1.0);
        let panel_scale = animated_value(1.0);
        play_fade_in(&scrim_opacity, DURATION_OVERLAY_MS, reduced);
        play_modal_center_pop(&panel_opacity, &panel_scale, reduced);

        let panel = view()
            .relative()
            .flex_col()
            .w_full()
            .max_w(move || px(max_w_prop.get() * scale))
            .bg(ot.panel_bg)
            .border(px(st.border_width))
            .border_color(ot.panel_border)
            .transform_origin(TransformOrigin::CENTER)
            .bind_opacity(&panel_opacity)
            .bind_scale(&panel_scale)
            // Stop backdrop press from bubbling through the dialog panel itself.
            .on_press(move |_: &()| {})
            .child(when(
                move || title_prop.get().is_some(),
                move || {
                    view()
                        .relative()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .w_full()
                        .px(px(space_step * 10.0))
                        .py(px(space_step * 3.5))
                        .bg(st.bg_raised)
                        .border_b(px(st.border_width))
                        .border_color(st.divider)
                        .child(
                            text(move || title_prop.get().unwrap_or_default())
                                .text_color(text_primary)
                                .text_size(px(heading_size))
                                .line_height(px(24.0 * scale))
                                .font_weight(FontWeight::BOLD),
                        )
                        .child(
                            view()
                                .absolute()
                                .right(px(space_step * 2.0))
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .flex_row()
                                .items_center()
                                .child(
                                    nsh_base::button()
                                        .cursor_pointer()
                                        .accessibility_label(SharedString::from("Close"))
                                        .on_press(move |_: &()| request_close())
                                        .child(
                                            view()
                                                .px(px(unit * 2.5))
                                                .py(px(unit * 1.5))
                                                .child(
                                                    text("✕")
                                                        .text_color(text_primary)
                                                        .text_size(px(body_size)),
                                                ),
                                        ),
                                ),
                        )
                },
            ))
            .child(
                view()
                    .flex_col()
                    .w_full()
                    .px(px(space_step * 5.0))
                    .py(px(space_step * 5.0))
                    .gap(px(space_step * 3.0))
                    .bg(ot.menu_bg)
                    .child(body_children),
            )
            .child(when(
                move || footer_prop.get().is_some(),
                move || {
                    let base = view()
                        .w_full()
                        .px(px(space_step * 4.0))
                        .py(px(space_step * 3.5))
                        .bg(st.bg_raised)
                        .border_t(px(st.border_width))
                        .border_color(st.divider)
                        .gap(px(space_step * 2.5));
                    let positioned = match footer_layout_prop.get() {
                        DialogFooterLayout::Stacked => base.flex_col().items_stretch(),
                        DialogFooterLayout::Inline => base.flex_row().items_center().justify_end(),
                    };
                    positioned.child(footer_prop.get().map(Slot::element))
                },
            ));

        nsh_base::dialog()
            .animation(ModalAnimation::None)
            .auto_focus(true)
            .close_on_escape(move || close_esc.get())
            .close_on_backdrop_press(move || close_scrim.get())
            .on_cancel(move |_: &()| {
                if close_esc.get() {
                    request_close();
                }
            })
            .on_close(move |_: &()| request_close())
            .child(
                view()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h_full()
                    .p(px(space_step * 4.0))
                    .bg(ot.scrim)
                    .bind_opacity(&scrim_opacity)
                    .on_press(move |_: &()| {
                        if close_scrim.get() {
                            request_close();
                        }
                    })
                    .child(panel),
            )
            .into_element()
    })
}

/// Terminal (Cells) representation of [`Dialog`] using Unicode `╔═╗` double-line border.
pub fn terminal_dialog_snapshot(title: &str, body: &[&str], width: usize) -> String {
    render_box(Some(title), body, BoxBorder::Double, width)
}
