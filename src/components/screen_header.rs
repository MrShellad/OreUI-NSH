//! `ScreenHeader`: Official Minecraft Bedrock 1.27 sub-page navigation header (`wP` / `cO` / `neutral20`).
//!
//! Matches Bedrock 1.27's flush segmented `neutral20` bar (like the official `< | Title | Social (1)` bar):
//! - Light `neutral20` face (`#E6E8EB`, `44pt` / `4.4rem` default face height) + `4px` (`0.4rem`)
//!   3D bottom shadow lip (`#B1B2B5`) + `2px` (`0.2rem`) drop-shadow hairline (`rgba(0,0,0,0.3)`).
//! - Flush left back segment: shares the header surface (`#E6E8EB` rest -> `#F4F6F9` hover ->
//!   `#D0D1D4` press -> `2px #000000` focus) with pixel-stepped `<` chevron, optional high-contrast
//!   text label (`#1E1E1F`, 13.5:1 AAA), and official embossed vertical `cO.Divider` (`2px` recessed
//!   dark groove + `2px` specular highlight) separating it from the center zone.
//! - Strictly axis-centered `title` (`header5A`, `20pt`) or custom `center` slot (e.g. step breadcrumb).
//! - Flush right action segment (`action_label`): preceded by the matching embossed vertical
//!   `cO.Divider`, sharing the header surface (`#E6E8EB` / `#F4F6F9` / `#D0D1D4`) with crisp text
//!   (`#1E1E1F` or `#1D4D13` accent, >= 8.1:1 AAA) and a mirrored pixel-stepped `>` chevron.

use nsh_core::{Color, element::is_desktop, prelude::*};

use crate::theme::theme;

/// Props for [`ScreenHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScreenHeaderProps {
    /// Strictly centered sub-page title (`header5A`, `20pt` dark `#1E1E1F`).
    /// Used when `center` slot is not provided.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional custom centered slot (e.g. step breadcrumb bar).
    /// When provided, replaces the default `title` text inside the axis-centered zone.
    pub center: Prop<Option<Slot>>,
    /// Draws a crisp `2px` pixel seam along the top edge (useful when docked seamlessly
    /// as the second row underneath a unified dark titlebar).
    #[prop(default)]
    pub top_border: Prop<bool>,
    /// Whether to display the official Bedrock flush back segment (default `true`).
    #[prop(default = true)]
    pub show_back: Prop<bool>,
    /// Optional visible text displayed next to the pixel `<` chevron inside the left back segment
    /// (e.g. `"返回版本选择"`). When set, also draws the embossed vertical divider to its right.
    pub back_text: Prop<Option<SharedString>>,
    /// Disables the back segment while keeping layout alignment stable.
    #[prop(default)]
    pub back_disabled: Prop<bool>,
    /// Accessible label for the back segment (defaults to `back_text` or `"返回"`).
    pub back_label: Prop<Option<SharedString>>,
    /// Optional flush right-side action label rendered directly on the header surface with an
    /// embossed vertical divider on its left and a mirrored pixel `>` chevron on its right.
    pub action_label: Prop<Option<SharedString>>,
    /// Highlights the right-side action label with Bedrock deep forest green (`#1D4D13`, 8.1:1 AAA)
    /// for final confirmation actions (e.g. `"确认创建实例"`).
    #[prop(default)]
    pub action_accent: Prop<bool>,
    /// Disables the right-side flush action segment.
    #[prop(default)]
    pub action_disabled: Prop<bool>,
    /// Whether to show Bedrock's embossed vertical divider before custom right-side `children`
    /// when `action_label` is not used (default `false`).
    #[prop(default)]
    pub show_divider: Prop<bool>,
    /// Optional custom right-side content rendered when `action_label` is omitted.
    pub children: Prop<Children>,
    /// Total height of the header bar in points (excluding `safe_top` and optional `top_border`;
    /// defaults to `50pt` = `44pt` official `4.4rem` face + `4pt` lip + `2pt` drop shadow).
    pub height: Prop<Option<f32>>,
    /// Top safe-area inset in points (mobile notches / status bar; light header extends behind it).
    #[prop(default)]
    pub safe_top: Prop<f32>,
    /// Left safe-area inset in points (macOS traffic lights / mobile landscape cutout).
    #[prop(default)]
    pub safe_left: Prop<f32>,
    /// Right safe-area inset in points (Windows/Linux caption buttons / mobile landscape cutout).
    #[prop(default)]
    pub safe_right: Prop<f32>,
    /// Renders a crisp dark caption dock over the rightmost `safe_right` region when merged directly
    /// with OS window buttons on dark-appearance Windows/Linux windows.
    #[prop(default)]
    pub caption_scrim_right: Prop<bool>,
    /// Accessible label for the navigation bar landmark.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ScreenHeader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScreenHeaderEvent {
    /// Emitted when the left flush back segment is activated.
    Back,
    /// Emitted when the right flush action segment (`action_label`) is activated.
    Action,
}

/// Renders Bedrock 1.27's crisp pixel-stepped chevron (`<` when `point_right = false`, `>` when `true`).
fn pixel_chevron(color: Color, unit: f32, point_right: bool) -> impl IntoElement {
    let px_block = move |x_units: f32, y_units: f32| {
        let x = if point_right { 3.0 - x_units } else { x_units };
        view()
            .absolute()
            .left(px(x * unit))
            .top(px(y_units * unit))
            .w(px(unit))
            .h(px(unit))
            .bg(color)
    };

    view()
        .relative()
        .w(px(unit * 4.0))
        .h(px(unit * 7.0))
        .flex_shrink_0()
        .pointer_events(PointerEvents::None)
        .child(px_block(3.0, 0.0))
        .child(px_block(2.0, 1.0))
        .child(px_block(1.0, 2.0))
        .child(px_block(0.0, 3.0))
        .child(px_block(1.0, 4.0))
        .child(px_block(2.0, 5.0))
        .child(px_block(3.0, 6.0))
}

/// Official Bedrock `cO.Divider`: 2px dark recessed groove + 2px specular highlight spanning full face height.
fn embossed_divider(dark: Color, light: Color, unit: f32) -> impl IntoElement {
    view()
        .h_full()
        .flex_row()
        .items_stretch()
        .flex_shrink_0()
        .pointer_events(PointerEvents::None)
        .child(view().w(px(unit)).h_full().bg(dark))
        .child(view().w(px(unit)).h_full().bg(light))
}

/// Official Bedrock 1.27 `neutral20` sub-page navigation header with flush left/right segmented actions.
#[component]
pub fn ScreenHeader(props: ScreenHeaderProps, cx: Scope<ScreenHeaderEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let title_prop = props.title;
    let top_border_prop = props.top_border;
    let show_back_prop = props.show_back;
    let back_text_prop = props.back_text;
    let back_disabled_prop = props.back_disabled;
    let back_label_prop = props.back_label;
    let action_label_prop = props.action_label;
    let action_accent_prop = props.action_accent;
    let action_disabled_prop = props.action_disabled;
    let show_divider_prop = props.show_divider;
    let height_prop = props.height;
    let safe_top_prop = props.safe_top;
    let safe_left_prop = props.safe_left;
    let safe_right_prop = props.safe_right;
    let caption_scrim_prop = props.caption_scrim_right;

    let back_hovered = signal(false);
    let back_pressed = signal(false);
    let back_focused = signal(false);

    let action_hovered = signal(false);
    let action_pressed = signal(false);
    let action_focused = signal(false);

    let bg_rest = st.header_bg;
    let bg_hover = st.header_hover_bg;
    let bg_press = st.header_press_bg;
    let lip_shadow = st.header_shadow;
    let drop_shadow = st.header_drop_shadow;
    let fg_normal = st.header_fg;
    let fg_accent = st.header_fg_accent;
    let fg_disabled = st.header_fg_disabled;
    let divider_dark = st.header_divider_dark;
    let divider_light = st.header_divider_light;
    let focus_color = st.header_focus;
    let caption_dock_bg = st.bg_sunken;
    let caption_dock_border = st.border;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let center_slot = props.center.get();
    let heading_font = t.semantic.font_size_heading; // 20pt (`2rem` header5A)
    let action_font = t.semantic.font_size_sm.max(15.0 * scale); // Crisp 15pt action text
    let lip_h = unit * 2.0; // 4px (`0.4rem`)
    let drop_h = unit; // 2px (`0.2rem`)
    let desktop = is_desktop();
    let resolve_segment_min_w = move || {
        if !desktop || window().width.0 < 900.0 {
            108.0_f32 * scale
        } else {
            192.0_f32 * scale
        }
    };
    let resolve_segment_px = move || {
        if !desktop || window().width.0 < 900.0 {
            space_step * 2.5
        } else {
            space_step * 4.0
        }
    };

    let back_segment = when(
        move || show_back_prop.get(),
        move || {
            let fg_icon = if back_disabled_prop.get() {
                fg_disabled
            } else {
                fg_normal
            };
            view()
                .h_full()
                .flex_row()
                .items_stretch()
                .child(
                    crate::foundation::bind_component_focus(
                        nsh_base::button(),
                        back_focused,
                        move || back_disabled_prop.get(),
                    )
                    .h_full()
                    .disabled(move || back_disabled_prop.get())
                    .cursor(move || {
                        if back_disabled_prop.get() {
                            Cursor::NotAllowed
                        } else {
                            Cursor::Pointer
                        }
                    })
                    .accessibility_label(move || {
                        back_label_prop
                            .get()
                            .or_else(|| back_text_prop.get())
                            .unwrap_or_else(|| SharedString::from("返回"))
                    })
                    .on_mouse_enter(move |_: &MouseEvent| {
                        if !back_disabled_prop.get() {
                            back_hovered.set(true);
                        }
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        back_hovered.set(false);
                        back_pressed.set(false);
                    })
                    .on_press_down(move |_: &()| {
                        if !back_disabled_prop.get() {
                            back_pressed.set(true);
                        }
                    })
                    .on_press_up(move |_: &()| back_pressed.set(false))
                    .on_press(move |_: &()| {
                        back_pressed.set(false);
                        if !back_disabled_prop.get() {
                            cx.emit(ScreenHeaderEvent::Back);
                        }
                    })
                    .child(
                        view()
                            .relative()
                            .h_full()
                            .style_with(move |s| {
                                if back_text_prop.get().is_some() {
                                    s.min_w(px(resolve_segment_min_w()))
                                        .px(px(resolve_segment_px()))
                                } else {
                                    s.w(px(44.0 * scale))
                                }
                            })
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .gap(px(space_step * 2.5))
                            .border(px(unit))
                            .border_color(move || {
                                if !back_disabled_prop.get()
                                    && crate::foundation::is_focus_ring_visible(back_focused)
                                {
                                    focus_color
                                } else {
                                    transparent
                                }
                            })
                            .bg(move || {
                                if back_disabled_prop.get() {
                                    bg_rest
                                } else if back_pressed.get() {
                                    bg_press
                                } else if back_hovered.get() {
                                    bg_hover
                                } else {
                                    bg_rest
                                }
                            })
                            .child(pixel_chevron(fg_icon, unit, false))
                            .child(when(
                                move || back_text_prop.get().is_some(),
                                move || {
                                    text(move || back_text_prop.get().unwrap_or_default())
                                        .whitespace_nowrap()
                                        .text_size(px(action_font))
                                        .line_height(px((action_font * 1.35).ceil()))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || {
                                            if back_disabled_prop.get() {
                                                fg_disabled
                                            } else {
                                                fg_normal
                                            }
                                        })
                                },
                            )),
                    ),
                )
                .child(when(
                    move || back_text_prop.get().is_some(),
                    move || embossed_divider(divider_dark, divider_light, unit),
                ))
        },
    );

    let flush_action_segment = when(
        move || action_label_prop.get().is_some(),
        move || {
            let icon_color = if action_disabled_prop.get() {
                fg_disabled
            } else if action_accent_prop.get() {
                fg_accent
            } else {
                fg_normal
            };
            view()
                .h_full()
                .flex_row()
                .items_stretch()
                .child(embossed_divider(divider_dark, divider_light, unit))
                .child(
                    crate::foundation::bind_component_focus(
                        nsh_base::button(),
                        action_focused,
                        move || action_disabled_prop.get(),
                    )
                    .h_full()
                    .disabled(move || action_disabled_prop.get())
                    .cursor(move || {
                        if action_disabled_prop.get() {
                            Cursor::NotAllowed
                        } else {
                            Cursor::Pointer
                        }
                    })
                    .accessibility_label(move || action_label_prop.get().unwrap_or_default())
                    .on_mouse_enter(move |_: &MouseEvent| {
                        if !action_disabled_prop.get() {
                            action_hovered.set(true);
                        }
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        action_hovered.set(false);
                        action_pressed.set(false);
                    })
                    .on_press_down(move |_: &()| {
                        if !action_disabled_prop.get() {
                            action_pressed.set(true);
                        }
                    })
                    .on_press_up(move |_: &()| action_pressed.set(false))
                    .on_press(move |_: &()| {
                        action_pressed.set(false);
                        if !action_disabled_prop.get() {
                            cx.emit(ScreenHeaderEvent::Action);
                        }
                    })
                    .child(
                        view()
                            .relative()
                            .h_full()
                            .style_with(move |s| {
                                s.min_w(px(resolve_segment_min_w()))
                                    .px(px(resolve_segment_px() + space_step * 0.5))
                            })
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .gap(px(space_step * 2.5))
                            .border(px(unit))
                            .border_color(move || {
                                if !action_disabled_prop.get()
                                    && crate::foundation::is_focus_ring_visible(action_focused)
                                {
                                    focus_color
                                } else {
                                    transparent
                                }
                            })
                            .bg(move || {
                                if action_disabled_prop.get() {
                                    bg_rest
                                } else if action_pressed.get() {
                                    bg_press
                                } else if action_hovered.get() {
                                    bg_hover
                                } else {
                                    bg_rest
                                }
                            })
                            .child(
                                text(move || action_label_prop.get().unwrap_or_default())
                                    .whitespace_nowrap()
                                    .text_size(px(action_font))
                                    .line_height(px((action_font * 1.35).ceil()))
                                    .style_with(move |s| {
                                        s.font_weight(if action_accent_prop.get() {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                    })
                                    .text_color(move || {
                                        if action_disabled_prop.get() {
                                            fg_disabled
                                        } else if action_accent_prop.get() {
                                            fg_accent
                                        } else {
                                            fg_normal
                                        }
                                    }),
                            )
                            .child(pixel_chevron(icon_color, unit, true)),
                    ),
                )
        },
    );

    let custom_trailing = view()
        .h_full()
        .flex_row()
        .items_center()
        .child(when(
            move || action_label_prop.get().is_none() && show_divider_prop.get(),
            move || {
                view()
                    .h_full()
                    .flex_row()
                    .items_stretch()
                    .mr(px(space_step * 3.0))
                    .child(embossed_divider(divider_dark, divider_light, unit))
            },
        ))
        .child(view().flex_row().items_center().child(props.children));

    let main_bar = view()
        .relative()
        .w_full()
        .style_with(move |s| {
            let total = height_prop.get().unwrap_or(50.0 * scale);
            let face_h = (total - lip_h - drop_h).max(44.0 * scale);
            s.h(px(face_h))
        })
        .flex_row()
        .items_stretch()
        // Strictly centered window-axis title or custom center slot (`ed2f6d43ba4895affa71`).
        // Placed underneath left/right interactive segments with `PointerEvents::None` so it
        // NEVER intercepts clicks on the left back button or right action segment.
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .z_index(1)
                .pointer_events(PointerEvents::None)
                .flex_row()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    let compact = !desktop || window().width.0 < 900.0;
                    s.px(px(if compact {
                        space_step * 28.0
                    } else {
                        space_step * 44.0
                    }))
                })
                .child(if let Some(slot) = center_slot {
                    slot.element().into_element()
                } else {
                    text(move || title_prop.get())
                        .truncate()
                        .text_size(px(heading_font))
                        .line_height(px((heading_font * 1.35).ceil()))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg_normal)
                        .into_element()
                }),
        )
        // Flush left back segment anchored at `safe_left` above the centered display layer
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .z_index(2)
                .style_with(move |s| s.left(px(safe_left_prop.get())))
                .flex_row()
                .items_stretch()
                .child(back_segment),
        )
        // Flush right action segment (or custom children) anchored at `safe_right`
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .z_index(2)
                .style_with(move |s| s.right(px(safe_right_prop.get())))
                .flex_row()
                .items_stretch()
                .child(flush_action_segment)
                .child(custom_trailing),
        )
        // Optional dark caption dock under Windows/Linux native `_ □ ×` buttons
        .child(when(
            move || caption_scrim_prop.get() && safe_right_prop.get() > 0.0,
            move || {
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .right(px(0.0))
                    .style_with(move |s| s.w(px(safe_right_prop.get())))
                    .flex_row()
                    .items_stretch()
                    .pointer_events(PointerEvents::None)
                    .child(view().w(px(unit)).h_full().bg(caption_dock_border))
                    .child(view().flex_1().h_full().bg(caption_dock_bg))
            },
        ));

    view()
        .relative()
        .w_full()
        .flex_shrink_0()
        .flex_col()
        .bg(bg_rest)
        .style_with(move |s| {
            let st_top = safe_top_prop.get();
            if st_top > 0.0 { s.pt(px(st_top)) } else { s }
        })
        .optional_label(props.accessibility_label)
        .child(when(
            move || top_border_prop.get(),
            move || view().w_full().h(px(unit)).bg(caption_dock_border),
        ))
        .child(main_bar)
        // Official Bedrock 4px (`0.4rem`) 3D bottom lip (`#B1B2B5`)
        .child(view().w_full().h(px(lip_h)).bg(lip_shadow))
        // Official Bedrock 2px (`0.2rem`) drop-shadow hairline (`rgba(0,0,0,0.3)`)
        .child(view().w_full().h(px(drop_h)).bg(drop_shadow))
}
