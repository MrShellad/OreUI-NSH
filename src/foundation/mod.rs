//! OreUI visual primitives: 3D bevels, pixel grid sizing, touch targets, and Terminal cell degradation.

pub mod bevel;
pub mod focus;
pub mod motion;
pub mod size;
pub mod terminal;

pub use bevel::{BevelState, BevelStyle, ore_bevel_box, ore_bevel_box_reactive};
pub use focus::{
    OreFocus, bind_component_focus, bind_component_focus_callbacks, bind_view_focus,
    focus_ring_allowed, is_focus_ring_visible, set_external_focus_visible,
};
pub use motion::{
    BEZIER_SLIDER_OVERSHOOT, BEZIER_SPRING_BOUNCE, DURATION_BUBBLE_MS, DURATION_COLLAPSE_MS,
    DURATION_DRAWER_MS, DURATION_EXPAND_MS, DURATION_FOCUS_MS, DURATION_OVERLAY_MS,
    DURATION_PRESS_MS, DURATION_SHAKE_MS, DURATION_SLIDER_MS, DURATION_SWITCH_MS,
    DURATION_TOAST_MS, EASING_DRAWER_SLIDE, EASING_EASE_OUT_CUBIC, EASING_SLIDER_OVERSHOOT,
    EASING_SPRING_BOUNCE, EASING_STEP_START, SwitchKeyframe, switch_stepped_keyframes,
};
pub use size::{MIN_TOUCH_TARGET_PT, Size};
pub use terminal::{
    BoxBorder, ColorCapability, TerminalColor, collapse_spacing, degrade_color, ensure_readable_fg,
    format_focus_cell, render_box,
};
