//! `ScrollArea`: OreUI styled scrollable region (`ore-scrollbar`) with MC Bedrock 3D Scrollbar.
//!
//! Strictly respects `docs/nsh-ui-development.md` §1.2:
//! **never overrides native platform scroll physics, inertia, or bounce**.
//! Delegates scrolling to the native `scroll()` backend and overlays an `nsh_base::scrollbar()`
//! scaled by `ui_scale` with hover darkening and RTL placement support.

use std::{cell::Cell, rc::Rc};

use nsh_core::{
    ScrollbarSetting,
    element::{ScrollEvent, is_desktop},
    prelude::*,
};

use crate::{
    foundation::{BevelState, BevelStyle},
    theme::{Direction, OreVariant, theme},
};

/// Props for [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// Optional fixed maximum height in points (scaled by `ui_scale`).
    pub max_height: Prop<Option<f32>>,
    /// Whether to frame the scrollable area with OreUI's sunken border.
    #[prop(default)]
    pub bordered: Prop<bool>,
    /// Whether to show the custom Minecraft Bedrock 3D scrollbar overlay (default `true`).
    #[prop(default = true)]
    pub show_scrollbar: Prop<bool>,
    /// Optional programmatic vertical scroll offset in points (`>= 0.0`).
    ///
    /// Applied on initial mount (waiting for content layout if non-zero) and whenever
    /// `scroll_y` or `scroll_seq` changes. User scrolling is never fought once applied.
    pub scroll_y: Prop<Option<f32>>,
    /// Monotonic sequence counter paired with `scroll_y` so callers can re-trigger a scroll
    /// command to the same offset (e.g. resetting back to `0.0` after switching tabs).
    #[prop(default)]
    pub scroll_seq: Prop<u32>,
    /// Accessibility label for the scroll region.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Scrollable content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrollAreaEvent {
    /// Emitted when the vertical scroll offset changes meaningfully (`> 0.5pt`).
    #[args(offset_y)]
    Scroll(f32),
}

/// Native-physics scrollable container with Minecraft Bedrock 3D beveled scrollbar.
#[component]
pub fn ScrollArea(props: ScrollAreaProps, cx: Scope<ScrollAreaEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    // Desktop / Steam Deck renders the 20pt Bedrock 3D scrollbar track; mobile touch viewports
    // rely on direct touch scrolling and skip the permanent 20pt gutter to maximize content width.
    let show_bar = props.show_scrollbar.get() && is_desktop();
    let bordered_prop = props.bordered;
    let max_h_prop = props.max_height;
    let scroll_y_prop = props.scroll_y;
    let scroll_seq_prop = props.scroll_seq;
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let rtl = t.signals.direction == Direction::Rtl;
    let scroll_ref = element_ref();
    let rail_hovered = signal(false);
    let needs_scroll = signal(false);

    let pending_restore_y: Rc<Cell<Option<f32>>> = Rc::new(Cell::new(None));
    let last_emitted_y: Rc<Cell<f32>> = Rc::new(Cell::new(f32::NAN));

    {
        let pending_restore_y = Rc::clone(&pending_restore_y);
        let last_emitted_y = Rc::clone(&last_emitted_y);
        effect(move || {
            let _seq = scroll_seq_prop.get();
            if let Some(raw_y) = scroll_y_prop.get() {
                let target_y = if raw_y.is_finite() {
                    raw_y.max(0.0)
                } else {
                    0.0
                };
                pending_restore_y.set(Some(target_y));
                last_emitted_y.set(f32::NAN);
                scroll_ref.scroll_to(point(px(0.0), px(target_y)), false);
            }
        });
    }

    {
        let pending_restore_y = Rc::clone(&pending_restore_y);
        let last_emitted_y = Rc::clone(&last_emitted_y);
        watch_scroll(
            move || scroll_ref.node(),
            move |e: &ScrollEvent| {
                let max_scroll = (e.content_size.height.0 - e.size.height.0).max(0.0);
                let overflows = max_scroll > 1.0;
                if needs_scroll.get_untracked() != overflows {
                    needs_scroll.set(overflows);
                }

                let cur_y = e.offset.y.0.max(0.0);

                if let Some(target_y) = pending_restore_y.get() {
                    if target_y <= 0.5 {
                        if cur_y > 1.5 {
                            scroll_ref.scroll_to(point(px(0.0), px(0.0)), false);
                            return;
                        }
                        pending_restore_y.set(None);
                    } else {
                        // On fresh remount, frame 0 may report `content_size <= size` before
                        // children finish layout. Hold `pending_restore_y` and avoid emitting a
                        // spurious `0.0` until content actually overflows so we can restore
                        // accurately without clobbering the caller's saved scroll offset.
                        if !overflows {
                            return;
                        }
                        let clamped = target_y.min(max_scroll);
                        pending_restore_y.set(None);
                        if (cur_y - clamped).abs() > 1.5 {
                            scroll_ref.scroll_to(point(px(0.0), px(clamped)), false);
                            return;
                        }
                    }
                }

                let prev_y = last_emitted_y.get();
                if prev_y.is_nan() || (cur_y - prev_y).abs() > 0.5 {
                    last_emitted_y.set(cur_y);
                    cx.emit(ScrollAreaEvent::Scroll(cur_y));
                }
            },
        );
    }

    let gutter_pt = 20.0 * scale;
    let sv = scroll()
        .element_ref(&scroll_ref)
        .flex_col()
        .flex_1()
        .w_full()
        .scrollbar(if show_bar {
            ScrollbarSetting::Hidden
        } else {
            ScrollbarSetting::Shown
        })
        .style_with(move |s| {
            if show_bar && needs_scroll.get() {
                if rtl {
                    s.pl(px(gutter_pt))
                } else {
                    s.pr(px(gutter_pt))
                }
            } else if rtl {
                s.pl(px(0.0))
            } else {
                s.pr(px(0.0))
            }
        })
        .optional_label(props.accessibility_label)
        .child(props.children);

    let mut wrapper = view()
        .relative()
        .flex_row()
        .flex_1()
        .w_full()
        .style_with(move |mut s| {
            if let Some(mh) = max_h_prop.get() {
                s = s.max_h(px(mh * scale));
            }
            if bordered_prop.get() {
                s = s
                    .bg(st.bg_sunken)
                    .border(px(st.border_width))
                    .border_color(st.border);
            }
            s
        })
        .child(sv);

    if show_bar {
        let it = t.component.input;
        let b_hover = BevelStyle::for_variant(&t, OreVariant::Secondary, BevelState::Hover);

        // Official Bedrock 1.27 (`index.css`) scrollbar geometry:
        // 4px `#58585a` track, 12px (`1.2rem`) `#e6e8eb` thumb with 2px `#000000` border
        // and 4px `#58585a` bottom 3D shadow lip. Auto-hides track & thumb completely
        // whenever content fits without vertical overflow.
        let mut rail = view()
            .absolute()
            .top(px(unit))
            .bottom(px(unit))
            .w(px(12.0 * scale))
            .flex_col()
            .items_center()
            .style_with(move |s| {
                if needs_scroll.get() {
                    s.opacity(1.0).pointer_events(PointerEvents::Auto)
                } else {
                    s.opacity(0.0).pointer_events(PointerEvents::None)
                }
            })
            .on_mouse_enter(move |_: &MouseEvent| rail_hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| rail_hovered.set(false))
            .child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .w(px(t.semantic.space_step))
                    .bg(it.scrollbar_track_bg),
            )
            .child(
                nsh_base::scrollbar()
                    .scroll(scroll_ref)
                    .mode(nsh_base::ScrollbarMode::Always)
                    .min_thumb_length(px(40.0 * scale))
                    .thumb_style(move |s| {
                        let fill = if rail_hovered.get() {
                            b_hover.fill
                        } else {
                            it.scrollbar_thumb_bg
                        };
                        s.w_full()
                            .cursor(Cursor::Grab)
                            .bg(fill)
                            .border(px(unit))
                            .border_color(it.scrollbar_thumb_border)
                            .border_b(px(unit * 3.0))
                    })
                    .w_full()
                    .h_full(),
            );
        rail = if rtl {
            rail.left(px(unit))
        } else {
            rail.right(px(unit))
        };

        wrapper = wrapper.child(rail);
    }

    wrapper
}

/// Terminal (Cells) scroll indicator bar helper (`█` thumb on `░` track).
pub fn terminal_scrollbar_column(height: usize, scroll_ratio: f32) -> Vec<char> {
    if height == 0 {
        return Vec::new();
    }
    let thumb_idx = ((scroll_ratio.clamp(0.0, 1.0)) * ((height - 1) as f32)).round() as usize;
    (0..height)
        .map(|i| if i == thumb_idx { '█' } else { '░' })
        .collect()
}
