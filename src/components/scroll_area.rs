//! `ScrollArea`: OreUI styled scrollable region (`ore-scrollbar`) with MC Bedrock 3D Scrollbar.
//!
//! Strictly respects `docs/nsh-ui-development.md` §1.2:
//! **never overrides native platform scroll physics, inertia, or bounce**.
//! Delegates scrolling to the native `scroll()` backend and overlays an `nsh_base::scrollbar()`
//! scaled by `ui_scale` with hover darkening and RTL placement support.

use nsh_core::{ScrollbarSetting, prelude::*};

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
    /// Accessibility label for the scroll region.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Scrollable content.
    pub children: Prop<Children>,
}

/// Native-physics scrollable container with Minecraft Bedrock 3D beveled scrollbar.
#[component]
pub fn ScrollArea(props: ScrollAreaProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let show_bar = props.show_scrollbar.get();
    let bordered_prop = props.bordered;
    let max_h_prop = props.max_height;
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let rtl = t.signals.direction == Direction::Rtl;
    let scroll_ref = element_ref();
    let rail_hovered = signal(false);

    let mut sv = scroll()
        .element_ref(&scroll_ref)
        .flex_col()
        .flex_1()
        .w_full()
        .scrollbar(if show_bar {
            ScrollbarSetting::Hidden
        } else {
            ScrollbarSetting::Shown
        })
        .optional_label(props.accessibility_label)
        .child(props.children);

    if show_bar {
        let gutter = px(20.0 * scale);
        sv = if rtl { sv.pl(gutter) } else { sv.pr(gutter) };
    }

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
        // and 4px `#58585a` bottom 3D shadow lip.
        let mut rail = view()
            .absolute()
            .top(px(unit))
            .bottom(px(unit))
            .w(px(12.0 * scale))
            .flex_col()
            .items_center()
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
