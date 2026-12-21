//! OreUI signature 3D pixel bevel & tactile press-depression model.
//!
//! OreUI controls feature a crisp `2px` (`1 unit`) outer dark border, a top/left
//! specular inner highlight, and a `4px` (`2 units`) bottom 3D shadow lip that
//! collapses on press while shifting the face downward.

use nsh_core::{Color, prelude::*};

use crate::theme::{OreTheme, OreVariant};

/// Interactive visual state of a beveled OreUI surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BevelState {
    /// Resting unpressed state.
    #[default]
    Rest,
    /// Pointer hovered or focused state.
    Hover,
    /// Actively pressed / toggled down state.
    Pressed,
    /// Non-interactive disabled state.
    Disabled,
}

/// Computed 3D bevel styling metrics (100% token-sourced).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BevelStyle {
    /// Face fill color.
    pub fill: Color,
    /// Foreground text / icon color.
    pub foreground: Color,
    /// Outer pixel border color.
    pub outer_border: Color,
    /// Top & left inner highlight bevel color (legacy opaque fallback).
    pub highlight: Color,
    /// Top & left translucent specular highlight overlay (bright directional bevel).
    pub highlight_tl: Color,
    /// Right & bottom translucent soft highlight overlay (dimmer bounce bevel).
    pub highlight_br: Color,
    /// Bottom 3D lip shadow color.
    pub shadow_lip: Color,
    /// Outer border width in points.
    pub border_width: f32,
    /// Visible bottom 3D lip height in points (`0.0` when pressed or ghost).
    pub lip_height: f32,
    /// Vertical face translation in points (`+lip_height` when pressed, `0.0` if reduced motion).
    pub translate_y: f32,
}

impl BevelStyle {
    /// Compute the 3D bevel style for an elevated button/control variant and state from `OreTheme`.
    ///
    /// Matches official Minecraft Bedrock 1.27 (`menus-atlas` `pressable_elevated_*`):
    /// - `Rest`: calm directional white bevel (`20%`/`10%` on colored/dark faces; `60%`/`40%` on bright faces).
    /// - `Hover`: face shifts one ramp step AND inner bevel brightness doubles (`40%`/`30%`; bright `80%`/`60%`).
    /// - `Pressed`: bottom 4px 3D lip collapses and face translates downward (`20%`/`10%` bevel).
    /// - `Disabled`: elevated controls retain their 4px `#8C8D90` lip with `#B1B2B5` face & `#58585A` border/text.
    pub fn for_variant(theme: &OreTheme, variant: OreVariant, state: BevelState) -> Self {
        Self::for_variant_mode(theme, variant, state, true)
    }

    /// Compute the flat bevel style (no 4px bottom 3D lip, matching Bedrock 1.27 `pressable_*`).
    pub fn for_variant_flat(theme: &OreTheme, variant: OreVariant, state: BevelState) -> Self {
        Self::for_variant_mode(theme, variant, state, false)
    }

    fn for_variant_mode(
        theme: &OreTheme,
        variant: OreVariant,
        state: BevelState,
        elevated: bool,
    ) -> Self {
        let bt = theme.component.button;
        let ramp = variant.ramp(&theme.semantic);
        let is_ghost = variant == OreVariant::Ghost;
        let reduced = theme.signals.reduced_motion;
        let transparent = crate::theme::primitive::TRANSPARENT;
        let has_lip = elevated && !is_ghost;
        let is_bright_face = matches!(
            variant,
            OreVariant::Secondary | OreVariant::Legends | OreVariant::Dungeons | OreVariant::Gold
        );
        let (tl_rest, br_rest) = if is_bright_face {
            (
                crate::theme::primitive::WHITE_OPACITY_60,
                crate::theme::primitive::WHITE_OPACITY_40,
            )
        } else {
            (
                crate::theme::primitive::WHITE_OPACITY_20,
                crate::theme::primitive::WHITE_OPACITY_10,
            )
        };
        let (tl_hover, br_hover) = if is_bright_face {
            (
                crate::theme::primitive::WHITE_OPACITY_80,
                crate::theme::primitive::WHITE_OPACITY_60,
            )
        } else {
            (
                crate::theme::primitive::WHITE_OPACITY_40,
                crate::theme::primitive::WHITE_OPACITY_30,
            )
        };
        let (tl_press, br_press) = (
            crate::theme::primitive::WHITE_OPACITY_20,
            crate::theme::primitive::WHITE_OPACITY_10,
        );

        match state {
            BevelState::Disabled => Self {
                fill: if is_ghost {
                    transparent
                } else {
                    bt.disabled_bg
                },
                foreground: bt.disabled_fg,
                outer_border: bt.disabled_border,
                highlight: bt.disabled_bg,
                highlight_tl: transparent,
                highlight_br: transparent,
                shadow_lip: bt.disabled_shadow,
                border_width: if is_ghost { 0.0 } else { bt.border_width },
                lip_height: if has_lip { bt.lip_height } else { 0.0 },
                translate_y: 0.0,
            },
            BevelState::Pressed => Self {
                fill: ramp.bg_pressed,
                foreground: ramp.fg,
                outer_border: bt.border,
                highlight: ramp.highlight_pressed,
                highlight_tl: if is_ghost { transparent } else { tl_press },
                highlight_br: if is_ghost { transparent } else { br_press },
                shadow_lip: ramp.shadow,
                border_width: if is_ghost { 0.0 } else { bt.border_width },
                lip_height: 0.0,
                translate_y: if !has_lip || reduced {
                    0.0
                } else {
                    bt.lip_height
                },
            },
            BevelState::Hover => Self {
                fill: ramp.bg_hover,
                foreground: ramp.fg,
                outer_border: bt.border,
                highlight: ramp.highlight_hover,
                highlight_tl: if is_ghost { transparent } else { tl_hover },
                highlight_br: if is_ghost { transparent } else { br_hover },
                shadow_lip: ramp.shadow,
                border_width: if is_ghost { 0.0 } else { bt.border_width },
                lip_height: if has_lip { bt.lip_height } else { 0.0 },
                translate_y: 0.0,
            },
            BevelState::Rest => Self {
                fill: if is_ghost { transparent } else { ramp.bg },
                foreground: if is_ghost {
                    theme.semantic.text_primary
                } else {
                    ramp.fg
                },
                outer_border: bt.border,
                highlight: ramp.highlight,
                highlight_tl: if is_ghost { transparent } else { tl_rest },
                highlight_br: if is_ghost { transparent } else { br_rest },
                shadow_lip: ramp.shadow,
                border_width: if is_ghost { 0.0 } else { bt.border_width },
                lip_height: if has_lip { bt.lip_height } else { 0.0 },
                translate_y: 0.0,
            },
        }
    }
}

/// Build a pixel-accurate 3-layer OreUI beveled box using native NSH layout primitives:
///
/// 1. Outer press wrapper (`pt(translate_y)`) shifts the button face downward on press
///    without shifting sibling layout.
/// 2. Outer bordered frame (`border(border_width)`, `bg(shadow_lip)`, `pb(lip_height)`)
///    places the colored 3D bottom lip strictly INSIDE the outer pixel border (zero seams).
/// 3. Inner highlight frame (`bg(highlight)`, `p(border_width)`) renders the crisp 2px
///    specular highlight ring around the face.
/// 4. Inner face (`bg(fill)`) hosts the control content.
pub fn ore_bevel_box(b: BevelStyle, content: impl IntoElement) -> View {
    if b.border_width <= 0.0 {
        return view()
            .flex_row()
            .items_center()
            .justify_center()
            .bg(b.fill)
            .child(content);
    }

    let face = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .w_full()
        .h_full()
        .bg(b.fill)
        .child(content)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(b.border_width))
                .pointer_events(PointerEvents::None)
                .bg(b.highlight_tl),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(px(b.border_width))
                .pointer_events(PointerEvents::None)
                .bg(b.highlight_tl),
        )
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(b.border_width))
                .pointer_events(PointerEvents::None)
                .bg(b.highlight_br),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(px(b.border_width))
                .pointer_events(PointerEvents::None)
                .bg(b.highlight_br),
        );

    let bordered_body = view()
        .flex_col()
        .w_full()
        .h_full()
        .bg(b.shadow_lip)
        .border(px(b.border_width))
        .border_color(b.outer_border)
        .pb(px(b.lip_height))
        .child(face);

    view()
        .flex_col()
        .w_full()
        .h_full()
        .pt(px(b.translate_y))
        .child(bordered_body)
}

/// Reactive 3-layer OreUI beveled box supporting live `Normal / Hovered / Focused / Pressed / Disabled`
/// state transitions, official Bedrock 1.27 `50ms ease-out` UI-thread tactile press depression,
/// `80ms` focus ring color transition, and flush `0px`-gap `2px` white Focus Ring.
pub fn ore_bevel_box_reactive(
    bevel: impl Fn() -> BevelStyle + 'static,
    focused: impl Fn() -> bool + 'static,
    focus_ring_color: Color,
    unit: f32,
    content: impl IntoElement,
) -> View {
    use crate::foundation::motion::{DURATION_FOCUS_MS, DURATION_PRESS_MS};

    let transparent = crate::theme::primitive::TRANSPARENT;
    let bevel = std::rc::Rc::new(bevel);
    let b1 = bevel.clone();
    let b2 = bevel.clone();
    let b3 = bevel.clone();
    let b4 = bevel.clone();
    let b5 = bevel.clone();
    let b6 = bevel.clone();
    let b7 = bevel.clone();
    let b8 = bevel.clone();
    let b9 = bevel.clone();
    let b10 = bevel.clone();
    let b11 = bevel.clone();
    let b12 = bevel.clone();
    let b13 = bevel.clone();
    let b14 = bevel.clone();
    let b15 = bevel.clone();
    let b16 = bevel.clone();
    let b17 = bevel.clone();
    let b18 = bevel.clone();
    let b19 = bevel.clone();
    let b20 = bevel.clone();
    let b21 = bevel.clone();
    let b22 = bevel;

    let face = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .justify_center()
        .bg(move || b1().fill)
        .transition_colors()
        .duration(DURATION_PRESS_MS)
        .ease_out()
        .child(content)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(move || px(b2().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || b3().highlight_tl),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .w(move || px(b4().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || b5().highlight_tl),
        )
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(move || px(b6().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || b7().highlight_br),
        )
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .right(px(0.0))
                .w(move || px(b8().border_width))
                .pointer_events(PointerEvents::None)
                .bg(move || b9().highlight_br),
        );

    // Stationary 3D lip base anchored at the bottom edge (`y = H - (depth + border) .. H`):
    // owns the single outer bottom black border so `face` meets `shadow_lip` seamlessly with
    // ZERO duplicate black line between them. When pressed, `movable_cap` slides down `+depth`
    // (`50ms ease-out`) to cover the colored lip and sit flush on top of `lip_base`'s bottom border.
    let lip_base = view()
        .absolute()
        .bottom(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .h(move || {
            let b = b10();
            let depth = b.lip_height + b.translate_y;
            if depth <= 0.0 || b.border_width <= 0.0 {
                px(0.0)
            } else {
                px(depth + b.border_width)
            }
        })
        .bg(move || {
            let b = b11();
            if b.border_width <= 0.0 {
                transparent
            } else {
                b.shadow_lip
            }
        })
        .border_l(move || {
            let b = b12();
            if b.lip_height + b.translate_y > 0.0 {
                px(b.border_width)
            } else {
                px(0.0)
            }
        })
        .border_r(move || {
            let b = b13();
            if b.lip_height + b.translate_y > 0.0 {
                px(b.border_width)
            } else {
                px(0.0)
            }
        })
        .border_b(move || {
            let b = b14();
            if b.lip_height + b.translate_y > 0.0 {
                px(b.border_width)
            } else {
                px(0.0)
            }
        })
        .border_color(move || b15().outer_border)
        .pointer_events(PointerEvents::None);

    let movable_cap = view()
        .relative()
        .flex_1()
        .flex_col()
        .border_t(move || px(b16().border_width))
        .border_l(move || px(b17().border_width))
        .border_r(move || px(b18().border_width))
        .border_b(move || {
            let b = b19();
            if b.lip_height + b.translate_y > 0.0 {
                px(0.0)
            } else {
                px(b.border_width)
            }
        })
        .border_color(move || b20().outer_border)
        .mb(move || {
            let b = b21();
            let depth = b.lip_height + b.translate_y;
            if depth > 0.0 {
                px(depth + b.border_width)
            } else {
                px(0.0)
            }
        })
        .translate_y(move || px(b22().translate_y))
        .transition_transform()
        .duration(DURATION_PRESS_MS)
        .ease_out()
        .child(face);

    let depressed = view()
        .relative()
        .flex_1()
        .flex_col()
        .child(lip_base)
        .child(movable_cap);

    // Official Bedrock 1.27 Focus Ring: crisp 2px (`1u`) white border flush (`0px` gap)
    // outside the `#1E1E1F` outer border (`BorderImageOutset: 0.2rem`).
    view()
        .flex_1()
        .flex_col()
        .border(px(unit))
        .border_color(move || {
            if focused() {
                focus_ring_color
            } else {
                transparent
            }
        })
        .transition_colors()
        .duration(DURATION_FOCUS_MS)
        .ease_out()
        .child(depressed)
}
