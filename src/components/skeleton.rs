//! `Skeleton`: Minecraft Bedrock OreUI pixel-art loading skeleton (`ore-skeleton`).
//!
//! Renders sharp-cornered pixel placeholder blocks with an infinite UI-thread 4-step
//! pixel-stepped pulse (`1200ms step-start`, zero JS/CPU overhead), automatically snapping
//! to a calm static fill under `HostSignals::reduced_motion`.

use nsh_core::prelude::*;

use crate::{foundation::motion::play_skeleton_pulse, theme::theme};

/// Shape preset for [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SkeletonVariant {
    /// Generic sharp-cornered OreUI block (cards, banners, thumbnails).
    #[default]
    Rect,
    /// One or more text lines (`lines` prop); when `lines > 1`, the last line is shortened to `65%`.
    Text,
    /// Sharp-cornered `44 × 44pt` square avatar placeholder matching [`crate::Avatar`].
    Avatar,
}

/// Props for [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    /// Shape preset (`rect` | `text` | `avatar`).
    #[prop(default)]
    pub variant: Prop<SkeletonVariant>,
    /// Optional explicit width in points (scaled by `ui_scale`; defaults to `w_full()` for `rect`/`text`).
    pub width: Prop<Option<f32>>,
    /// Optional explicit height in points (scaled by `ui_scale`).
    pub height: Prop<Option<f32>>,
    /// Number of text placeholder rows when `variant` is `Text` (default `1`).
    #[prop(default = 1)]
    pub lines: Prop<u32>,
    /// Enables pixel-stepped pulse animation (automatically disabled under `ReducedMotion`).
    #[prop(default = true)]
    pub animated: Prop<bool>,
    /// Renders crisp `2px` `#1E1E1F` outer pixel border (default `true`).
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    /// Accessibility status label (default `"Loading"`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// OreUI pixel-stepped loading skeleton supporting `Rect`, multi-line `Text`, and `Avatar` presets.
#[component]
pub fn Skeleton(props: SkeletonProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let reduced = t.signals.reduced_motion;

    let variant_prop = props.variant;
    let width_prop = props.width;
    let height_prop = props.height;
    let lines_prop = props.lines;
    let animated_prop = props.animated;
    let bordered_prop = props.bordered;

    let pulse_opacity = animated_value(0.75);
    effect(move || {
        play_skeleton_pulse(&pulse_opacity, animated_prop.get(), reduced);
    });

    let sk_bg = st.skeleton_bg;
    let sk_hi = st.skeleton_highlight;
    let border_col = st.border;

    let make_block = |w_opt: Option<f32>, w_rel: Option<f32>, h_pt: f32| {
        let mut block = view()
            .relative()
            .h(px(h_pt))
            .bg(sk_bg)
            .border(move || px(if bordered_prop.get() { unit } else { 0.0 }))
            .border_color(border_col)
            .child(
                view()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .h(px(unit * 2.0))
                    .pointer_events(PointerEvents::None)
                    .bg(sk_hi),
            );
        block = if let Some(w) = w_opt {
            block.w(px(w * scale))
        } else if let Some(frac) = w_rel {
            block.w(relative(frac))
        } else {
            block.w_full()
        };
        block
    };

    let variant = variant_prop.get();
    let w_opt = width_prop.get();
    let h_opt = height_prop.get();

    let mut root = view()
        .flex_col()
        .gap(px(space_step * 2.0))
        .bind_opacity(&pulse_opacity)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from("Loading"))
        });

    match variant {
        SkeletonVariant::Avatar => {
            let side = h_opt.or(w_opt).unwrap_or(44.0);
            root = root
                .flex_shrink_0()
                .child(make_block(Some(side), None, side * scale));
        }
        SkeletonVariant::Text => {
            let line_count = lines_prop.get().clamp(1, 12);
            let line_h = h_opt.unwrap_or(16.0) * scale;
            root = root.w_full();
            for i in 0..line_count {
                let is_last_of_multi = line_count > 1 && i + 1 == line_count;
                let w_rel = if is_last_of_multi && w_opt.is_none() {
                    Some(0.65)
                } else {
                    None
                };
                root = root.child(make_block(w_opt, w_rel, line_h));
            }
        }
        SkeletonVariant::Rect => {
            let rect_h = h_opt.unwrap_or(72.0) * scale;
            if w_opt.is_none() {
                root = root.w_full();
            }
            root = root.child(make_block(w_opt, None, rect_h));
        }
    }

    root
}

/// Terminal (Cells) representation of [`Skeleton`].
pub fn terminal_skeleton_snapshot(lines: usize, width: usize) -> String {
    let n = lines.max(1);
    let w = width.max(4);
    (0..n)
        .map(|i| {
            let len = if n > 1 && i + 1 == n {
                (w * 2 / 3).max(3)
            } else {
                w
            };
            "▒".repeat(len)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
