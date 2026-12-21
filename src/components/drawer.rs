//! `Drawer`: Official Minecraft Bedrock 1.27 slide-over panel (`SocialDrawer`, `FriendsDrawer`).
//!
//! Cross-platform presentation:
//! - Desktop / Web / GPUI: Left, Right, or Bottom docked modal drawer over dark scrim backdrop
//!   backed by `nsh_base::dialog()` (native Focus Trap, `Esc` dismissal, outside scrim press,
//!   and trigger focus restoration).
//! - Mobile: Full-width Bottom Sheet or Side Drawer with touch-safe padding.
//! - Terminal: Double-line side panel snapshot.

use nsh_core::{ModalAnimation, element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BoxBorder,
        motion::{DURATION_OVERLAY_MS, play_drawer_slide, play_fade_in},
        render_box,
    },
    theme::theme,
};

/// Edge from which [`Drawer`] slides in.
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
    /// Optional drawer width in points (for `left` / `right` drawers; default `380.0`, scaled by `ui_scale`).
    #[prop(default = 380.0)]
    pub width: Prop<f32>,
    /// Whether pressing `Esc` closes the drawer.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether clicking the dimmed backdrop closes the drawer.
    #[prop(default = true)]
    pub close_on_outside_click: Prop<bool>,
    /// Optional footer action slot.
    pub footer: Prop<Option<Slot>>,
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

/// Official Bedrock 1.27 modal slide-over `Drawer` with native Focus Trap and scrim backdrop.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let desktop = is_desktop();

    let internal = signal(props.default_open.get());
    let open_prop = props.open;
    let side_prop = props.side;
    let title_prop = props.title;
    let width_prop = props.width;
    let close_esc_prop = props.close_on_escape;
    let close_out_prop = props.close_on_outside_click;
    let footer_prop = props.footer;
    let a11y_prop = props.accessibility_label;
    let body_children = props.children;

    let is_open = move || open_prop.get().unwrap_or_else(|| internal.get());
    let request_close = move || {
        internal.set(false);
        cx.emit(DrawerEvent::OpenChange(false));
    };

    let text_primary = t.semantic.text_primary;
    let heading_size = t.semantic.font_size_heading;

    when(is_open, move || {
        let side = if desktop {
            side_prop.get()
        } else {
            DrawerSide::Bottom
        };

        let header = when(
            move || title_prop.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(space_step * 4.0))
                    .py(px(space_step * 3.0))
                    .bg(st.bg_raised)
                    .border_b(px(st.border_width))
                    .border_color(st.border)
                    .child(
                        text(move || title_prop.get().unwrap_or_default())
                            .text_color(text_primary)
                            .text_size(px(heading_size))
                            .line_height(px(24.0 * scale))
                            .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        nsh_base::button()
                            .cursor_pointer()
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

        let body = view()
            .flex_1()
            .flex_col()
            .w_full()
            .p(px(space_step * 4.0))
            .gap(px(space_step * 3.0))
            .child(body_children);

        let footer = when(
            move || footer_prop.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .px(px(space_step * 4.0))
                    .py(px(space_step * 3.0))
                    .bg(st.bg_raised)
                    .border_t(px(st.border_width))
                    .border_color(st.border)
                    .gap(px(space_step * 2.0))
                    .child(footer_prop.get().map(Slot::element))
            },
        );

        // Directional Drawer motion: disable host bottom-slide (`ModalAnimation::None`) so each
        // docked side slides smoothly out from its own window edge (Right: +W->0, Left: -W->0, Bottom: +H->0).
        let reduced = t.signals.reduced_motion;
        let scrim_opacity = animated_value(1.0);
        let slide_offset = animated_value(0.0);
        play_fade_in(&scrim_opacity, DURATION_OVERLAY_MS, reduced);
        let slide_from = drawer_slide_origin(side, width_prop.get(), scale);
        play_drawer_slide(
            &slide_offset,
            slide_from,
            side == DrawerSide::Bottom,
            reduced,
        );

        let mut panel = view()
            .flex_col()
            .bg(ot.panel_bg)
            .border_color(ot.panel_border)
            .on_press(move |_: &()| {})
            .child(header)
            .child(body)
            .child(footer);

        panel = match side {
            DrawerSide::Right => panel
                .h_full()
                .w(move || px(width_prop.get() * scale))
                .border_l(px(st.border_width))
                .bind_translate_x(&slide_offset),
            DrawerSide::Left => panel
                .h_full()
                .w(move || px(width_prop.get() * scale))
                .border_r(px(st.border_width))
                .bind_translate_x(&slide_offset),
            DrawerSide::Bottom => panel
                .w_full()
                .max_h(relative(0.85))
                .border_t(px(st.border_width))
                .bind_translate_y(&slide_offset),
        };

        let mut scrim = view()
            .w_full()
            .h_full()
            .overflow_hidden()
            .bg(ot.scrim)
            .bind_opacity(&scrim_opacity)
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

        nsh_base::dialog()
            .animation(ModalAnimation::None)
            .auto_focus(true)
            .close_on_escape(move || close_esc_prop.get())
            .close_on_backdrop_press(move || close_out_prop.get())
            .on_cancel(move |_: &()| request_close())
            .on_close(move |_: &()| request_close())
            .child(scrim.child(panel))
    })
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
