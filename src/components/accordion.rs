//! `Accordion`: MC Bedrock OreUI collapsible disclosure section (`ore-accordion`).
//!
//! Aligned with Minecraft Bedrock Edition:
//! - Independent 3D beveled header bar (`2px` outer border, directional translucent
//!   highlight bevel, Hover darkening for higher contrast, `ui_scale` scaling).
//! - Optional muted `count` badge (e.g. `(1)`, `(100+)`).
//! - Crisp line chevron (`∧` when expanded, `∨` when collapsed).
//! - Separated header and body layers so nested beveled cards never double-border.
//! - Exposes explicit `expanded` A11y state and degrades to `▸` / `▾` on Terminal.

use std::cell::Cell;

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{
        MIN_TOUCH_TARGET_PT,
        motion::{DURATION_FOCUS_MS, play_accordion_motion},
    },
    theme::theme,
};

/// Props for [`Accordion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionProps {
    /// Section heading text.
    pub title: Prop<SharedString>,
    /// Optional muted item count displayed as `(count)` (e.g. `"1"` or `"100+"`).
    pub count: Prop<Option<SharedString>>,
    /// Controlled expanded state.
    pub expanded: Prop<Option<bool>>,
    /// Uncontrolled initial expanded state.
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Disables expanding / collapsing.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Pins the accordion header to the top of its enclosing `ScrollArea` while scrolling
    /// through long expanded lists (default `true`, matching gamepad quick-collapse ergonomics).
    #[prop(default = true)]
    pub sticky_header: Prop<bool>,
    /// Collapsible panel content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Accordion`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccordionEvent {
    /// Emitted when expanded state toggles.
    #[args(expanded)]
    ExpandedChange(bool),
}

/// OreUI collapsible accordion item.
#[component]
pub fn Accordion(props: AccordionProps, cx: Scope<AccordionEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let reduced = t.signals.reduced_motion;
    let internal = signal(props.default_expanded.get());
    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);
    let title_prop = props.title;
    let count_prop = props.count;
    let disabled_prop = props.is_disabled;
    let sticky_prop = props.sticky_header;
    let expanded_prop = props.expanded;
    let is_open = move || expanded_prop.get().unwrap_or_else(|| internal.get());

    // Official Bedrock 1.27 Accordion motion:
    // Expand: `225ms cubic-bezier(0.34, 1.56, 0.64, 1)` spring-bounce reveal
    // Collapse: `100ms linear` fast close
    let init_open = is_open();
    let body_opacity = animated_value(if init_open { 1.0 } else { 0.0 });
    let body_y = animated_value(0.0);
    let prev_open = Cell::new(init_open);
    let reveal_offset = 10.0 * scale;
    effect(move || {
        let open = is_open();
        if open != prev_open.get() {
            prev_open.set(open);
            play_accordion_motion(&body_opacity, &body_y, open, reveal_offset, reduced);
        }
    });

    let bg_rest = st.accordion_header_bg;
    let bg_hover = st.accordion_header_hover_bg;
    let bg_press = st.accordion_header_press_bg;
    let bg_disabled = t.semantic.disabled_bg;
    let bevel_tl_rest = st.accordion_header_bevel_tl;
    let bevel_br_rest = st.accordion_header_bevel_br;
    let bevel_tl_hover = st.accordion_header_hover_bevel_tl;
    let bevel_br_hover = st.accordion_header_hover_bevel_br;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let body_fg = t.semantic.text_secondary;
    let body_size = t.semantic.font_size_sm;
    let title_size = t.semantic.font_size_body;
    let text_primary = t.semantic.text_primary;
    let text_disabled = t.semantic.text_disabled;
    let count_fg = t.semantic.text_muted;
    let border_disabled = t.semantic.border_disabled;
    let focus_color = t.semantic.border_focus;
    // Official Bedrock 1.27 `Accordion` header metrics (`.f9e8c55b0ca2140b04c3`):
    // Exact `4.4rem` (44pt) compact header bar contrasting cleanly against `7.2rem` (72pt)
    // `ListItem` rows (~1 : 1.64 official ratio), with `1.6rem` (16pt) horizontal padding.
    let pad_x = t.semantic.space_step * 4.0;
    let pad_y = t.semantic.space_step * 2.0;
    let header_min_h = if is_desktop() {
        44.0_f32 * scale
    } else {
        (44.0_f32 * scale).max(MIN_TOUCH_TARGET_PT)
    };

    let title_row = view()
        .flex_row()
        .items_center()
        .gap(px(t.semantic.space_step * 2.0))
        .child(
            text(move || title_prop.get())
                .text_color(move || {
                    if disabled_prop.get() {
                        text_disabled
                    } else {
                        text_primary
                    }
                })
                .text_size(px(title_size))
                .line_height(px(20.0 * scale)),
        )
        .child(when(
            move || count_prop.get().is_some(),
            move || {
                text(move || format!("({})", count_prop.get().unwrap_or_default()))
                    .text_color(move || {
                        if disabled_prop.get() {
                            text_disabled
                        } else {
                            count_fg
                        }
                    })
                    .text_size(px(title_size))
                    .line_height(px(20.0 * scale))
            },
        ));

    // Official Bedrock 1.27 crisp pixel-art chevron (`14 × 8pt` = `7u × 4u`, `1u` pixel steps):
    // Expanded (`∧`) peaks at top-center; Collapsed (`∨`) points down-center.
    let mut chevron = view().relative().w(px(unit * 7.0)).h(px(unit * 4.0));
    for col in 0_i32..7 {
        let dist = (col - 3).unsigned_abs() as f32;
        let left_pt = (col as f32) * unit;
        chevron = chevron.child(
            view()
                .absolute()
                .left(px(left_pt))
                .top(move || px(if is_open() { dist } else { 3.0 - dist } * unit))
                .w(px(unit))
                .h(px(unit))
                .bg(move || {
                    if disabled_prop.get() {
                        text_disabled
                    } else {
                        text_primary
                    }
                }),
        );
    }

    let face = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .px(px(pad_x))
        .py(px(pad_y))
        .bg(move || {
            if disabled_prop.get() {
                bg_disabled
            } else if pressed.get() {
                bg_press
            } else if hovered.get() {
                bg_hover
            } else {
                bg_rest
            }
        })
        .child(title_row)
        .child(chevron)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else if pressed.get() {
                        bevel_br_rest
                    } else if hovered.get() {
                        bevel_tl_hover
                    } else {
                        bevel_tl_rest
                    }
                }),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else if pressed.get() {
                        bevel_br_rest
                    } else if hovered.get() {
                        bevel_tl_hover
                    } else {
                        bevel_tl_rest
                    }
                }),
        )
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else if pressed.get() {
                        bevel_tl_rest
                    } else if hovered.get() {
                        bevel_br_hover
                    } else {
                        bevel_br_rest
                    }
                }),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(px(unit))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        transparent
                    } else if pressed.get() {
                        bevel_tl_rest
                    } else if hovered.get() {
                        bevel_br_hover
                    } else {
                        bevel_br_rest
                    }
                }),
        );

    let header = crate::foundation::bind_component_focus(nsh_base::button(), focused, move || {
        disabled_prop.get()
    })
    .disabled(move || disabled_prop.get())
    .cursor(move || {
        if disabled_prop.get() {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        }
    })
    .expanded(move || Some(is_open()))
    .on_mouse_enter(move |_: &MouseEvent| {
        if !disabled_prop.get() {
            hovered.set(true);
        }
    })
    .on_mouse_leave(move |_: &MouseEvent| {
        hovered.set(false);
        pressed.set(false);
    })
    .on_press_down(move |_: &()| {
        if !disabled_prop.get() {
            pressed.set(true);
        }
    })
    .on_press_up(move |_: &()| {
        pressed.set(false);
    })
    .on_press(move |_: &()| {
        pressed.set(false);
        if !disabled_prop.get() {
            let next = !is_open();
            internal.set(next);
            cx.emit(AccordionEvent::ExpandedChange(next));
        }
    })
    .child(
        view()
            .relative()
            .z_index(1)
            .flex_col()
            .w_full()
            .min_h(px(header_min_h))
            .border(px(st.border_width))
            .border_color(move || {
                if disabled_prop.get() {
                    border_disabled
                } else if crate::foundation::is_focus_ring_visible(focused) {
                    focus_color
                } else {
                    st.border
                }
            })
            .transition_colors()
            .duration(DURATION_FOCUS_MS)
            .ease_out()
            .child(face),
    );

    let header_box = view()
        .w_full()
        .flex_col()
        .z_index(10)
        .style_with(move |s| {
            if sticky_prop.get() && is_open() {
                s.sticky().top(px(0.0))
            } else {
                s.relative()
            }
        })
        .child(header);

    // Mount `props.children` ONCE and toggle visibility/height reactively so collapsing
    // and re-expanding never triggers `a view places its children once`.
    // Flush shared 2px border seam with header (`mt(-unit)`, zero gap, matching Bedrock `Accordion`).
    let body = view()
        .relative()
        .z_index(1)
        .flex_col()
        .w_full()
        .bind_opacity(&body_opacity)
        .bind_translate_y(&body_y)
        .style_with(move |s| {
            if is_open() {
                s.mt(px(-unit))
            } else {
                s.h(px(0.0))
                    .mt(px(0.0))
                    .overflow_hidden()
                    .pointer_events(PointerEvents::None)
            }
        })
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                view()
                    .w_full()
                    .p(px(st.padding))
                    .bg(st.bg)
                    .border(px(st.border_width))
                    .border_color(st.border)
                    .child(
                        text("")
                            .text_color(body_fg)
                            .text_size(px(body_size))
                            .line_height(px(20.0 * scale))
                            .child(child),
                    )
                    .into_element()
            } else {
                child.into_element()
            }
        });

    view().flex_col().w_full().child(header_box).child(body)
}

/// Terminal (Cells) representation of [`Accordion`].
pub fn terminal_accordion_snapshot(title: &str, expanded: bool, body: &str) -> String {
    if expanded {
        format!("▾ {title}\n  {body}")
    } else {
        format!("▸ {title}")
    }
}
