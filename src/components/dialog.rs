//! `Dialog`: Official Minecraft Bedrock 1.27 OreUI modal dialog (`ore-modal`).
//!
//! Visual anatomy (aligned 1:1 to Bedrock 1.27 official modals + NSH 0.11 conventions):
//! - **Outer frame**: `2px` (`1u`) `#1E1E1F` dark pixel outline + `4px` pixel drop-shadow strip
//!   centered over a `70%` black scrim (`rgba(0,0,0,0.70)`), defaulting to `476pt` (`47.6rem`)
//!   scaled by `ui_scale` (`Sm = 380pt`, `Md = 476pt`, `Lg = 600pt`, or explicit `max_width`).
//! - **Header chrome** (`#48494A` `GRAY_70` in Dark): elevated mid-gray bar framed by a `2px`
//!   inner pixel bevel (bright top/left/right highlight + crisp bottom highlight directly above
//!   the `2px` `#1E1E1F` divider), supporting centered (`Center`) or start-aligned (`Start`)
//!   headings, an optional `leading` slot (e.g. lock badge), and a procedural `7×7` pixel-art
//!   close button (`✕`) with full `Hover / Pressed / Focused` states and `>= 44pt` mobile hit target.
//! - **Body tray** (`#313233` `GRAY_80` in Dark): deeper recessed surface creating clear contrast
//!   against the mid-gray header & footer, with optional `description` copy and lazy `children`.
//! - **Footer bar**:
//!   - `Stacked` (default, gamepad-first): mid-gray `#48494A` chrome with `2px` inner bevel where
//!     each action button occupies a full-width row (`12pt` gap).
//!   - `Inline`: mid-gray `#48494A` chrome with trailing-aligned horizontal actions.
//!   - `Split`: sunken `#242425` metadata strip (`justify-between`, e.g. Achievement Gamerscore bar).
//! - **Motion & A11y**: Bidirectional center pop (`scale 0.90 -> 1.0` enter / `1.0 -> 0.94` exit)
//!   and scrim fade, `ReducedMotion` `0ms` instant snap, native `nsh_base::dialog()` Focus Trap,
//!   `AccessibilityRole::Dialog` / `AlertDialog`, non-focusable hidden backdrop, and trigger focus
//!   restoration on close.
//! - **Terminal (Cells)**: Unicode `╔═╗` double-line centered dialog box.

use std::time::Duration;

use nsh_base::terminal::is_terminal;
use nsh_core::{
    AccessibilityRole, Color, ModalAnimation, TransformOrigin,
    element::{is_desktop, set_timeout},
    prelude::*,
};

use crate::{
    foundation::{
        BoxBorder, MIN_TOUCH_TARGET_PT,
        motion::{
            DURATION_EXPAND_MS, DURATION_FOCUS_MS, DURATION_MODAL_EXIT_MS, DURATION_OVERLAY_MS,
            DURATION_PRESS_MS, EASING_SPRING_BOUNCE, play_fade_in, play_modal_center_exit,
            play_modal_center_pop,
        },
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

/// Official Bedrock 1.27 modal width presets (scaled uniformly by `ui_scale`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogSize {
    /// Compact alert / confirmation dialog (`380pt`).
    Sm,
    /// Official Bedrock 1.27 standard modal (`476pt` / `47.6rem`, default).
    #[default]
    Md,
    /// Wide detail / form / promo modal (`600pt`).
    Lg,
}

impl DialogSize {
    /// Unscaled maximum width in points for this preset.
    pub const fn max_width_pt(self) -> f32 {
        match self {
            Self::Sm => 380.0,
            Self::Md => 476.0,
            Self::Lg => 600.0,
        }
    }
}

/// Semantic ARIA / platform role for [`Dialog`] (matching NSH 0.11 `Dialog`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogRole {
    /// Standard modal dialog (`AccessibilityRole::Dialog`, default).
    #[default]
    Dialog,
    /// Urgent / destructive confirmation dialog (`AccessibilityRole::AlertDialog`).
    AlertDialog,
}

impl From<DialogRole> for AccessibilityRole {
    fn from(role: DialogRole) -> Self {
        match role {
            DialogRole::Dialog => AccessibilityRole::Dialog,
            DialogRole::AlertDialog => AccessibilityRole::AlertDialog,
        }
    }
}

/// Header title alignment for [`Dialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogHeaderAlign {
    /// Centered heading with symmetric right close button (official confirm modal default).
    #[default]
    Center,
    /// Start-aligned heading with optional leading icon (e.g. Achievement detail modal).
    Start,
}

/// Footer bar layout & chrome style for [`Dialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogFooterLayout {
    /// Gamepad-friendly Minecraft Bedrock default: mid-gray `#48494A` bar where each action
    /// button occupies its own full-width row.
    #[default]
    Stacked,
    /// Mid-gray `#48494A` bar with compact horizontal actions aligned to the trailing edge.
    Inline,
    /// Sunken `#242425` metadata / status strip aligned `space-between` (e.g. Achievement footer).
    Split,
}

/// Props for [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Whether the dialog is currently open (controlled).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Dialog heading title (omit along with `leading` for headerless Promo / Hero modals).
    pub title: Prop<Option<SharedString>>,
    /// Optional concise body description rendered with OreUI body typography and exposed as
    /// `accessibilityDescription` to screen readers.
    pub description: Prop<Option<SharedString>>,
    /// Optional leading header slot (e.g. pixel lock badge or icon tile).
    pub leading: Prop<Option<Slot>>,
    /// Header alignment (`center` [default] | `start`).
    #[prop(default)]
    pub header_align: Prop<DialogHeaderAlign>,
    /// Whether to show the procedural pixel-art `✕` close button in the header (default `true`).
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// Preset dialog width (`sm` = 380pt, `md` = 476pt [official Bedrock default], `lg` = 600pt).
    #[prop(default)]
    pub size: Prop<DialogSize>,
    /// Optional explicit maximum dialog width in points (scaled by `ui_scale`; overrides `size`).
    pub max_width: Prop<Option<f32>>,
    /// Accessibility role (`dialog` [default] | `alertDialog` for destructive confirmations).
    #[prop(default)]
    pub role: Prop<DialogRole>,
    /// Footer layout (`stacked` [default] | `inline` | `split`).
    #[prop(default)]
    pub footer_layout: Prop<DialogFooterLayout>,
    /// Removes default body padding so split pinned-header + flush `ScrollArea` layouts
    /// clip cleanly against the modal's top header and bottom footer seams (default `false`).
    #[prop(default)]
    pub body_flush: Prop<bool>,
    /// Optional footer action / metadata slot.
    pub footer: Prop<Option<Slot>>,
    /// Whether opening gives keyboard focus to the first focusable control (default `true`).
    #[prop(default = true)]
    pub auto_focus: Prop<bool>,
    /// Whether pressing `Esc` (or Android back) closes the dialog (default `true`).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether clicking the dimmed scrim backdrop closes the dialog (default `true`).
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Accessible dialog label override (defaults to `title`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Accessible dialog description override (defaults to `description`).
    pub accessibility_description: Prop<Option<SharedString>>,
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

/// Resolve effective unscaled maximum width (in points) for a [`Dialog`].
pub fn resolve_dialog_max_width(size: DialogSize, max_width: Option<f32>) -> f32 {
    max_width.unwrap_or_else(|| size.max_width_pt()).max(240.0)
}

/// Procedural `7×7` pixel-art close (`✕`) icon matching Minecraft Bedrock 1.27's crisp
/// diagonal stair-stepped glyph (zero blurry system-font anti-aliasing at any `ui_scale`).
fn pixel_close_icon(unit: f32, color: Color) -> View {
    const PIXELS: [(u8, u8); 13] = [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (4, 4),
        (5, 5),
        (6, 6),
        (6, 0),
        (5, 1),
        (4, 2),
        (2, 4),
        (1, 5),
        (0, 6),
    ];
    let mut icon = view()
        .relative()
        .w(px(unit * 7.0))
        .h(px(unit * 7.0))
        .pointer_events(PointerEvents::None);
    for (col, row) in PIXELS {
        icon = icon.child(
            view()
                .absolute()
                .left(px(f32::from(col) * unit))
                .top(px(f32::from(row) * unit))
                .w(px(unit))
                .h(px(unit))
                .bg(color),
        );
    }
    icon
}

/// Helper: attach a 4-edge `1u` (`2px * ui_scale`) translucent/opaque inner pixel bevel overlay.
fn with_inner_bevel(
    container: View,
    unit: f32,
    top: Option<Color>,
    left: Option<Color>,
    right: Option<Color>,
    bottom: Option<Color>,
) -> View {
    let mut out = container;
    if let Some(c) = top {
        out = out.child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(c),
        );
    }
    if let Some(c) = left {
        out = out.child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(c),
        );
    }
    if let Some(c) = right {
        out = out.child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(c),
        );
    }
    if let Some(c) = bottom {
        out = out.child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(c),
        );
    }
    out
}

/// Official Minecraft Bedrock 1.27 modal dialog with 3-zone layered bevel chrome, procedural
/// pixel-art close button, bidirectional center-pop animation, native NSH 0.11 Focus Trap,
/// `AlertDialog` role support, and `ui_scale` scaling.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let st = t.component.surface;
    let bt = t.component.button;
    let reduced = t.signals.reduced_motion;
    let desktop = is_desktop();

    let initial_open = props.open.get().unwrap_or_else(|| props.default_open.get());
    let internal = signal(props.default_open.get());
    let mounted = signal(initial_open);
    let closing = signal(false);
    let anim_gen = signal(0_u64);

    let open_prop = props.open;
    let title_prop = props.title;
    let desc_prop = props.description;
    let leading_prop = props.leading;
    let header_align_prop = props.header_align;
    let show_close_prop = props.show_close_button;
    let size_prop = props.size;
    let max_w_prop = props.max_width;
    let body_flush_prop = props.body_flush;
    let role_prop = props.role;
    let footer_layout_prop = props.footer_layout;
    let footer_prop = props.footer;
    let auto_focus_prop = props.auto_focus;
    let close_esc = props.close_on_escape;
    let close_scrim = props.close_on_backdrop_press;
    let a11y_label_prop = props.accessibility_label;
    let a11y_desc_prop = props.accessibility_description;
    let body_children = props.children;

    let text_primary = t.semantic.text_primary;
    let heading_size = t.semantic.font_size_heading;
    let body_size = t.semantic.font_size_body;
    let space_step = t.semantic.space_step;
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let scrim_opacity = animated_value(if initial_open { 1.0 } else { 0.0 });
    let panel_opacity = animated_value(if initial_open { 1.0 } else { 0.0 });
    let panel_scale = animated_value(1.0);

    let is_open = move || open_prop.get().unwrap_or_else(|| internal.get());

    let request_close = move || {
        if closing.get_untracked() {
            return;
        }
        internal.set(false);
        cx.emit(DialogEvent::OpenChange(false));
    };

    // Coordinate mount lifecycle with bidirectional enter/exit animations (mirroring `Drawer`
    // and NSH 0.11 `Sheet`). Mid-exit re-opening cancels the pending unmount and reverses cleanly.
    effect(move || {
        let open = is_open();
        if open {
            let next_gen = anim_gen.get_untracked().wrapping_add(1);
            anim_gen.set(next_gen);
            let was_mounted = mounted.get_untracked();
            closing.set(false);

            if !was_mounted {
                mounted.set(true);
                if !is_terminal() {
                    play_fade_in(&scrim_opacity, DURATION_OVERLAY_MS, reduced);
                    play_modal_center_pop(&panel_opacity, &panel_scale, reduced);
                }
            } else if !is_terminal() {
                if reduced {
                    scrim_opacity.set(1.0);
                    panel_opacity.set(1.0);
                    panel_scale.set(1.0);
                } else {
                    let _ = scrim_opacity.timing(1.0, DURATION_OVERLAY_MS, Easing::EaseOut);
                    let _ = panel_opacity.timing(1.0, DURATION_EXPAND_MS, Easing::EaseOut);
                    let _ = panel_scale.timing(1.0, DURATION_OVERLAY_MS, EASING_SPRING_BOUNCE);
                }
            }
        } else if mounted.get_untracked() && !closing.get_untracked() {
            if reduced || is_terminal() {
                mounted.set(false);
                return;
            }
            let close_gen = anim_gen.get_untracked().wrapping_add(1);
            anim_gen.set(close_gen);
            closing.set(true);
            play_modal_center_exit(&scrim_opacity, &panel_opacity, &panel_scale, reduced);
            drop(set_timeout(
                Duration::from_millis(DURATION_MODAL_EXIT_MS as u64 + 16),
                move || {
                    if anim_gen.get_untracked() == close_gen && !is_open() {
                        closing.set(false);
                        mounted.set(false);
                    }
                },
            ));
        }
    });

    when(
        move || mounted.get(),
        move || {
            let resolved_label = move || a11y_label_prop.get().or_else(|| title_prop.get());
            let resolved_desc = move || a11y_desc_prop.get().or_else(|| desc_prop.get());

            if is_terminal() {
                let ttl = title_prop
                    .get()
                    .unwrap_or_else(|| SharedString::from("Dialog"));
                let desc_opt = desc_prop.get();
                let desc_lines: Vec<&str> = desc_opt.iter().map(|s| s.as_str()).collect();
                return nsh_base::dialog()
                    .role(AccessibilityRole::from(role_prop.get()))
                    .optional_label(resolved_label)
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
                                text(terminal_dialog_snapshot(&ttl, &desc_lines, 40))
                                    .text_color(text_primary),
                            )
                            .child(body_children)
                            .child(footer_prop.get().map(Slot::element)),
                    )
                    .into_element();
            }

            let has_header = move || title_prop.get().is_some() || leading_prop.get().is_some();
            let has_footer = move || footer_prop.get().is_some();

            // Procedural pixel-art close button (`✕`) with full Hover/Pressed/Focused states.
            let close_hit = if desktop {
                (36.0 * scale).max(32.0)
            } else {
                (44.0 * scale).max(MIN_TOUCH_TARGET_PT)
            };
            let close_btn = move || {
                let hovered = signal(false);
                let pressed = signal(false);
                let focused = signal(false);

                let face = view()
                    .relative()
                    .w(px(close_hit))
                    .h(px(close_hit))
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .bg(move || {
                        if pressed.get() {
                            ot.modal_close_press_bg
                        } else if hovered.get() {
                            ot.modal_close_hover_bg
                        } else {
                            transparent
                        }
                    })
                    .transition_colors()
                    .duration(DURATION_PRESS_MS)
                    .ease_out()
                    .border(px(unit))
                    .border_color(move || {
                        if crate::foundation::is_focus_ring_visible(focused) {
                            bt.focus_ring
                        } else if hovered.get() && !pressed.get() {
                            ot.modal_bevel_tl
                        } else {
                            transparent
                        }
                    })
                    .transition_colors()
                    .duration(DURATION_FOCUS_MS)
                    .ease_out()
                    .child(pixel_close_icon(unit, ot.modal_close_fg));

                crate::foundation::bind_component_focus(nsh_base::button(), focused, || false)
                    .cursor_pointer()
                    .accessibility_label(SharedString::from("Close"))
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| {
                        hovered.set(false);
                        pressed.set(false);
                    })
                    .on_press_down(move |_: &()| pressed.set(true))
                    .on_press_up(move |_: &()| pressed.set(false))
                    .on_press(move |_: &()| {
                        pressed.set(false);
                        request_close();
                    })
                    .child(face)
            };

            // Zone 1: Mid-gray `#48494A` header chrome with 4-edge inner pixel bevel + `#1E1E1F` bottom seam.
            let header = when(has_header, move || {
                let align = header_align_prop.get();
                let show_close = show_close_prop.get();

                let content = match align {
                    DialogHeaderAlign::Center => {
                        let side_pad = if show_close {
                            space_step * 12.0
                        } else {
                            space_step * 5.0
                        };
                        view()
                            .relative()
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .w_full()
                            .px(px(side_pad))
                            .gap(px(space_step * 2.5))
                            .style_with(move |s| {
                                let compact = !desktop && window().height.0 < 540.0;
                                let min_h = if compact { 44.0 } else { 56.0 } * scale;
                                let py_pad = if compact {
                                    space_step * 1.5
                                } else {
                                    space_step * 3.5
                                };
                                s.min_h(px(min_h)).py(px(py_pad))
                            })
                            .child(when(
                                move || leading_prop.get().is_some(),
                                move || leading_prop.get().map(Slot::element),
                            ))
                            .child(when(
                                move || title_prop.get().is_some(),
                                move || {
                                    text(move || title_prop.get().unwrap_or_default())
                                        .text_color(text_primary)
                                        .text_size(px(heading_size))
                                        .line_height(px(24.0 * scale))
                                        .font_weight(FontWeight::BOLD)
                                },
                            ))
                            .child(when(
                                move || show_close_prop.get(),
                                move || {
                                    view()
                                        .absolute()
                                        .right(px(space_step * 2.5))
                                        .top(px(0.0))
                                        .bottom(px(0.0))
                                        .flex_row()
                                        .items_center()
                                        .child(close_btn())
                                },
                            ))
                    }
                    DialogHeaderAlign::Start => view()
                        .relative()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .px(px(space_step * 4.0))
                        .gap(px(space_step * 3.0))
                        .style_with(move |s| {
                            let compact = !desktop && window().height.0 < 540.0;
                            let min_h = if compact { 44.0 } else { 52.0 } * scale;
                            let py_pad = if compact {
                                space_step * 1.5
                            } else {
                                space_step * 3.0
                            };
                            s.min_h(px(min_h)).py(px(py_pad))
                        })
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex_row()
                                .items_center()
                                .gap(px(space_step * 2.5))
                                .child(when(
                                    move || leading_prop.get().is_some(),
                                    move || leading_prop.get().map(Slot::element),
                                ))
                                .child(when(
                                    move || title_prop.get().is_some(),
                                    move || {
                                        text(move || title_prop.get().unwrap_or_default())
                                            .text_color(text_primary)
                                            .text_size(px(heading_size))
                                            .line_height(px(24.0 * scale))
                                            .font_weight(FontWeight::BOLD)
                                    },
                                )),
                        )
                        .child(when(move || show_close_prop.get(), close_btn)),
                };

                let bar = view()
                    .relative()
                    .w_full()
                    .flex_shrink_0()
                    .bg(ot.modal_chrome_bg)
                    .border_b(px(st.border_width))
                    .border_color(ot.modal_divider)
                    .child(content);

                with_inner_bevel(
                    bar,
                    unit,
                    Some(ot.modal_bevel_tl),
                    Some(ot.modal_bevel_tl),
                    Some(ot.modal_bevel_tl),
                    Some(ot.modal_header_bevel_b),
                )
            });

            // Zone 2: Deeper `#313233` recessed body tray with subtle `2px` inner frame bevel.
            // On compact/landscape viewports or when the software keyboard is open, non-flush
            // dialog bodies scroll natively while keeping Header and Footer pinned and reachable.
            let flush = body_flush_prop.get();
            let body_inner = view()
                .flex_col()
                .w_full()
                .style_with(move |s| {
                    if flush {
                        s.px(px(0.0)).py(px(0.0)).gap(px(0.0))
                    } else {
                        let compact = !desktop && window().height.0 < 540.0;
                        let px_pad = if compact {
                            space_step * 4.0
                        } else {
                            space_step * 5.0
                        };
                        let py_pad = if compact {
                            space_step * 2.5
                        } else {
                            space_step * 6.0
                        };
                        let gap_v = if compact {
                            space_step * 2.0
                        } else {
                            space_step * 3.5
                        };
                        s.px(px(px_pad)).py(px(py_pad)).gap(px(gap_v))
                    }
                })
                .child(when(
                    move || desc_prop.get().is_some(),
                    move || {
                        let desc_txt = text(move || desc_prop.get().unwrap_or_default())
                            .text_color(text_primary)
                            .text_size(px(body_size))
                            .line_height(px(22.0 * scale));
                        match header_align_prop.get() {
                            DialogHeaderAlign::Center => {
                                view().w_full().flex_row().justify_center().child(desc_txt)
                            }
                            DialogHeaderAlign::Start => view().w_full().child(desc_txt),
                        }
                    },
                ))
                .child(body_children);

            let body_box = if flush {
                view()
                    .relative()
                    .flex_col()
                    .flex_shrink(1.0)
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_hidden()
                    .bg(ot.modal_body_bg)
                    .child(body_inner)
            } else {
                view()
                    .relative()
                    .flex_col()
                    .flex_shrink(1.0)
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_hidden()
                    .bg(ot.modal_body_bg)
                    .child(
                        scroll()
                            .flex_col()
                            .flex_shrink(1.0)
                            .min_h(px(0.0))
                            .w_full()
                            .child(body_inner),
                    )
            };

            let body = with_inner_bevel(
                body_box,
                unit,
                if !has_header() {
                    Some(ot.modal_body_bevel)
                } else {
                    None
                },
                Some(ot.modal_body_bevel),
                Some(ot.modal_body_bevel),
                if !has_footer() {
                    Some(ot.modal_body_bevel)
                } else {
                    None
                },
            );

            // Zone 3: Footer bar — mid-gray `#48494A` beveled action tray (`Stacked`/`Inline`)
            // or sunken `#242425` metadata strip (`Split`).
            let footer = when(has_footer, move || {
                let layout = footer_layout_prop.get();
                match layout {
                    DialogFooterLayout::Split => view()
                        .relative()
                        .w_full()
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(space_step * 4.0))
                        .py(px(space_step * 3.0))
                        .gap(px(space_step * 3.0))
                        .bg(ot.modal_footer_meta_bg)
                        .border_t(px(st.border_width))
                        .border_color(ot.modal_divider)
                        .child(footer_prop.get().map(Slot::element)),
                    DialogFooterLayout::Stacked | DialogFooterLayout::Inline => {
                        let base = view()
                            .relative()
                            .w_full()
                            .flex_shrink_0()
                            .style_with(move |s| {
                                let compact = !desktop && window().height.0 < 540.0;
                                let py_pad = if compact {
                                    space_step * 2.0
                                } else {
                                    space_step * 4.0
                                };
                                let gap_v = if compact {
                                    space_step * 2.0
                                } else {
                                    space_step * 3.0
                                };
                                s.px(px(space_step * 4.0)).py(px(py_pad)).gap(px(gap_v))
                            })
                            .bg(ot.modal_chrome_bg)
                            .border_t(px(st.border_width))
                            .border_color(ot.modal_divider);
                        let positioned = match layout {
                            DialogFooterLayout::Stacked => base.flex_col().items_stretch(),
                            DialogFooterLayout::Inline => {
                                base.flex_row().items_center().justify_end()
                            }
                            DialogFooterLayout::Split => unreachable!(),
                        };
                        with_inner_bevel(
                            positioned.child(footer_prop.get().map(Slot::element)),
                            unit,
                            Some(ot.modal_bevel_tl),
                            Some(ot.modal_bevel_tl),
                            Some(ot.modal_bevel_tl),
                            Some(ot.modal_bevel_br),
                        )
                    }
                }
            });

            // Outer framed modal panel + crisp 4px pixel drop-shadow strip beneath it.
            let frame = view()
                .flex_col()
                .flex_shrink(1.0)
                .min_h(px(0.0))
                .max_h(relative(1.0))
                .w_full()
                .bg(ot.modal_body_bg)
                .border(px(st.border_width))
                .border_color(ot.modal_divider)
                .child(header)
                .child(body)
                .child(footer);

            let panel = view()
                .relative()
                .flex_col()
                .min_h(px(0.0))
                .max_h(relative(1.0))
                .w_full()
                .max_w(move || {
                    px(resolve_dialog_max_width(size_prop.get(), max_w_prop.get()) * scale)
                })
                .pointer_events(PointerEvents::Auto)
                .transform_origin(TransformOrigin::CENTER)
                .bind_opacity(&panel_opacity)
                .bind_scale(&panel_scale)
                .child(frame)
                .child(
                    view()
                        .w_full()
                        .h(px(unit * 2.0))
                        .flex_shrink_0()
                        .bg(ot.modal_drop_shadow)
                        .pointer_events(PointerEvents::None),
                );

            // Sibling architecture (matching official NSH 0.11 `Sheet`):
            // - Backdrop is non-focusable & hidden from assistive tech, catches outside presses.
            // - Stage uses `PointerEvents::BoxNone` to center `panel` without stealing outside presses,
            //   while respecting mobile safe-area insets (cutouts, gesture bar) and software keyboard height.
            let backdrop = view()
                .absolute()
                .inset_0()
                .bg(ot.scrim)
                .bind_opacity(&scrim_opacity)
                .focusable(false)
                .accessibility_elements_hidden(true)
                .on_press(move |_: &()| {
                    if !closing.get_untracked() && close_scrim.get() {
                        request_close();
                    }
                });

            let stage = view()
                .relative()
                .w_full()
                .h_full()
                .flex_col()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    let safe = safe_area();
                    let kb = keyboard_height().0.max(0.0);
                    let compact = !desktop && window().height.0 < 540.0;
                    let pad = if compact {
                        space_step * 2.0
                    } else {
                        space_step * 4.0
                    };
                    let top_pad = pad + if desktop { 0.0 } else { safe.top.0.max(8.0) };
                    let bottom_floor = if desktop {
                        safe.bottom.0
                    } else {
                        safe.bottom.0.max(22.0)
                    };
                    let bottom_pad = pad + kb.max(bottom_floor);
                    let left_pad = pad + if desktop { 0.0 } else { safe.left.0 };
                    let right_pad = pad + if desktop { 0.0 } else { safe.right.0 };
                    s.pt(px(top_pad))
                        .pb(px(bottom_pad))
                        .pl(px(left_pad))
                        .pr(px(right_pad))
                })
                .pointer_events(PointerEvents::BoxNone)
                .child(panel);

            let root = view()
                .relative()
                .w_full()
                .h_full()
                .pointer_events(move || {
                    if closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .child(backdrop)
                .child(stage);

            let mut modal = nsh_base::dialog()
                .role(AccessibilityRole::from(role_prop.get()))
                .optional_label(resolved_label)
                .status_bar_translucent(true)
                .animation(ModalAnimation::None)
                .auto_focus(move || auto_focus_prop.get())
                .closing(move || !is_open())
                .close_on_escape(move || close_esc.get())
                .close_on_backdrop_press(move || close_scrim.get())
                .on_cancel(move |_: &()| {
                    if !closing.get_untracked() && close_esc.get() {
                        request_close();
                    }
                })
                .on_close(move |_: &()| request_close())
                .child(root);

            if let Some(desc) = resolved_desc() {
                modal = modal.accessibility_description(desc);
            }

            modal.into_element()
        },
    )
}

/// Terminal (Cells) representation of [`Dialog`] using Unicode `╔═╗` double-line border.
pub fn terminal_dialog_snapshot(title: &str, body: &[&str], width: usize) -> String {
    render_box(Some(title), body, BoxBorder::Double, width)
}
