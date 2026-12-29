//! Native NSH 0.11 focus-visible helpers for OreUI composite components.
//!
//! Enforces W3C `:focus-visible` semantics across all non-editing interactive controls:
//! - Mouse clicks / touch taps (`InputModality::Pointer`) NEVER illuminate the 2px `#FFFFFF`
//!   focus ring (and clicking anywhere immediately extinguishes any active keyboard/gamepad ring).
//! - Keyboard navigation (`Tab`, arrows, `InputModality::Keyboard`) and external gamepad
//!   navigation (`set_external_focus_visible(true)`) reliably illuminate the 2px `#FFFFFF` ring.
//! - Text editing inputs (`TextField`, `TextArea`, `FilterBar`) use `bind_view_focus` to keep
//!   their active editing outline visible while typing.

use std::sync::atomic::{AtomicBool, Ordering};

use nsh_core::prelude::*;

static EXTERNAL_FOCUS_VISIBLE: AtomicBool = AtomicBool::new(false);

/// Notify OreUI whether an external non-keyboard navigation device (e.g., native gamepad)
/// is actively steering focus so focus rings illuminate even if the previous host event
/// was a pointer click. Automatically cleared on the next pointer press.
pub fn set_external_focus_visible(active: bool) {
    EXTERNAL_FOCUS_VISIBLE.store(active, Ordering::Relaxed);
}

/// Native JS module (`import { OreFocus } from "nsh-oreui"`) allowing TSX apps with external
/// controllers (such as native gamepads) to opt into or clear `:focus-visible` focus rings.
#[module]
pub struct OreFocus;

#[module]
impl OreFocus {
    /// Enable or disable external (gamepad) focus-ring visibility override.
    pub fn set_external_focus_visible(active: bool) {
        set_external_focus_visible(active);
    }
}

/// Returns `true` when non-editing interactive controls are allowed to show the 2px `#FFFFFF`
/// focus ring. Subscribes reactively to NSH's `input_modality()` signal so switching back to
/// pointer input extinguishes all focus rings on the exact same frame.
pub fn focus_ring_allowed() -> bool {
    let modality = input_modality();
    if EXTERNAL_FOCUS_VISIBLE.load(Ordering::Relaxed) {
        return true;
    }
    !matches!(modality, Some(nsh_core::platform::InputModality::Pointer))
}

/// Reactive focus-visible predicate combining a control's raw focus signal with
/// [`focus_ring_allowed`].
pub fn is_focus_ring_visible(focused: Signal<bool>) -> bool {
    focused.get() && focus_ring_allowed()
}

/// Bind focus-visible tracking directly onto any focusable `nsh_base` component
/// (`nsh_base::button()`, `nsh_base::checkbox()`, `nsh_base::switch()`, `nsh_base::toggle()`, etc.)
/// without occupying its `component_ref` slot.
pub fn bind_component_focus<B>(
    builder: B,
    focused: Signal<bool>,
    is_disabled: impl Fn() -> bool + 'static,
) -> B
where
    B: ComponentBuilder,
{
    bind_component_focus_callbacks(
        builder,
        move || {
            if !is_disabled() {
                focused.set(true);
            }
        },
        move || {
            focused.set(false);
        },
    )
}

/// Bind custom focus-visible callbacks directly onto any focusable `nsh_base` component.
///
/// - Pointer press-down (`EventKind::PressDown`) immediately clears external gamepad override
///   and suppresses the focus ring so mouse clicks NEVER flash a white ring.
/// - `EventKind::Focus` only illuminates the ring when [`focus_ring_allowed`] is `true`.
/// - `EventKind::Blur` always clears focus state.
pub fn bind_component_focus_callbacks<B>(
    builder: B,
    on_focus_in: impl Fn() + 'static,
    on_focus_out: impl Fn() + 'static,
) -> B
where
    B: ComponentBuilder,
{
    let on_out_press = std::rc::Rc::new(on_focus_out);
    let on_out_blur = on_out_press.clone();
    builder
        .__listen(
            EventKind::PressDown,
            (move |_: &EventPayload| {
                set_external_focus_visible(false);
                on_out_press();
            })
            .into_listener(),
        )
        .__listen(
            EventKind::Focus,
            (move |_: &EventPayload| {
                if focus_ring_allowed() {
                    on_focus_in();
                }
            })
            .into_listener(),
        )
        .__listen(
            EventKind::Blur,
            (move |_: &EventPayload| on_out_blur()).into_listener(),
        )
}

/// Bind `focus-within` tracking (`on_focus_in` / `on_focus_out`) onto a container `View`
/// that wraps a focusable text input (`TextField` / `TextArea` / `FilterBar`), keeping
/// the active editing outline visible whenever the caret is inside the field.
pub fn bind_view_focus(
    target: View,
    focused: Signal<bool>,
    is_disabled: impl Fn() -> bool + 'static,
) -> View {
    let handle = element_ref();
    handle.on_focus_in(move || {
        if !is_disabled() {
            focused.set(true);
        }
    });
    handle.on_focus_out(move || {
        focused.set(false);
    });
    target.element_ref(&handle)
}
