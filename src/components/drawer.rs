//! `Drawer`: Official Minecraft Bedrock 1.27 slide-over panel (`SocialDrawer`, `FriendsDrawer`).
//!
//! Cross-platform presentation:
//! - Desktop / Web / GPUI: Left, Right, or Bottom docked modal drawer over dark scrim backdrop
//!   backed by `nsh_base::dialog()` (native Focus Trap, `Esc` dismissal, outside scrim press,
//!   trigger focus restoration, and bidirectional enter/exit slide animations).
//! - Mobile: Full-width Bottom Sheet or Side Drawer with touch-safe padding.
//! - Terminal: Double-line side panel snapshot.

use std::time::Duration;

use nsh_core::{
    ModalAnimation,
    element::{is_desktop, set_timeout},
    prelude::*,
};

use crate::{
    foundation::{
        BoxBorder,
        motion::{
            DURATION_DRAWER_EXIT_MS, DURATION_DRAWER_MS, DURATION_OVERLAY_MS, EASING_DRAWER_SLIDE,
            EASING_EASE_OUT_CUBIC, play_drawer_exit, play_drawer_slide, play_fade_in,
        },
        render_box,
    },
    theme::theme,
};

/// Edge from which [`Drawer`] slides in and exits back toward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DrawerSide {
    /// Docked to the right edge (default, e.g. Friends / Social Drawer).
    #[default]
    Right,
    /// Docked to the left edge (e.g. Navigation / Filter Drawer).
    Left,
    /// Docked to the bottom edge (Sheet).
    Bottom,
}

/// Props for [`Drawer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerProps {
    /// Controlled open state (`None` = uncontrolled).
    pub open: Prop<Option<bool>>,
    /// Uncontrolled initial open state.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Edge where the drawer docks (`right` | `left` | `bottom`).
    #[prop(default)]
    pub side: Prop<DrawerSide>,
    /// Drawer header title.
    pub title: Prop<Option<SharedString>>,
    /// Optional inline header content rendered alongside `title` (e.g. queue telemetry badges & actions).
    pub header_extra: Prop<Option<Slot>>,
    /// Optional drawer width in points (for `left` / `right` drawers; default `380.0`, scaled by `ui_scale`).
    #[prop(default = 380.0)]
    pub width: Prop<f32>,
    /// Optional top clearance offset in points so the drawer and scrim dock cleanly below
    /// a custom desktop title bar without covering window caption buttons (default `0.0`).
    #[prop(default = 0.0)]
    pub top_offset: Prop<f32>,
    /// Whether pressing `Esc` closes the drawer.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether clicking the dimmed backdrop closes the drawer.
    #[prop(default = true)]
    pub close_on_outside_click: Prop<bool>,
    /// Optional footer action slot.
    pub footer: Prop<Option<Slot>>,
    /// When `true`, removes default outer body padding so custom Bedrock drawers can stretch
    /// scrollable wells edge-to-edge down to the bottom of the viewport.
    #[prop(default)]
    pub flush_body: Prop<bool>,
    /// Accessible label override (defaults to `title`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Drawer body content (lazily instantiated per opening so repeated toggles never fail).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Drawer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    /// Emitted when the drawer requests an open state change.
    #[args(open)]
    OpenChange(bool),
}

/// Official Bedrock 1.27 modal slide-over `Drawer` with native Focus Trap, scrim backdrop,
/// directional slide-in / slide-out animations, and optional `header_extra` / `footer` slots.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let reduced = t.signals.reduced_motion;
    let desktop = is_desktop();

    let initial_open = props.open.get().unwrap_or_else(|| props.default_open.get());
    let internal = signal(props.default_open.get());
    let mounted = signal(initial_open);
    let closing = signal(false);
    let anim_gen = signal(0_u64);

    let open_prop = props.open;
    let side_prop = props.side;
    let title_prop = props.title;
    let header_extra_prop = props.header_extra;
    let width_prop = props.width;
    let top_offset_prop = props.top_offset;
    let close_esc_prop = props.close_on_escape;
    let close_out_prop = props.close_on_outside_click;
    let footer_prop = props.footer;
    let flush_body_prop = props.flush_body;
    let a11y_prop = props.accessibility_label;
    let body_children = props.children;

    let scrim_opacity = animated_value(if initial_open { 1.0 } else { 0.0 });
    let slide_offset = animated_value(0.0);

    let is_open = move || open_prop.get().unwrap_or_else(|| internal.get());
    let resolved_side = move || {
        let requested = side_prop.get();
        if desktop {
            requested
        } else {
            let vp = window();
            // Keep Left/Right drawers side-docked on wide mobile landscape viewports (e.g. phones
            // locked to sensorLandscape), collapsing to Bottom only on narrow portrait screens.
            if vp.width.0 >= vp.height.0 || vp.width.0 >= 600.0 {
                requested
            } else {
                DrawerSide::Bottom
            }
        }
    };

    let request_close = move || {
        if closing.get_untracked() {
            return;
        }
        internal.set(false);
        cx.emit(DrawerEvent::OpenChange(false));
    };

    // Coordinate mount lifecycle with bidirectional enter/exit animations.
    effect(move || {
        let open = is_open();
        let side = resolved_side();
        let origin = drawer_slide_origin(side, width_prop.get(), scale);

        if open {
            let next_gen = anim_gen.get_untracked().wrapping_add(1);
            anim_gen.set(next_gen);
            let was_mounted = mounted.get_untracked();
            closing.set(false);

            if !was_mounted {
                mounted.set(true);
                play_fade_in(&scrim_opacity, DURATION_OVERLAY_MS, reduced);
                play_drawer_slide(&slide_offset, origin, side == DrawerSide::Bottom, reduced);
            } else {
                // Re-opened mid-exit: smoothly reverse back to open resting position.
                if reduced {
                    scrim_opacity.set(1.0);
                    slide_offset.set(0.0);
                } else {
                    let easing = if side == DrawerSide::Bottom {
                        EASING_DRAWER_SLIDE
                    } else {
                        EASING_EASE_OUT_CUBIC
                    };
                    let _ = scrim_opacity.timing(1.0, DURATION_OVERLAY_MS, Easing::EaseOut);
                    let _ = slide_offset.timing(0.0, DURATION_DRAWER_MS, easing);
                }
            }
        } else if mounted.get_untracked() && !closing.get_untracked() {
            if reduced {
                mounted.set(false);
                return;
            }
            let close_gen = anim_gen.get_untracked().wrapping_add(1);
            anim_gen.set(close_gen);
            closing.set(true);
            play_drawer_exit(&scrim_opacity, &slide_offset, origin, reduced);
            drop(set_timeout(
                Duration::from_millis(DURATION_DRAWER_EXIT_MS as u64 + 16),
                move || {
                    if anim_gen.get_untracked() == close_gen && !is_open() {
                        closing.set(false);
                        mounted.set(false);
                    }
                },
            ));
        }
    });

    let text_primary = t.semantic.text_primary;
    let heading_size = t.semantic.font_size_heading;

    when(
        move || mounted.get(),
        move || {
            let side = resolved_side();

            let header = when(
                move || title_prop.get().is_some() || header_extra_prop.get().is_some(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(space_step * 3.0))
                        .style_with(move |s| {
                            if side == DrawerSide::Bottom {
                                let safe = safe_area();
                                let left_pad = if desktop { 0.0 } else { safe.left.0 };
                                let right_pad = if desktop { 0.0 } else { safe.right.0 };
                                let py_pad = if desktop {
                                    space_step * 2.5
                                } else {
                                    space_step * 2.0
                                };
                                s.pl(px(space_step * 4.0 + left_pad))
                                    .pr(px(space_step * 4.0 + right_pad))
                                    .py(px(py_pad))
                            } else {
                                s.px(px(space_step * 4.0)).py(px(space_step * 3.0))
                            }
                        })
                        .bg(st.bg_raised)
                        .border_b(px(st.border_width))
                        .border_color(st.border)
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex_row()
                                .items_center()
                                .gap(px(space_step * 3.0))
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
                                    move || header_extra_prop.get().is_some(),
                                    move || {
                                        view()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .flex_row()
                                            .items_center()
                                            .child(header_extra_prop.get().map(Slot::element))
                                    },
                                )),
                        )
                        .child(
                            nsh_base::button()
                                .cursor_pointer()
                                .flex_shrink_0()
                                .accessibility_label(SharedString::from("Close drawer"))
                                .on_press(move |_: &()| request_close())
                                .child(
                                    view()
                                        .px(px(unit * 2.0))
                                        .py(px(unit))
                                        .child(text("✕").text_color(text_primary)),
                                ),
                        )
                },
            );

            let flush = flush_body_prop.get();
            let mut body = view()
                .flex_1()
                .flex_col()
                .w_full()
                .style_with(move |s| {
                    if flush {
                        s.p(px(0.0)).gap(px(0.0))
                    } else if side == DrawerSide::Bottom && !desktop {
                        let safe = safe_area();
                        let kb = keyboard_height().0.max(0.0);
                        let bottom_pad = if footer_prop.get().is_some() {
                            space_step * 4.0
                        } else {
                            space_step * 4.0 + kb.max(safe.bottom.0.max(22.0))
                        };
                        s.pt(px(space_step * 4.0))
                            .pb(px(bottom_pad))
                            .pl(px(space_step * 4.0 + safe.left.0))
                            .pr(px(space_step * 4.0 + safe.right.0))
                            .gap(px(space_step * 3.0))
                    } else {
                        s.p(px(space_step * 4.0)).gap(px(space_step * 3.0))
                    }
                })
                .child(body_children);
            if side != DrawerSide::Bottom {
                body = body.min_h(px(0.0));
            }

            let footer = when(
                move || footer_prop.get().is_some(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .style_with(move |s| {
                            if side == DrawerSide::Bottom {
                                let safe = safe_area();
                                let kb = keyboard_height().0.max(0.0);
                                let left_pad = if desktop { 0.0 } else { safe.left.0 };
                                let right_pad = if desktop { 0.0 } else { safe.right.0 };
                                let pt_pad = if desktop {
                                    space_step * 2.0
                                } else {
                                    space_step * 1.5
                                };
                                let pb_pad = if desktop {
                                    space_step * 2.0
                                } else {
                                    kb.max(safe.bottom.0.max(22.0)) + space_step * 1.5
                                };
                                s.pl(px(space_step * 4.0 + left_pad))
                                    .pr(px(space_step * 4.0 + right_pad))
                                    .pt(px(pt_pad))
                                    .pb(px(pb_pad))
                            } else {
                                s.px(px(space_step * 4.0)).py(px(space_step * 3.0))
                            }
                        })
                        .bg(st.bg_raised)
                        .border_t(px(st.border_width))
                        .border_color(st.border)
                        .gap(px(space_step * 2.0))
                        .child(footer_prop.get().map(Slot::element))
                },
            );

            let mut panel = view()
                .flex_col()
                .bg(ot.panel_bg)
                .border_color(ot.panel_border)
                .on_press(move |_: &()| {})
                .child(header)
                .child(body)
                .child(footer);

            let top_inset = top_offset_prop.get().max(0.0);

            panel = match side {
                DrawerSide::Right => {
                    let p = panel
                        .h_full()
                        .style_with(move |s| {
                            let safe = safe_area();
                            let kb = keyboard_height().0.max(0.0);
                            let desired = width_prop.get() * scale;
                            let max_w = if desktop {
                                desired
                            } else {
                                let avail = (window().width.0 - safe.left.0).max(280.0);
                                desired.min((avail * 0.84).max(280.0))
                            };
                            let top_pad = if !desktop && top_inset <= 0.0 {
                                safe.top.0.max(6.0)
                            } else {
                                0.0
                            };
                            let right_pad = if desktop { 0.0 } else { safe.right.0 };
                            let bottom_pad = if desktop {
                                0.0
                            } else {
                                kb.max(safe.bottom.0.max(22.0))
                            };
                            s.w(px(max_w + right_pad))
                                .pt(px(top_pad))
                                .pr(px(right_pad))
                                .pb(px(bottom_pad))
                        })
                        .border_l(px(st.border_width))
                        .bind_translate_x(&slide_offset);
                    if top_inset > 0.0 {
                        p.border_t(px(st.border_width))
                    } else {
                        p
                    }
                }
                DrawerSide::Left => {
                    let p = panel
                        .h_full()
                        .style_with(move |s| {
                            let safe = safe_area();
                            let kb = keyboard_height().0.max(0.0);
                            let desired = width_prop.get() * scale;
                            let max_w = if desktop {
                                desired
                            } else {
                                let avail = (window().width.0 - safe.right.0).max(280.0);
                                desired.min((avail * 0.84).max(280.0))
                            };
                            let top_pad = if !desktop && top_inset <= 0.0 {
                                safe.top.0.max(6.0)
                            } else {
                                0.0
                            };
                            let left_pad = if desktop { 0.0 } else { safe.left.0 };
                            let bottom_pad = if desktop {
                                0.0
                            } else {
                                kb.max(safe.bottom.0.max(22.0))
                            };
                            s.w(px(max_w + left_pad))
                                .pt(px(top_pad))
                                .pl(px(left_pad))
                                .pb(px(bottom_pad))
                        })
                        .border_r(px(st.border_width))
                        .bind_translate_x(&slide_offset);
                    if top_inset > 0.0 {
                        p.border_t(px(st.border_width))
                    } else {
                        p
                    }
                }
                DrawerSide::Bottom => panel
                    .w_full()
                    .style_with(move |s| {
                        let safe = safe_area();
                        let avail_h = (window().height.0 - safe.top.0.max(8.0)).max(200.0);
                        if desktop {
                            s.max_h(relative(0.85))
                        } else {
                            s.max_h(px((avail_h * 0.92).max(200.0)))
                        }
                    })
                    .border_t(px(st.border_width))
                    .bind_translate_y(&slide_offset),
            };

            let mut scrim = view()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .bg(ot.scrim)
                .bind_opacity(&scrim_opacity)
                .pointer_events(move || {
                    if closing.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    }
                })
                .on_press(move |_: &()| {
                    if close_out_prop.get() {
                        request_close();
                    }
                });

            scrim = match side {
                DrawerSide::Right => scrim.flex_row().justify_end(),
                DrawerSide::Left => scrim.flex_row().justify_start(),
                DrawerSide::Bottom => scrim.flex_col().justify_end(),
            };

            let _ = a11y_prop.get();

            let container = if top_inset > 0.0 {
                view()
                    .flex_col()
                    .w_full()
                    .h_full()
                    .child(
                        view()
                            .w_full()
                            .h(px(top_inset))
                            .flex_shrink_0()
                            .window_drag(true),
                    )
                    .child(scrim.child(panel))
            } else {
                scrim.h_full().child(panel)
            };

            nsh_base::dialog()
                .animation(ModalAnimation::None)
                .auto_focus(true)
                .close_on_escape(move || close_esc_prop.get())
                .close_on_backdrop_press(move || close_out_prop.get())
                .on_cancel(move |_: &()| request_close())
                .on_close(move |_: &()| request_close())
                .child(container)
        },
    )
}

/// Compute the starting off-edge translation offset (in points) for a [`Drawer`] based on its docked [`DrawerSide`]:
/// - `Right`: `+width * scale` (slides in from the right edge)
/// - `Left`: `-width * scale` (slides in from the left edge)
/// - `Bottom`: `+360.0 * scale` (slides up from the bottom edge)
pub fn drawer_slide_origin(side: DrawerSide, width: f32, scale: f32) -> f32 {
    match side {
        DrawerSide::Right => width * scale,
        DrawerSide::Left => -(width * scale),
        DrawerSide::Bottom => 360.0 * scale,
    }
}

/// Terminal (Cells) representation of [`Drawer`].
pub fn terminal_drawer_snapshot(title: &str, body: &[&str], width: usize) -> String {
    render_box(Some(title), body, BoxBorder::Double, width)
}
