//! `Button`: OreUI 3D beveled button (`ore-button`) built on `nsh-base`'s `Button`.
//!
//! Supports all 5 Minecraft Bedrock interactive states reactively:
//! - **Normal**: 2px outer dark border + directional translucent highlight + 4px colored 3D shadow lip.
//! - **Hovered**: Deepened hover fill for higher specular bevel contrast.
//! - **Focused**: Outer 2px crisp white Focus Ring (`2px` gap outside the black border).
//! - **Pressed**: 4px downward face depression + bottom 3D lip collapse (respecting `ReducedMotion`).
//! - **Disabled**: Flat light-gray fill (`lip_height = 0`), gray border, dimmed text.
//!
//! All props (`variant`, `size`, `is_disabled`, `is_loading`, `is_selected`) are 100% reactive.

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, Size, bind_component_focus, format_focus_cell,
        ore_bevel_box_reactive,
    },
    theme::{OreVariant, theme},
};

/// Props for [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visual OreUI accent variant (`hero` | `primary` | `secondary` | `neutral` | `danger` | `ghost` | `legends` | `dungeons` | `gold` | `realms`).
    #[prop(default)]
    pub variant: Prop<OreVariant>,
    /// Control size (`sm` | `md` | `lg`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables presses and applies OreUI flat disabled styling.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Busy / loading state (refuses presses while true and signals `busy` to screen readers).
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Selected / toggled state (signals `selected` to screen readers).
    #[prop(default)]
    pub is_selected: Prop<bool>,
    /// Optional minimum button width in points (scaled by `ui_scale`) to keep width identical
    /// across dynamic label/state changes (e.g. `"加入 Realm"` <-> `"正在连接..."`).
    pub min_width: Prop<Option<f32>>,
    /// Stretches the button to fill 100% of its parent container width (Bedrock OreUI standard
    /// for standalone single-row action buttons).
    #[prop(default)]
    pub full_width: Prop<bool>,
    /// Renders flat OreUI pressable without bottom 4px 3D lip (`pressable_*` vs `pressable_elevated_*`).
    #[prop(default)]
    pub flat: Prop<bool>,
    /// Optional leading slot (e.g. icon).
    pub prefix: Prop<Option<Slot>>,
    /// Optional trailing slot (e.g. shortcut badge or icon).
    pub suffix: Prop<Option<Slot>>,
    /// Explicit accessibility label (useful when children are non-text).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Button label / content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// Emitted when activated via pointer click or keyboard `Enter`/`Space`.
    Press,
}

/// OreUI 3D beveled interactive button with full 5-state (`Normal / Hovered / Focused / Pressed / Disabled`) loop.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let t = theme();
    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);

    let variant_prop = props.variant;
    let size_prop = props.size;
    let disabled_prop = props.is_disabled;
    let loading_prop = props.is_loading;
    let selected_prop = props.is_selected;
    let min_width_prop = props.min_width;
    let full_width_prop = props.full_width;
    let flat_prop = props.flat;
    let disabled = move || disabled_prop.get() || loading_prop.get();

    let t_bevel = t.clone();
    let active_bevel = move || {
        let state = if disabled() {
            BevelState::Disabled
        } else if pressed.get() {
            BevelState::Pressed
        } else if hovered.get() {
            BevelState::Hover
        } else {
            BevelState::Rest
        };
        if flat_prop.get() {
            BevelStyle::for_variant_flat(&t_bevel, variant_prop.get(), state)
        } else {
            BevelStyle::for_variant(&t_bevel, variant_prop.get(), state)
        }
    };
    let is_focused = move || !disabled() && crate::foundation::is_focus_ring_visible(focused);

    let desktop = is_desktop();
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    let space_step = t.semantic.space_step;
    let heading_size = t.semantic.font_size_heading;
    let body_size = t.semantic.font_size_body;
    let sm_size = t.semantic.font_size_sm;
    let shadow_color = t.semantic.text_shadow;
    let focus_ring_color = t.semantic.border_focus;
    let light_shadow = crate::theme::primitive::with_alpha(crate::theme::primitive::WHITE, 0.35);

    // Option B Bedrock 1.27 button calibration (`~0.75x` font-height vertical padding on each side):
    // - `Sm`: `40pt` visible (`44pt` outer incl. 4pt focus ring), `14pt` font
    // - `Md`: `46pt` visible (`50pt` outer incl. 4pt focus ring), `14pt` font (Hero keeps `20pt`)
    // - `Lg`: `52pt` visible (`56pt` outer incl. 4pt focus ring), `16pt` font
    // - `Hero`: adds extra vertical emphasis for primary launch CTAs.
    let height_fn = move || {
        let hero_extra = if variant_prop.get() == OreVariant::Hero {
            unit * 3.0
        } else {
            0.0
        };
        let base_h = match size_prop.get() {
            Size::Sm => 44.0 * scale,
            Size::Md => 50.0 * scale,
            Size::Lg => 56.0 * scale,
        };
        let h = base_h + hero_extra;
        if desktop {
            h
        } else {
            h.max(crate::foundation::MIN_TOUCH_TARGET_PT)
        }
    };
    let pad_y_fn = move || {
        let hero_extra = if variant_prop.get() == OreVariant::Hero {
            unit * 1.5
        } else {
            0.0
        };
        let base_py = match size_prop.get() {
            Size::Sm => space_step * 1.25,
            Size::Md => space_step * 2.0,
            Size::Lg => space_step * 2.5,
        };
        base_py + hero_extra
    };
    let font_size_fn = move || {
        if variant_prop.get() == OreVariant::Hero {
            match size_prop.get() {
                Size::Sm => body_size,
                Size::Md | Size::Lg => heading_size,
            }
        } else {
            match size_prop.get() {
                Size::Sm | Size::Md => sm_size,
                Size::Lg => body_size,
            }
        }
    };
    // Derive line-height from resolved font size (including `font_scale`) with ~1.4x CJK/descender
    // headroom plus `unit` clearance for the 2px bottom pixel drop-shadow so glyphs never clip.
    let line_height_fn = move || (font_size_fn() * 1.4).ceil() + unit;

    let b_fg1 = active_bevel.clone();
    let b_fg2 = active_bevel.clone();
    // Zero Layout Shift loading contract:
    // Keep the resting label row mounted in-flow (`opacity: 0` while loading) so `is_loading`
    // NEVER alters button width or height, and center the loading indicator in an overlay.
    let label_row = view()
        .flex_row()
        .items_center()
        .justify_center()
        // Horizontal padding mirrors Bedrock `Vg.labelContainer` (`2rem` = 20pt on standard buttons).
        .px(move || px(size_prop.get().padding_x(space_step) + unit))
        .py(move || px(pad_y_fn()))
        .gap(px(space_step * 2.5))
        .opacity(move || if loading_prop.get() { 0.0_f32 } else { 1.0_f32 })
        .child(props.prefix.get().map(Slot::element))
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let b_fg = b_fg2.clone();
                let v = variant_prop.get();
                let is_display_variant = matches!(
                    v,
                    OreVariant::Hero
                        | OreVariant::Dungeons
                        | OreVariant::Legends
                        | OreVariant::Gold
                        | OreVariant::Danger
                        | OreVariant::Realms
                );
                let active_shadow = if matches!(
                    v,
                    OreVariant::Dungeons | OreVariant::Legends | OreVariant::Gold
                ) {
                    light_shadow
                } else {
                    shadow_color
                };
                let mut lbl = text("")
                    .text_color(move || b_fg().foreground)
                    .text_size(move || px(font_size_fn()))
                    .line_height(move || px(line_height_fn()));
                if is_display_variant {
                    // Official Bedrock 1.27 diagonal pixel text shadow (`0.2rem 0.2rem 0 rgba(0,0,0,0.3)`).
                    lbl = lbl.font_weight(FontWeight::BOLD).text_shadow([TextShadow {
                        offset_x: px(unit),
                        offset_y: px(unit),
                        radius: px(0.0),
                        color: active_shadow,
                    }]);
                } else {
                    lbl = lbl.font_weight(FontWeight::NORMAL);
                }
                lbl.child(child).into_element()
            } else {
                child.into_element()
            }
        })
        .child(props.suffix.get().map(Slot::element));

    let content = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .child(label_row)
        .child(when(
            move || loading_prop.get(),
            move || {
                let b_fg = b_fg1.clone();
                view()
                    .absolute()
                    .inset_0()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .pointer_events(PointerEvents::None)
                    .child(
                        text("⋯")
                            .text_color(move || b_fg().foreground)
                            .text_size(move || px(font_size_fn())),
                    )
            },
        ));

    let hit_slop_y = if desktop {
        0.0
    } else {
        size_prop.get().touch_hit_slop_y()
    };

    let mut base = bind_component_focus(nsh_base::button(), focused, disabled)
        .disabled(disabled)
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else if loading_prop.get() {
                Cursor::Wait
            } else {
                Cursor::Pointer
            }
        })
        .busy(move || loading_prop.get())
        .selected(move || selected_prop.get())
        .hit_slop(EdgeInsets {
            top: px(hit_slop_y),
            right: px(0.0),
            bottom: px(hit_slop_y),
            left: px(0.0),
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled() {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            pressed.set(false);
        })
        .on_press_down(move |_: &()| {
            if !disabled() {
                pressed.set(true);
            }
        })
        .on_press_up(move |_: &()| {
            pressed.set(false);
        })
        .on_press(move |_: &()| {
            pressed.set(false);
            if !disabled() {
                cx.emit(ButtonEvent::Press);
            }
        });
    if full_width_prop.get() {
        base = base.w_full();
    }
    if let Some(lbl) = props.accessibility_label.get() {
        base = base.accessibility_label(lbl);
    }

    base.child(
        view()
            .flex_col()
            .min_h(move || px(height_fn()))
            .style_with(move |s| {
                let s = if full_width_prop.get() { s.w_full() } else { s };
                if let Some(mw) = min_width_prop.get() {
                    s.min_w(px(mw * scale))
                } else {
                    s
                }
            })
            .child(ore_bevel_box_reactive(
                active_bevel,
                is_focused,
                focus_ring_color,
                unit,
                content,
            )),
    )
}

/// Deterministic Terminal (Cells) snapshot of [`Button`].
pub fn terminal_button_snapshot(label: &str, focused: bool, disabled: bool) -> String {
    format_focus_cell(label, focused, disabled)
}
