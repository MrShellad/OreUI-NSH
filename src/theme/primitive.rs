//! Layer 1: Primitive Design Tokens ported directly from `katorlys/OreUI` (`tokens.css`).
//!
//! Raw palette values, 2px pixel grid units, 4px spacing base, motion timing, and
//! default system font fallback stacks. Components must NEVER reference these directly;
//! they must consume Semantic or Component tokens.

use nsh_core::Color;

/// Construct an `nsh_core::Color` from an `0xRRGGBBAA` packed hex value.
#[inline]
pub const fn rgba(hex: u32) -> Color {
    Color(hex)
}

/// Mix two `0xRRGGBBAA` colors in sRGB space (`ratio` in `0.0..=1.0` weights `b`).
/// Mirrors CSS `color-mix(in srgb, a, b <ratio*100>%)`.
pub fn mix_srgb(a: Color, b: Color, ratio: f32) -> Color {
    let t = ratio.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    let ar = ((a.0 >> 24) & 0xff) as f32;
    let ag = ((a.0 >> 16) & 0xff) as f32;
    let ab = ((a.0 >> 8) & 0xff) as f32;
    let aa = (a.0 & 0xff) as f32;

    let br = ((b.0 >> 24) & 0xff) as f32;
    let bg = ((b.0 >> 16) & 0xff) as f32;
    let bb = ((b.0 >> 8) & 0xff) as f32;
    let ba = (b.0 & 0xff) as f32;

    let r = (ar * inv + br * t).round().clamp(0.0, 255.0) as u32;
    let g = (ag * inv + bg * t).round().clamp(0.0, 255.0) as u32;
    let bl = (ab * inv + bb * t).round().clamp(0.0, 255.0) as u32;
    let al = (aa * inv + ba * t).round().clamp(0.0, 255.0) as u32;

    Color((r << 24) | (g << 16) | (bl << 8) | al)
}

/// Return a color with its alpha channel multiplied by `alpha` (`0.0..=1.0`).
pub fn with_alpha(c: Color, alpha: f32) -> Color {
    let a = ((((c.0 & 0xff) as f32) * alpha.clamp(0.0, 1.0))
        .round()
        .clamp(0.0, 255.0)) as u32;
    Color((c.0 & 0xffff_ff00) | a)
}

// ---------------------------------------------------------------------------
// Pixel & Spacing Primitives
// ---------------------------------------------------------------------------

/// Base 1px logical unit (`--ore-size-pixel`).
pub const PIXEL: f32 = 1.0;
/// Signature OreUI 2px pixel-art grid unit (`--ore-size-unit`).
pub const UNIT: f32 = 2.0;
/// Base 4px spacing step aligned with `nsh-ui-development.md` & Bedrock 1.27 `--space0`.
pub const SPACE_STEP: f32 = 4.0;
/// Official Bedrock 1.27 spacing scale (`--space0`..`--space7` in points).
pub const SPACE_SCALE: [f32; 8] = [4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0, 64.0];
/// Official Bedrock 1.27 font-size scale (`--fontSizes0`..`--fontSizes7` in points).
pub const FONT_SIZE_SCALE: [f32; 8] = [10.0, 14.0, 16.0, 20.0, 24.0, 32.0, 48.0, 64.0];
/// Official Bedrock 1.27 press/tactile transition duration in milliseconds (`50ms ease-out`).
pub const MOTION_PRESS_MS: f32 = 50.0;
/// Fast interaction motion duration in milliseconds (`--ore-motion-fast`, `100ms`).
pub const MOTION_FAST_MS: f32 = 100.0;
/// Official Bedrock 1.27 overlay/modal fade duration in milliseconds (`275ms ease-out`).
pub const MOTION_OVERLAY_MS: f32 = 275.0;
/// Base body font size in points (`1.6rem` = 16pt).
pub const FONT_SIZE_BODY_BASE: f32 = 16.0;
/// Base body line height multiplier (`1.25`).
pub const LINE_HEIGHT_BODY: f32 = 1.25;

// ---------------------------------------------------------------------------
// Default System Font Stacks (copyright-safe; overridable via Theme tokens)
// ---------------------------------------------------------------------------

/// Default body font fallback stack (apps may override with e.g. `"Fusion Pixel"`, `"GNU Unifont"`).
pub const FONT_BODY_DEFAULT: &str = "system-ui, -apple-system, 'Segoe UI', 'Noto Sans', sans-serif";
/// Default display font fallback stack.
pub const FONT_DISPLAY_DEFAULT: &str =
    "system-ui, -apple-system, 'Segoe UI', 'Noto Sans', sans-serif";
/// Default monospace font fallback stack.
pub const FONT_MONO_DEFAULT: &str = "ui-monospace, 'Cascadia Mono', 'Consolas', monospace";

// ---------------------------------------------------------------------------
// OreUI Color Palettes (exact values from katorlys/OreUI tokens.css)
// ---------------------------------------------------------------------------

/// Green scale (Primary / Success).
pub const GREEN_10: Color = rgba(0xa0e081ff);
/// Green 20.
pub const GREEN_20: Color = rgba(0x86d562ff);
/// Green 30.
pub const GREEN_30: Color = rgba(0x6cc349ff);
/// Green 40.
pub const GREEN_40: Color = rgba(0x52a535ff);
/// Green 50 (Primary base).
pub const GREEN_50: Color = rgba(0x3c8527ff);
/// Green 60 (Primary pressed).
pub const GREEN_60: Color = rgba(0x2a641cff);
/// Green 70 (Primary 3D shadow lip).
pub const GREEN_70: Color = rgba(0x1d4d13ff);
/// Green 80.
pub const GREEN_80: Color = rgba(0x153a0eff);
/// Green 90.
pub const GREEN_90: Color = rgba(0x112f0bff);
/// Green 100.
pub const GREEN_100: Color = rgba(0x0f2b0aff);

/// Red scale (Destructive / Danger).
pub const RED_10: Color = rgba(0xf46d6dff);
/// Red 20.
pub const RED_20: Color = rgba(0xea5e5eff);
/// Red 30 (Destructive hover).
pub const RED_30: Color = rgba(0xdf5050ff);
/// Red 40.
pub const RED_40: Color = rgba(0xd54242ff);
/// Red 50 (Destructive base).
pub const RED_50: Color = rgba(0xca3636ff);
/// Red 60 (Destructive pressed).
pub const RED_60: Color = rgba(0xc02d2dff);
/// Red 70.
pub const RED_70: Color = rgba(0xb62525ff);
/// Red 80 (Destructive shadow lip).
pub const RED_80: Color = rgba(0xad1d1dff);
/// Red 90.
pub const RED_90: Color = rgba(0xa31616ff);
/// Red 100.
pub const RED_100: Color = rgba(0x990f0fff);

/// Blue scale (Informative).
pub const BLUE_10: Color = rgba(0x8cb3ffff);
/// Blue 20.
pub const BLUE_20: Color = rgba(0x2e6be5ff);
/// Blue 30.
pub const BLUE_30: Color = rgba(0x1452ccff);

/// Yellow scale (Warning / Notice tint).
pub const YELLOW_10: Color = rgba(0xffe866ff);
/// Yellow 20.
pub const YELLOW_20: Color = rgba(0xe5c317ff);
/// Yellow 30.
pub const YELLOW_30: Color = rgba(0x8a7500ff);

/// Orange scale (Notice).
pub const ORANGE_10: Color = rgba(0xffb366ff);
/// Orange 20.
pub const ORANGE_20: Color = rgba(0xd3791fff);
/// Orange 30.
pub const ORANGE_30: Color = rgba(0xa65b11ff);

/// Purple scale (Realms).
pub const PURPLE_10: Color = rgba(0xac90f3ff);
/// Purple 20.
pub const PURPLE_20: Color = rgba(0x9471e0ff);
/// Purple 40.
pub const PURPLE_40: Color = rgba(0x8557f8ff);
/// Purple 50.
pub const PURPLE_50: Color = rgba(0x7345e5ff);
/// Purple 60.
pub const PURPLE_60: Color = rgba(0x5d2cc6ff);
/// Purple 70.
pub const PURPLE_70: Color = rgba(0x4a1cacff);
/// Purple 100.
pub const PURPLE_100: Color = rgba(0x050029ff);

/// Legends cyan scale.
pub const LEGENDS_10: Color = rgba(0xc4f5feff);
/// Legends 20.
pub const LEGENDS_20: Color = rgba(0xbdf5ffff);
/// Legends 30.
pub const LEGENDS_30: Color = rgba(0xacf2ffff);
/// Legends 40.
pub const LEGENDS_40: Color = rgba(0x70dfffff);
/// Legends 50.
pub const LEGENDS_50: Color = rgba(0x339bd6ff);

/// Gold scale.
pub const GOLD_10: Color = rgba(0xffe175ff);
/// Gold 20.
pub const GOLD_20: Color = rgba(0xffd953ff);
/// Gold 30.
pub const GOLD_30: Color = rgba(0xffc42bff);
/// Gold 40.
pub const GOLD_40: Color = rgba(0xdb9f21ff);
/// Gold 50.
pub const GOLD_50: Color = rgba(0xa47b2aff);

/// Dungeons warm orange scale.
pub const DUNGEONS_10: Color = rgba(0xffd953ff);
/// Dungeons 20.
pub const DUNGEONS_20: Color = rgba(0xffb64cff);
/// Dungeons 30.
pub const DUNGEONS_30: Color = rgba(0xffa41fff);
/// Dungeons 40.
pub const DUNGEONS_40: Color = rgba(0xff791aff);
/// Dungeons 50.
pub const DUNGEONS_50: Color = rgba(0xde7523ff);

/// Neutral grayscale ramp.
pub const WHITE: Color = rgba(0xffffffff);
/// Gray 10.
pub const GRAY_10: Color = rgba(0xf4f6f9ff);
/// Gray 20.
pub const GRAY_20: Color = rgba(0xe6e8ebff);
/// Gray 30.
pub const GRAY_30: Color = rgba(0xd0d1d4ff);
/// Gray 40.
pub const GRAY_40: Color = rgba(0xb1b2b5ff);
/// Gray 50.
pub const GRAY_50: Color = rgba(0x8c8d90ff);
/// Gray 60.
pub const GRAY_60: Color = rgba(0x58585aff);
/// Gray 70 (Default OreUI dark surface).
pub const GRAY_70: Color = rgba(0x48494aff);
/// Gray 80 (Raised dark surface).
pub const GRAY_80: Color = rgba(0x313233ff);
/// Gray 90 (Sunken dark surface).
pub const GRAY_90: Color = rgba(0x242425ff);
/// Gray 100 (Deep border / surface).
pub const GRAY_100: Color = rgba(0x1e1e1fff);
/// Pure black.
pub const BLACK: Color = rgba(0x000000ff);
/// Transparent.
pub const TRANSPARENT: Color = rgba(0x00000000);

/// Navigation bar surface tone from OreUI.
pub const NAV_LIGHT_BG: Color = rgba(0xe7e8ecff);
/// Navigation bar shadow tone from OreUI.
pub const NAV_LIGHT_SHADOW: Color = rgba(0xb1b2b6ff);
/// Navigation action shadow tone from OreUI.
pub const NAV_ACTION_SHADOW: Color = rgba(0xa1a2a4ff);
/// Neutral corner pixel blend from OreUI.
pub const NEUTRAL_CORNER: Color = rgba(0x49494bff);
/// Official Bedrock 1.27 `bubble_action_default` interior fill (`#5D5D5D`).
pub const BUBBLE_BG: Color = rgba(0x5d5d5dff);
/// Official Bedrock 1.27 `bubble_action_default` inner bevel rim (`#8B8B8B`).
pub const BUBBLE_RIM: Color = rgba(0x8b8b8bff);
/// Official Bedrock 1.27 `iconStarGolden` fill (`#F7DB53`).
pub const STAR_GOLD: Color = rgba(0xf7db53ff);

/// Black opacity ramp.
pub const BLACK_OPACITY_10: Color = rgba(0x0000001a);
/// Black 20%.
pub const BLACK_OPACITY_20: Color = rgba(0x00000033);
/// Black 30%.
pub const BLACK_OPACITY_30: Color = rgba(0x0000004d);
/// Black 40%.
pub const BLACK_OPACITY_40: Color = rgba(0x00000066);
/// Black 50%.
pub const BLACK_OPACITY_50: Color = rgba(0x00000080);
/// Black 60%.
pub const BLACK_OPACITY_60: Color = rgba(0x00000099);
/// Black 70%.
pub const BLACK_OPACITY_70: Color = rgba(0x000000b3);
/// Black 80%.
pub const BLACK_OPACITY_80: Color = rgba(0x000000cc);
/// Black 90%.
pub const BLACK_OPACITY_90: Color = rgba(0x000000e6);

/// White opacity ramp.
pub const WHITE_OPACITY_10: Color = rgba(0xffffff1a);
/// White 20%.
pub const WHITE_OPACITY_20: Color = rgba(0xffffff33);
/// White 30%.
pub const WHITE_OPACITY_30: Color = rgba(0xffffff4d);
/// White 40%.
pub const WHITE_OPACITY_40: Color = rgba(0xffffff66);
/// White 50%.
pub const WHITE_OPACITY_50: Color = rgba(0xffffff80);
/// White 60%.
pub const WHITE_OPACITY_60: Color = rgba(0xffffff99);
/// White 70%.
pub const WHITE_OPACITY_70: Color = rgba(0xffffffb3);
/// White 80%.
pub const WHITE_OPACITY_80: Color = rgba(0xffffffcc);
/// White 90%.
pub const WHITE_OPACITY_90: Color = rgba(0xffffffe6);
