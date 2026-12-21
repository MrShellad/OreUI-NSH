//! `Bubble`: Official Minecraft Bedrock 1.27 rich guidance popover (`bubbleBase` / `bubbleAction`).
//!
//! Matches `menus-theme` / `menus-atlas` (`bubble_action_default`):
//! - Anchored interactive popover backed by `nsh_base::popover()` with automatic placement
//!   flipping, outside-press dismissal, `Esc` dismissal, and trigger focus restoration.
//! - Authentic Bedrock bubble frame: `2px` `#1E1E1F` outer border + `4px` `#8B8B8B` inner
//!   pixel rim + `#5D5D5D` body fill + `2px` `rgba(0,0,0,0.2)` drop shadow.
//! - Supports rich content (`#[prop(lazy)] children`), optional header `title` + close button,
//!   and optional `footer` action slot (distinct from text-only `Tooltip`).

use nsh_core::prelude::*;

use crate::{
    foundation::{BoxBorder, motion::play_bubble_pop, render_box},
    theme::theme,
};

/// Props for [`Bubble`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleProps {
    /// Controlled open state (`None` = uncontrolled).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Preferred anchor placement relative to trigger (default `Bottom`).
    #[prop(default = Placement::Bottom)]
    pub placement: Prop<Placement>,
    /// Alignment along the placement edge (default `Center`).
    #[prop(default = Align::Center)]
    pub align: Prop<Align>,
    /// Optional header title rendered at the top of the bubble.
    pub title: Prop<Option<SharedString>>,
    /// Maximum bubble width in points (scaled by `ui_scale`, default `320.0`).
    #[prop(default = 320.0)]
    pub max_width: Prop<f32>,
    /// Whether pressing `Esc` closes the bubble (default `true`).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether clicking outside closes the bubble (default `true`).
    #[prop(default = true)]
    pub close_on_outside_click: Prop<bool>,
    /// Trigger element that toggles and anchors the bubble.
    pub trigger: Prop<Option<Slot>>,
    /// Optional footer action slot inside the bubble (e.g. `"知道了"` `Button`).
    pub footer: Prop<Option<Slot>>,
    /// Rich popover body content (lazily created per opening).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Bubble`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BubbleEvent {
    /// Emitted when open state changes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the bubble finishes closing.
    Close,
}

/// Official Bedrock 1.27 rich anchored popover (`bubbleBase` / `bubbleAction`).
#[component]
pub fn Bubble(props: BubbleProps, cx: Scope<BubbleEvent>) -> impl IntoElement {
    let t = theme();
    let ot = t.component.overlay;
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;

    let open_prop = props.open;
    let internal_open = signal(props.default_open.get());
    let title_prop = props.title;
    let max_w_prop = props.max_width;
    let footer_prop = props.footer;
    let close_esc_prop = props.close_on_escape;
    let close_out_prop = props.close_on_outside_click;

    let text_primary = t.semantic.text_primary;
    let body_size = t.semantic.font_size_body;
    let sm_size = t.semantic.font_size_sm;
    let drop_shadow = st.drop_shadow;
    let bubble_bg = ot.bubble_bg;
    let bubble_rim = ot.bubble_rim;
    let bubble_border = ot.bubble_border;
    let divider_color = st.divider;
    let children_prop = props.children;

    let placement_prop = props.placement;
    let align_prop = props.align;
    let reduced = t.signals.reduced_motion;
    let is_open = move || open_prop.get().unwrap_or_else(|| internal_open.get());
    let set_open = move |next: bool| {
        internal_open.set(next);
        cx.emit(BubbleEvent::OpenChange(next));
        if !next {
            cx.emit(BubbleEvent::Close);
        }
    };

    let anchor_ref = element_ref();
    let trigger_wrapper = view()
        .element_ref(&anchor_ref)
        .on_press(move |_: &()| {
            if open_prop.get().is_none() {
                set_open(!internal_open.get());
            }
        })
        .child(props.trigger.get().map(Slot::element));

    view()
        .flex_col()
        .child(trigger_wrapper)
        .child(when(is_open, move || {
            let body_children = view()
                .flex_col()
                .w_full()
                .gap(px(space_step * 2.0))
                .child(children_prop);

            let inner = view()
                .flex_col()
                .w_full()
                .bg(bubble_bg)
                .p(px(space_step * 3.0))
                .gap(px(space_step * 2.0))
                .child(when(
                    move || title_prop.get().is_some(),
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(space_step * 2.0))
                            .pb(px(space_step * 2.0))
                            .border_b(px(unit))
                            .border_color(divider_color)
                            .child(
                                text(move || title_prop.get().unwrap_or_default())
                                    .text_color(text_primary)
                                    .text_size(px(body_size))
                                    .line_height(px(20.0 * scale))
                                    .font_weight(FontWeight::BOLD),
                            )
                            .child(
                                nsh_base::button()
                                    .cursor_pointer()
                                    .accessibility_label(SharedString::from("Close"))
                                    .on_press(move |_: &()| set_open(false))
                                    .child(
                                        view()
                                            .px(px(unit * 2.0))
                                            .py(px(unit))
                                            .child(
                                                text("✕")
                                                    .text_color(text_primary)
                                                    .text_size(px(sm_size)),
                                            ),
                                    ),
                            )
                    },
                ))
                .child(body_children)
                .child(when(
                    move || footer_prop.get().is_some(),
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .pt(px(space_step * 2.0))
                            .gap(px(space_step * 2.0))
                            .child(footer_prop.get().map(Slot::element))
                    },
                ));

            // Official Bedrock 1.27 `bubble_action_default`:
            // 2px `#1E1E1F` outer frame + 4px `#8B8B8B` inner bevel rim + `#5D5D5D` interior + 2px pixel drop shadow.
            let framed = view()
                .flex_col()
                .w_full()
                .bg(bubble_rim)
                .p(px(unit * 2.0))
                .border(px(unit))
                .border_color(bubble_border)
                .child(inner);

            // Official Bedrock 1.27 `Bubble` spring pop-in (`350ms cubic-bezier(0.34, 1.56, 0.64, 1)`).
            let pop_opacity = animated_value(1.0);
            let pop_scale = animated_value(1.0);
            play_bubble_pop(&pop_opacity, &pop_scale, reduced);

            overlay()
                .anchor_or_trigger(None::<nsh_core::element::ElementTarget>, &anchor_ref)
                .placement(placement_prop)
                .align(align_prop)
                .offset(px(space_step * 2.0))
                .margin(px(space_step * 3.0))
                .on_press_outside(move |_: &Point<Points>| {
                    if close_out_prop.get() {
                        set_open(false);
                    }
                })
                .on_cancel(move |_: &()| {
                    if close_esc_prop.get() {
                        set_open(false);
                    }
                })
                .child(
                    view()
                        .relative()
                        .flex_col()
                        .max_w(move || px(max_w_prop.get() * scale))
                        .pr(px(unit))
                        .pb(px(unit))
                        .bind_opacity(&pop_opacity)
                        .bind_scale(&pop_scale)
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
                        .child(framed),
                )
        }))
}

/// Terminal (Cells) representation of [`Bubble`].
pub fn terminal_bubble_snapshot(title: Option<&str>, body: &str, width: usize) -> String {
    render_box(title, &[body], BoxBorder::Rounded, width)
}
