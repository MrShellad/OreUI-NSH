//! `Rating`: Official Minecraft Bedrock 1.27 pixel star rating (`AverageRating` / `iconStarGolden`).
//!
//! Renders procedural crisp pixel-art 5-point stars (`#F7DB53` golden fill + `#1E1E1F` outline,
//! `#58585A` empty fill + `#8C8D90` highlight) supporting:
//! - Fractional read-only display (e.g. `4.5 ★ (128)` with half-filled stars)
//! - Interactive star picking with hover preview, flush `2px` white focus ring, `Cursor::Pointer`
//!   / `Cursor::NotAllowed`, and keyboard step helpers via [`RatingState`].

use nsh_core::{Color, element::is_desktop, prelude::*};

use crate::{
    foundation::{MIN_TOUCH_TARGET_PT, Size},
    theme::theme,
};

/// Pure Rust SSOT state machine for [`Rating`] keyboard stepping & clamping.
#[derive(Debug, Clone, PartialEq)]
pub struct RatingState {
    /// Maximum star count (usually `5`).
    pub max: u32,
    /// Current clamped rating value (`0.0..=max`).
    pub value: f32,
}

impl RatingState {
    /// Create a clamped rating state.
    pub fn new(max: u32, initial: f32) -> Self {
        let m = max.max(1);
        Self {
            max: m,
            value: initial.clamp(0.0, m as f32),
        }
    }

    /// Step the rating by `delta` whole stars (`+1` or `-1`). Returns `Some(new_value)` if changed.
    pub fn step(&mut self, delta: i32) -> Option<f32> {
        let next = (self.value.round() + delta as f32).clamp(0.0, self.max as f32);
        if (next - self.value).abs() > f32::EPSILON {
            self.value = next;
            Some(next)
        } else {
            None
        }
    }
}

/// Props for [`Rating`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingProps {
    /// Controlled rating value (`0.0..=max`, supports `.5` half stars in read-only mode).
    pub value: Prop<Option<f32>>,
    /// Uncontrolled initial rating value (default `0.0`).
    #[prop(default = 0.0)]
    pub default_value: Prop<f32>,
    /// Total number of stars (default `5`).
    #[prop(default = 5)]
    pub max: Prop<u32>,
    /// Visual preset controlling star pixel size (`sm` | `md` | `lg`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables user picking (pure display mode, e.g. marketplace average rating).
    #[prop(default)]
    pub is_read_only: Prop<bool>,
    /// Disables interaction and dims stars.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Shows numeric score next to the stars (e.g. `4.5`).
    #[prop(default)]
    pub show_value: Prop<bool>,
    /// Optional review count shown in parentheses (e.g. `(128)`).
    pub count: Prop<Option<u32>>,
    /// Optional label rendered above or beside the rating row.
    pub label: Prop<Option<SharedString>>,
    /// Accessibility label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Rating`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatingEvent {
    /// Emitted when the user picks a new star rating.
    #[args(value)]
    Change(f32),
}

/// Procedural 7×7 pixel-art star pattern (1 = star body, 0 = transparent).
const STAR_BITMAP: [[u8; 7]; 7] = [
    [0, 0, 0, 1, 0, 0, 0],
    [0, 0, 1, 1, 1, 0, 0],
    [1, 1, 1, 1, 1, 1, 1],
    [0, 1, 1, 1, 1, 1, 0],
    [0, 1, 1, 1, 1, 1, 0],
    [1, 1, 0, 0, 0, 1, 1],
    [1, 0, 0, 0, 0, 0, 1],
];

#[derive(Clone, Copy)]
struct StarPalette {
    filled: Color,
    empty: Color,
    empty_hi: Color,
    outline: Color,
    disabled: Color,
}

/// Render a single crisp pixel-art star with optional half-fill support.
fn render_pixel_star(
    index: usize,
    px_unit: f32,
    palette: StarPalette,
    active_val: impl Fn() -> f32 + Clone + 'static,
    disabled_fn: impl Fn() -> bool + Clone + 'static,
) -> impl IntoElement {
    let transparent = crate::theme::primitive::TRANSPARENT;
    let star_idx = (index + 1) as f32;

    let mut rows = view().flex_col().gap(px(0.0));
    for (r_idx, row) in STAR_BITMAP.iter().enumerate() {
        let mut line = view().flex_row().gap(px(0.0));
        for (c_idx, &bit) in row.iter().enumerate() {
            let av = active_val.clone();
            let dis = disabled_fn.clone();
            let cell_bg = move || {
                if bit == 0 {
                    // Draw a subtle 1-pixel drop outline directly beneath lit pixels.
                    if r_idx > 0 && STAR_BITMAP[r_idx - 1][c_idx] == 1 {
                        return palette.outline;
                    }
                    return transparent;
                }
                if dis() {
                    return palette.disabled;
                }
                let v = av();
                let is_lit = if v >= star_idx - 0.15 {
                    true
                } else if v >= star_idx - 0.65 {
                    c_idx < 4
                } else {
                    false
                };
                if is_lit {
                    palette.filled
                } else if r_idx <= 2 {
                    palette.empty_hi
                } else {
                    palette.empty
                }
            };
            line = line.child(view().w(px(px_unit)).h(px(px_unit)).bg(cell_bg));
        }
        rows = rows.child(line);
    }
    rows
}

/// Official Bedrock 1.27 pixel star rating (`AverageRating` / `iconStarGolden`).
#[component]
pub fn Rating(props: RatingProps, cx: Scope<RatingEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let desktop = is_desktop();

    let value_prop = props.value;
    let internal = signal(props.default_value.get());
    let hover_val = signal::<Option<f32>>(None);
    let focused_idx = signal::<Option<usize>>(None);

    let max_stars = props.max.get().clamp(1, 10) as usize;
    let size_val = props.size.get();
    let readonly_prop = props.is_read_only;
    let disabled_prop = props.is_disabled;
    let show_val_prop = props.show_value;
    let count_prop = props.count;
    let label_prop = props.label;

    let current = move || {
        value_prop
            .get()
            .unwrap_or_else(|| internal.get())
            .clamp(0.0, max_stars as f32)
    };
    let display_val = move || hover_val.get().unwrap_or_else(current);
    let interactive = move || !readonly_prop.get() && !disabled_prop.get();

    let px_unit = match size_val {
        Size::Sm => 2.0 * scale,
        Size::Md => 3.0 * scale,
        Size::Lg => 4.0 * scale,
    };

    let star_palette = StarPalette {
        filled: st.star_filled,
        empty: st.star_empty,
        empty_hi: st.star_empty_highlight,
        outline: st.star_outline,
        disabled: t.semantic.text_disabled,
    };
    let text_primary = t.semantic.text_primary;
    let text_muted = t.semantic.text_muted;
    let focus_ring = t.semantic.border_focus;
    let transparent = crate::theme::primitive::TRANSPARENT;
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;

    let touch_pad_y = if desktop {
        unit
    } else {
        ((MIN_TOUCH_TARGET_PT - px_unit * 7.0) * 0.5).max(unit)
    };

    let mut star_row = view()
        .flex_row()
        .items_center()
        .gap(px(space_step))
        .on_mouse_leave(move |_: &MouseEvent| hover_val.set(None));

    for idx in 0..max_stars {
        let star_score = (idx + 1) as f32;
        let star_glyph = render_pixel_star(
            idx,
            px_unit,
            star_palette,
            display_val,
            move || disabled_prop.get(),
        );

        let item = nsh_base::button()
            .disabled(move || !interactive())
            .focusable(interactive)
            .cursor(move || {
                if disabled_prop.get() {
                    Cursor::NotAllowed
                } else if readonly_prop.get() {
                    Cursor::Default
                } else {
                    Cursor::Pointer
                }
            })
            .accessibility_label(SharedString::from(format!(
                "{} / {} stars",
                idx + 1,
                max_stars
            )))
            .on_mouse_enter(move |_: &MouseEvent| {
                if interactive() {
                    hover_val.set(Some(star_score));
                }
            })
            .on_press(move |_: &()| {
                if interactive() {
                    internal.set(star_score);
                    cx.emit(RatingEvent::Change(star_score));
                }
            })
            .child(
                view()
                    .p(px(unit))
                    .py(px(touch_pad_y))
                    .border(px(unit))
                    .border_color(move || {
                        if interactive() && focused_idx.get() == Some(idx) {
                            focus_ring
                        } else {
                            transparent
                        }
                    })
                    .on_focus(move |_: &()| {
                        if interactive() {
                            focused_idx.set(Some(idx));
                        }
                    })
                    .on_blur(move |_: &()| {
                        if focused_idx.get() == Some(idx) {
                            focused_idx.set(None);
                        }
                    })
                    .child(star_glyph),
            );

        star_row = star_row.child(item);
    }

    let stars_and_meta = view()
        .flex_row()
        .items_center()
        .gap(px(space_step * 2.0))
        .child(star_row)
        .child(when(
            move || show_val_prop.get(),
            move || {
                text(move || format!("{:.1}", display_val()))
                    .text_color(text_primary)
                    .text_size(px(body_font))
                    .line_height(px(20.0 * scale))
                    .font_weight(FontWeight::BOLD)
            },
        ))
        .child(when(
            move || count_prop.get().is_some(),
            move || {
                text(move || format!("({})", count_prop.get().unwrap_or(0)))
                    .text_color(text_muted)
                    .text_size(px(sm_font))
                    .line_height(px(20.0 * scale))
            },
        ));

    let _ = props.accessibility_label.get();

    view()
        .flex_col()
        .gap(px(space_step))
        .child(when(
            move || label_prop.get().is_some(),
            move || {
                text(move || label_prop.get().unwrap_or_default())
                    .text_color(text_primary)
                    .text_size(px(body_font))
                    .line_height(px(20.0 * scale))
            },
        ))
        .child(stars_and_meta)
}

/// Terminal (Cells) representation of [`Rating`].
pub fn terminal_rating_snapshot(value: f32, max: usize, count: Option<u32>) -> String {
    let mut stars = String::with_capacity(max);
    for i in 1..=max {
        let idx = i as f32;
        if value >= idx - 0.15 {
            stars.push('★');
        } else if value >= idx - 0.65 {
            stars.push('⯨');
        } else {
            stars.push('☆');
        }
    }
    match count {
        Some(n) => format!("{stars} {value:.1} ({n})"),
        None => format!("{stars} {value:.1}"),
    }
}
