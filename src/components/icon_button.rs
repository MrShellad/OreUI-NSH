//! `IconButton`: OreUI square icon-only 3D button (`ore-icon-button`).
//!
//! Enforces an explicit `accessibility_label` for screen readers, guarantees a minimum 44pt
//! touch target on Mobile platforms, and reacts dynamically to all props (`variant`, `size`,
//! `is_disabled`, `is_loading`, `is_selected`).

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{
        BevelState, BevelStyle, Size, bind_component_focus, format_focus_cell,
        ore_bevel_box_reactive,
    },
    theme::{OreVariant, theme},
};

/// Props for [`IconButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconButtonProps {
    /// Mandatory accessible name announced by VoiceOver / TalkBack / UIA / ARIA.
    pub accessibility_label: Prop<SharedString>,
    /// Visual OreUI accent variant.
    #[prop(default = OreVariant::Secondary)]
    pub variant: Prop<OreVariant>,
    /// Control size (`sm` | `md` | `lg`).
    #[prop(default)]
    pub size: Prop<Size>,
    /// Disables presses.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Busy / loading state.
    #[prop(default)]
    pub is_loading: Prop<bool>,
    /// Selected / pressed toggle state.
    #[prop(default)]
    pub is_selected: Prop<bool>,
    /// Icon content.
    pub children: Prop<Children>,
}

/// Events emitted by [`IconButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconButtonEvent {
    /// Emitted when activated via pointer or keyboard.
    Press,
}

/// Square OreUI icon button with mandatory accessibility label.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<IconButtonEvent>) -> impl IntoElement {
    let t = theme();
    let hovered = signal(false);
    let focused = signal(false);
    let pressed = signal(false);

    let variant_prop = props.variant;
    let size_prop = props.size;
    let disabled_prop = props.is_disabled;
    let loading_prop = props.is_loading;
    let is_selected = props.is_selected;
    let label_prop = props.accessibility_label;
    let disabled = move || disabled_prop.get() || loading_prop.get();

    let desktop = is_desktop();
    let scale = t.semantic.ui_scale;
    let unit = t.semantic.unit;
    // Match `Button`'s exact Option B Bedrock 1.27 outer heights (`44 / 50 / 56pt` incl. 4pt
    // focus ring) so an `IconButton` placed beside a `Button` of the same `Size` aligns 0pt flush.
    let side_fn = move || {
        let base = match size_prop.get() {
            Size::Sm => 44.0 * scale,
            Size::Md => 50.0 * scale,
            Size::Lg => 56.0 * scale,
        };
        if desktop {
            base
        } else {
            base.max(crate::foundation::MIN_TOUCH_TARGET_PT)
        }
    };
    let slop = if desktop {
        0.0
    } else {
        size_prop.get().touch_hit_slop_y()
    };
    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    let focus_ring_color = t.semantic.border_focus;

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
        BevelStyle::for_variant(&t_bevel, variant_prop.get(), state)
    };
    let is_focused = move || !disabled() && crate::foundation::is_focus_ring_visible(focused);

    let b_fg = active_bevel.clone();
    let content = view()
        .flex_row()
        .items_center()
        .justify_center()
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let b_fg_inner = b_fg.clone();
                text("")
                    .text_color(move || b_fg_inner().foreground)
                    .text_size(move || px(size_prop.get().font_size(body_font, sm_font)))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        });

    bind_component_focus(nsh_base::button(), focused, disabled)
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
        .selected(move || is_selected.get())
        .accessibility_label(move || label_prop.get())
        .hit_slop(EdgeInsets::all(px(slop)))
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
        .on_press_up(move |_: &()| pressed.set(false))
        .on_press(move |_: &()| {
            pressed.set(false);
            if !disabled() {
                cx.emit(IconButtonEvent::Press);
            }
        })
        .child(
            view()
                .flex_col()
                .w(move || px(side_fn()))
                .h(move || px(side_fn()))
                .child(ore_bevel_box_reactive(
                    active_bevel,
                    is_focused,
                    focus_ring_color,
                    unit,
                    content,
                )),
        )
}

/// Terminal (Cells) representation of [`IconButton`].
pub fn terminal_icon_button_snapshot(glyph: &str, focused: bool, disabled: bool) -> String {
    format_focus_cell(glyph, focused, disabled)
}
