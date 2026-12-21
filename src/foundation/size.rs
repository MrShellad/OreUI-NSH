//! Control sizing & mobile touch-target guarantee (`>= 44pt` on touch platforms).

use nsh_core::prelude::PropEnum;

/// Standard semantic size enum (`'sm' | 'md' | 'lg'` in TSX).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum Size {
    /// Compact control size.
    Sm,
    /// Standard default size.
    #[default]
    Md,
    /// Prominent / hero size.
    Lg,
}

/// Minimum touch target size in points mandated by `docs/nsh-ui-development.md`.
pub const MIN_TOUCH_TARGET_PT: f32 = 44.0;

impl Size {
    /// Control visual height on pointer (Desktop / Web / GPUI) platforms,
    /// matched to Minecraft Bedrock Edition OreUI 3D bevel proportions.
    pub const fn pointer_height(self) -> f32 {
        match self {
            Self::Sm => 40.0,
            Self::Md => 50.0,
            Self::Lg => 60.0,
        }
    }

    /// Control hit-target height on touch (iOS / Android) platforms (always >= 44pt).
    pub const fn touch_height(self) -> f32 {
        match self {
            Self::Sm => MIN_TOUCH_TARGET_PT,
            Self::Md => 52.0,
            Self::Lg => 64.0,
        }
    }

    /// Resolve height given whether the host is a desktop/pointer environment.
    pub const fn height(self, is_desktop: bool) -> f32 {
        if is_desktop {
            self.pointer_height()
        } else {
            self.touch_height()
        }
    }

    /// Resolve height scaled by MC Bedrock `ui_scale`, keeping touch targets >= `MIN_TOUCH_TARGET_PT`.
    pub fn scaled_height(self, is_desktop: bool, ui_scale: f32) -> f32 {
        let s = ui_scale.clamp(0.5, 4.0);
        if is_desktop {
            self.pointer_height() * s
        } else {
            (self.touch_height() * s).max(MIN_TOUCH_TARGET_PT)
        }
    }

    /// Horizontal padding in points derived from the base `space_step` (4px).
    pub fn padding_x(self, space_step: f32) -> f32 {
        match self {
            Self::Sm => space_step * 4.0,
            Self::Md => space_step * 6.0,
            Self::Lg => space_step * 8.0,
        }
    }

    /// Safe vertical padding in points derived from the base `space_step` (4px),
    /// ensuring generous MC Bedrock breathing room and preventing clipping on CJK/multi-line labels.
    pub fn padding_y(self, space_step: f32) -> f32 {
        match self {
            Self::Sm => space_step * 2.0,
            Self::Md => space_step * 3.0,
            Self::Lg => space_step * 4.0,
        }
    }

    /// Resolve label font size appropriate for this control size.
    pub const fn font_size(self, body: f32, sm: f32) -> f32 {
        match self {
            Self::Sm => sm,
            Self::Md | Self::Lg => body,
        }
    }

    /// Vertical hit slop needed on touch devices to reach `MIN_TOUCH_TARGET_PT`.
    pub fn touch_hit_slop_y(self) -> f32 {
        let deficit = MIN_TOUCH_TARGET_PT - self.pointer_height();
        if deficit > 0.0 { deficit * 0.5 } else { 0.0 }
    }
}
