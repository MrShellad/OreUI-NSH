//! `Carousel` & `CarouselSlide`: Minecraft Bedrock Marketplace / featured-banner carousel.
//!
//! Features:
//! - Deterministic `CarouselState` with wrapping (`loop_slides`) or clamped boundaries.
//! - Left / right 3D beveled OreUI arrow buttons with procedural pixel arrows (`<` / `>`)
//!   and keyboard `ArrowLeft` / `ArrowRight` / `Home` / `End` navigation (RTL-aware).
//! - Bottom crisp pixel-block pagination indicators (active wide green block vs muted dark blocks).
//! - All slides stay mounted once (toggle via `CarouselContext`) for zero-remount stability and
//!   optional fixed `height` for Zero Layout Shift across slides.

use std::rc::Rc;

use nsh_core::{Color, element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, BoxBorder, MIN_TOUCH_TARGET_PT, motion::DURATION_PRESS_MS,
        ore_bevel_box_reactive, render_box,
    },
    theme::{Direction, OreVariant, theme},
};

/// Pure Rust state machine for [`Carousel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarouselState {
    /// Total number of slides (`>= 1`).
    pub count: usize,
    /// Current zero-based slide index.
    pub active_index: usize,
    /// Whether `prev()` / `next()` wrap around ends.
    pub loop_slides: bool,
}

impl CarouselState {
    /// Create a new [`CarouselState`] clamped to valid bounds.
    pub fn new(count: usize, active_index: usize, loop_slides: bool) -> Self {
        let count = count.max(1);
        Self {
            count,
            active_index: active_index.min(count - 1),
            loop_slides,
        }
    }

    /// Advance to the next slide; returns the new index if it changed.
    pub fn next_slide(&mut self) -> Option<usize> {
        if self.count <= 1 {
            return None;
        }
        let target = if self.active_index + 1 < self.count {
            self.active_index + 1
        } else if self.loop_slides {
            0
        } else {
            return None;
        };
        self.active_index = target;
        Some(target)
    }

    /// Step to the previous slide; returns the new index if it changed.
    pub fn prev_slide(&mut self) -> Option<usize> {
        if self.count <= 1 {
            return None;
        }
        let target = if self.active_index > 0 {
            self.active_index - 1
        } else if self.loop_slides {
            self.count - 1
        } else {
            return None;
        };
        self.active_index = target;
        Some(target)
    }

    /// Jump directly to `index` (clamped); returns `Some(new_index)` if changed.
    pub fn go_to(&mut self, index: usize) -> Option<usize> {
        let clamped = index.min(self.count - 1);
        if clamped == self.active_index {
            None
        } else {
            self.active_index = clamped;
            Some(clamped)
        }
    }
}

#[derive(Clone)]
struct CarouselContext {
    active_index: Rc<dyn Fn() -> u32>,
}

/// Props for [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Total number of [`CarouselSlide`] items (default `1`).
    #[prop(default = 1)]
    pub slide_count: Prop<u32>,
    /// Controlled zero-based active slide index.
    pub active_index: Prop<Option<u32>>,
    /// Uncontrolled initial zero-based slide index (default `0`).
    #[prop(default)]
    pub default_index: Prop<u32>,
    /// Wraps from last slide to first and vice versa (default `true`).
    #[prop(default = true)]
    pub loop_slides: Prop<bool>,
    /// Shows left/right 3D beveled navigation buttons (default `true`).
    #[prop(default = true)]
    pub show_arrows: Prop<bool>,
    /// Shows bottom clickable pixel-block pagination indicators (default `true`).
    #[prop(default = true)]
    pub show_indicators: Prop<bool>,
    /// Optional fixed viewport height in points (scaled by `ui_scale`, enforces Zero Layout Shift).
    pub height: Prop<Option<f32>>,
    /// Disables all carousel navigation controls.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Accessibility label for the carousel region.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`CarouselSlide`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Carousel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// Emitted when the active slide index changes.
    #[args(index)]
    Change(u32),
}

fn pixel_arrow(point_right: bool, color: impl Fn() -> Color + 'static, unit: f32) -> View {
    // Crisp 4u × 7u (`8 × 14pt`) symmetric diagonal pixel arrow (`<` or `>`).
    let color = Rc::new(color);
    let mut arrow = view().relative().w(px(unit * 4.0)).h(px(unit * 7.0));
    for row in 0_i32..7 {
        let dist = (row - 3).unsigned_abs() as f32;
        let col = if point_right { 3.0 - dist } else { dist };
        let c = color.clone();
        arrow = arrow.child(
            view()
                .absolute()
                .left(px(col * unit))
                .top(px((row as f32) * unit))
                .w(px(unit))
                .h(px(unit))
                .bg(move || c()),
        );
    }
    arrow
}

/// Minecraft Bedrock Marketplace-style 3D beveled carousel with keyboard & pagination support.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let rtl = t.signals.direction == Direction::Rtl;
    let desktop = is_desktop();

    let count_prop = props.slide_count;
    let active_prop = props.active_index;
    let loop_prop = props.loop_slides;
    let arrows_prop = props.show_arrows;
    let indicators_prop = props.show_indicators;
    let height_prop = props.height;
    let disabled_prop = props.is_disabled;

    let internal = signal(props.default_index.get());
    let current_index = Rc::new(move || {
        let total = count_prop.get().max(1);
        let raw = active_prop.get().unwrap_or_else(|| internal.get());
        raw.min(total - 1)
    });

    provide_context(CarouselContext {
        active_index: current_index.clone(),
    });

    let emit_index = move |next: u32| {
        internal.set(next);
        cx.emit(CarouselEvent::Change(next));
    };

    let ci_prev = current_index.clone();
    let step_prev = move || {
        if disabled_prop.get() {
            return;
        }
        let mut state = CarouselState::new(
            count_prop.get().max(1) as usize,
            ci_prev() as usize,
            loop_prop.get(),
        );
        if let Some(next) = state.prev_slide() {
            emit_index(next as u32);
        }
    };

    let ci_next = current_index.clone();
    let step_next = move || {
        if disabled_prop.get() {
            return;
        }
        let mut state = CarouselState::new(
            count_prop.get().max(1) as usize,
            ci_next() as usize,
            loop_prop.get(),
        );
        if let Some(next) = state.next_slide() {
            emit_index(next as u32);
        }
    };

    let ci_can_prev = current_index.clone();
    let prev_disabled = move || {
        disabled_prop.get() || count_prop.get() <= 1 || (!loop_prop.get() && ci_can_prev() == 0)
    };
    let ci_can_next = current_index.clone();
    let next_disabled = move || {
        let total = count_prop.get().max(1);
        disabled_prop.get() || total <= 1 || (!loop_prop.get() && ci_can_next() + 1 >= total)
    };

    let btn_side = if desktop {
        36.0_f32 * scale
    } else {
        (40.0_f32 * scale).max(MIN_TOUCH_TARGET_PT)
    };
    let s_rest = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Rest);
    let s_hover = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Hover);
    let s_press = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Pressed);
    let s_disabled = BevelStyle::for_variant(&t, OreVariant::Neutral, BevelState::Disabled);
    let focus_color = t.semantic.border_focus;

    let make_arrow_btn =
        |is_next: bool,
         is_dis: Box<dyn Fn() -> bool>,
         on_act: Box<dyn Fn()>,
         a11y: &'static str| {
            let hovered = signal(false);
            let pressed = signal(false);
            let focused = signal(false);
            let dis_rc = Rc::new(is_dis);
            let d1 = dis_rc.clone();
            let d2 = dis_rc.clone();
            let d3 = dis_rc.clone();
            let d4 = dis_rc.clone();
            let d5 = dis_rc.clone();
            let d6 = dis_rc.clone();
            let d7 = dis_rc.clone();
            let bevel = move || {
                if d1() {
                    s_disabled
                } else if pressed.get() {
                    s_press
                } else if hovered.get() {
                    s_hover
                } else {
                    s_rest
                }
            };
            let point_right = if rtl { !is_next } else { is_next };
            let fg_rest = s_rest.foreground;
            let fg_dis = s_disabled.foreground;

            crate::foundation::bind_component_focus(nsh_base::button(), focused, move || d7())
                .disabled(move || d2())
                .cursor(move || {
                    if d3() {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    }
                })
                .accessibility_label(SharedString::from(a11y))
                .on_mouse_enter(move |_: &MouseEvent| {
                    if !d4() {
                        hovered.set(true);
                    }
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    hovered.set(false);
                    pressed.set(false);
                })
                .on_press_down(move |_: &()| {
                    if !d5() {
                        pressed.set(true);
                    }
                })
                .on_press_up(move |_: &()| pressed.set(false))
                .on_press(move |_: &()| {
                    pressed.set(false);
                    if !d6() {
                        on_act();
                    }
                })
                .child(view().w(px(btn_side)).h(px(btn_side)).flex_col().child(
                    ore_bevel_box_reactive(
                        bevel,
                        move || crate::foundation::is_focus_ring_visible(focused),
                        focus_color,
                        unit,
                        pixel_arrow(
                            point_right,
                            move || if dis_rc() { fg_dis } else { fg_rest },
                            unit,
                        ),
                    ),
                ))
        };

    let prev_btn = make_arrow_btn(
        false,
        Box::new(prev_disabled),
        Box::new(step_prev.clone()),
        "Previous slide",
    );
    let next_btn = make_arrow_btn(
        true,
        Box::new(next_disabled),
        Box::new(step_next.clone()),
        "Next slide",
    );

    let slide_stage = view()
        .relative()
        .flex_1()
        .flex_col()
        .w_full()
        .overflow_hidden()
        .style_with(move |s| {
            if let Some(h) = height_prop.get() {
                s.h(px(h * scale))
            } else {
                s.min_h(px(176.0 * scale))
            }
        })
        .bg(st.bg_raised)
        .border(px(st.border_width))
        .border_color(st.border)
        .child(props.children);

    let stage_row = view()
        .flex_row()
        .items_center()
        .w_full()
        .gap(px(space_step * 2.0))
        .child(
            view()
                .flex_shrink_0()
                .style_with(move |s| {
                    if arrows_prop.get() {
                        s
                    } else {
                        s.w(px(0.0))
                            .h(px(0.0))
                            .overflow_hidden()
                            .pointer_events(PointerEvents::None)
                    }
                })
                .child(prev_btn),
        )
        .child(slide_stage)
        .child(
            view()
                .flex_shrink_0()
                .style_with(move |s| {
                    if arrows_prop.get() {
                        s
                    } else {
                        s.w(px(0.0))
                            .h(px(0.0))
                            .overflow_hidden()
                            .pointer_events(PointerEvents::None)
                    }
                })
                .child(next_btn),
        );

    let active_dot_bg = t.semantic.primary.bg;
    let inactive_dot_bg = t.semantic.neutral.bg;
    let border_default = t.semantic.border_default;
    let total_static = count_prop.get().clamp(1, 20);

    let mut dots_row = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(space_step * 2.0))
        .pt(px(space_step * 2.0));

    for idx in 0..total_static {
        let ci_dot = current_index.clone();
        let ci_dot_w = current_index.clone();
        let ci_dot_b = current_index.clone();
        dots_row = dots_row.child(
            nsh_base::button()
                .disabled(move || disabled_prop.get())
                .cursor(move || {
                    if disabled_prop.get() {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    }
                })
                .accessibility_label(SharedString::from(format!("Slide {}", idx + 1)))
                .on_press(move |_: &()| {
                    if !disabled_prop.get() {
                        emit_index(idx);
                    }
                })
                .child(
                    view()
                        .h(px(unit * 4.0))
                        .w(move || {
                            px(if ci_dot_w() == idx {
                                unit * 12.0
                            } else {
                                unit * 4.0
                            })
                        })
                        .bg(move || {
                            if ci_dot() == idx {
                                active_dot_bg
                            } else {
                                inactive_dot_bg
                            }
                        })
                        .border(px(unit))
                        .border_color(move || {
                            if ci_dot_b() == idx {
                                focus_color
                            } else {
                                border_default
                            }
                        })
                        .transition_colors()
                        .duration(DURATION_PRESS_MS)
                        .ease_out(),
                ),
        );
    }

    let step_prev_key = step_prev;
    let step_next_key = step_next;

    view()
        .flex_col()
        .w_full()
        .focusable(true)
        .optional_label(props.accessibility_label)
        .on_key_down(move |ev: &KeyEvent| {
            if disabled_prop.get() {
                return;
            }
            match ev.key.as_str() {
                "ArrowLeft" => {
                    if rtl {
                        step_next_key();
                    } else {
                        step_prev_key();
                    }
                }
                "ArrowRight" => {
                    if rtl {
                        step_prev_key();
                    } else {
                        step_next_key();
                    }
                }
                "Home" => emit_index(0),
                "End" => emit_index(count_prop.get().saturating_sub(1)),
                _ => {}
            }
        })
        .child(stage_row)
        .child(
            view()
                .flex_col()
                .w_full()
                .style_with(move |s| {
                    if indicators_prop.get() {
                        s
                    } else {
                        s.h(px(0.0))
                            .overflow_hidden()
                            .pointer_events(PointerEvents::None)
                    }
                })
                .child(dots_row),
        )
}

/// Props for [`CarouselSlide`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselSlideProps {
    /// Zero-based slide index matched against parent [`Carousel`]'s `active_index`.
    pub index: Prop<u32>,
    /// Optional featured banner title.
    pub title: Prop<Option<SharedString>>,
    /// Optional subtitle / promotional description.
    pub subtitle: Prop<Option<SharedString>>,
    /// Optional top-left pill badge label (e.g. `"精选"`, `"Realms"`, `"新品"`).
    pub badge: Prop<Option<SharedString>>,
    /// Accent band tone for the slide header bar (default `Primary`).
    #[prop(default = OreVariant::Primary)]
    pub tone: Prop<OreVariant>,
    /// Optional action slot (e.g. `<Button>` CTA) placed at the bottom-right.
    pub action: Prop<Option<Slot>>,
    /// Custom body content inside the slide.
    pub children: Prop<Children>,
}

/// Individual slide panel inside [`Carousel`]. Stays mounted once and toggles visibility reactively.
#[component]
pub fn CarouselSlide(props: CarouselSlideProps) -> impl IntoElement {
    let t = theme();
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let ctx = use_context::<CarouselContext>();

    let index_prop = props.index;
    let title_prop = props.title;
    let subtitle_prop = props.subtitle;
    let badge_prop = props.badge;
    let tone_prop = props.tone;

    let is_active = move || {
        if let Some(ref c) = ctx {
            (c.active_index)() == index_prop.get()
        } else {
            true
        }
    };

    let t_stripe = t.clone();
    let t_badge = t.clone();
    let text_primary = t.semantic.text_primary;
    let text_secondary = t.semantic.text_secondary;
    let heading_font = t.semantic.font_size_heading;
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    let border_col = t.semantic.border_default;
    let highlight_top = t.component.input.track_highlight_overlay;

    let content = view()
        .relative()
        .flex_1()
        .flex_col()
        .justify_between()
        .w_full()
        .h_full()
        .child(
            // Accent top banner stripe matching Bedrock Marketplace hero cards
            view()
                .relative()
                .w_full()
                .h(px(space_step * 2.5))
                .bg(move || tone_prop.get().ramp(&t_stripe.semantic).bg)
                .border_b(px(unit))
                .border_color(border_col)
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .h(px(unit))
                        .bg(highlight_top),
                ),
        )
        .child(
            view()
                .flex_1()
                .flex_col()
                .justify_between()
                .w_full()
                .p(px(space_step * 4.0))
                .gap(px(space_step * 2.5))
                .child(
                    view()
                        .flex_col()
                        .gap(px(space_step * 1.5))
                        .child(when(
                            move || badge_prop.get().is_some(),
                            move || {
                                let tb_bg = t_badge.clone();
                                let tb_fg = t_badge.clone();
                                view()
                                    .flex_row()
                                    .items_center()
                                    .self_start()
                                    .px(px(space_step * 2.0))
                                    .py(px(unit))
                                    .bg(move || tone_prop.get().ramp(&tb_bg.semantic).bg)
                                    .border(px(unit))
                                    .border_color(border_col)
                                    .child(
                                        text(move || badge_prop.get().unwrap_or_default())
                                            .text_color(move || {
                                                tone_prop.get().ramp(&tb_fg.semantic).fg
                                            })
                                            .text_size(px(sm_font))
                                            .line_height(px(16.0 * scale))
                                            .font_weight(FontWeight::BOLD),
                                    )
                            },
                        ))
                        .child(when(
                            move || title_prop.get().is_some(),
                            move || {
                                text(move || title_prop.get().unwrap_or_default())
                                    .text_color(text_primary)
                                    .text_size(px(heading_font))
                                    .line_height(px(24.0 * scale))
                                    .font_weight(FontWeight::BOLD)
                            },
                        ))
                        .child(when(
                            move || subtitle_prop.get().is_some(),
                            move || {
                                text(move || subtitle_prop.get().unwrap_or_default())
                                    .text_color(text_secondary)
                                    .text_size(px(body_font))
                                    .line_height(px(20.0 * scale))
                            },
                        ))
                        .child(props.children),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .w_full()
                        .child(props.action.get().map(Slot::element)),
                ),
        );

    view()
        .flex_col()
        .w_full()
        .style_with(move |s| {
            if is_active() {
                s.flex_1().h_full()
            } else {
                s.h(px(0.0))
                    .overflow_hidden()
                    .opacity(0.0_f32)
                    .pointer_events(PointerEvents::None)
            }
        })
        .child(content)
}

/// Terminal (Cells) representation of [`Carousel`].
pub fn terminal_carousel_snapshot(titles: &[&str], active: usize, width: usize) -> String {
    let total = titles.len().max(1);
    let idx = active.min(total - 1);
    let current = titles.get(idx).copied().unwrap_or("");
    let dots: String = (0..total)
        .map(|i| if i == idx { "■" } else { "□" })
        .collect::<Vec<_>>()
        .join(" ");
    let line = format!("<  {current}  >");
    let footer = format!("({}/{})  {dots}", idx + 1, total);
    render_box(
        Some("Carousel"),
        &[line.as_str(), footer.as_str()],
        BoxBorder::Single,
        width,
    )
}
