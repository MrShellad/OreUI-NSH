//! Terminal (Cells) lossless degradation engine per `docs/nsh-ui-development.md` §4.2.
//!
//! Provides:
//! 1. Color degradation: `RGBA -> TrueColor (24-bit) -> ANSI 256 -> ANSI 16` with contrast guard.
//! 2. Spacing collapse: `< 4px -> 0 cell`, `4px..=12px -> 1 cell`, larger rounded up.
//! 3. Hierarchy mapping: OreUI 3D bevels/shadows/modals mapped to Unicode box-drawing & reverse video.

use nsh_core::Color;

/// Target terminal color capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorCapability {
    /// 24-bit RGB (`\x1b[38;2;r;g;bm`).
    TrueColor,
    /// 8-bit xterm-256 palette (`0..=255`).
    Ansi256,
    /// Classic 16-color ANSI palette (`0..=15`).
    Ansi16,
}

/// Degraded terminal color representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalColor {
    /// 24-bit RGB tuple.
    Rgb(u8, u8, u8),
    /// xterm-256 palette index.
    Ansi256(u8),
    /// Standard ANSI 16 color index (`0..=15`).
    Ansi16(u8),
}

/// Extract `(r, g, b)` bytes from `nsh_core::Color` (`0xRRGGBBAA`).
#[inline]
pub const fn rgb_bytes(c: Color) -> (u8, u8, u8) {
    (
        ((c.0 >> 24) & 0xff) as u8,
        ((c.0 >> 16) & 0xff) as u8,
        ((c.0 >> 8) & 0xff) as u8,
    )
}

/// Relative luminance in `0.0..=1.0` (WCAG approximation for readability checks).
pub fn luminance(c: Color) -> f32 {
    let (r, g, b) = rgb_bytes(c);
    (0.2126 * (r as f32) + 0.7152 * (g as f32) + 0.0722 * (b as f32)) / 255.0
}

/// Degrade an `RGBA` `Color` to the target `ColorCapability`.
pub fn degrade_color(c: Color, cap: ColorCapability) -> TerminalColor {
    let (r, g, b) = rgb_bytes(c);
    match cap {
        ColorCapability::TrueColor => TerminalColor::Rgb(r, g, b),
        ColorCapability::Ansi256 => TerminalColor::Ansi256(rgb_to_ansi256(r, g, b)),
        ColorCapability::Ansi16 => TerminalColor::Ansi16(rgb_to_ansi16(r, g, b)),
    }
}

/// Guarantee readable foreground against background by flipping to high-contrast
/// white/black if their luminance delta is too low (`< 0.35`).
pub fn ensure_readable_fg(fg: Color, bg: Color, cap: ColorCapability) -> TerminalColor {
    let l_fg = luminance(fg);
    let l_bg = luminance(bg);
    if (l_fg - l_bg).abs() >= 0.35 {
        degrade_color(fg, cap)
    } else if l_bg < 0.5 {
        degrade_color(crate::theme::primitive::WHITE, cap)
    } else {
        degrade_color(crate::theme::primitive::BLACK, cap)
    }
}

fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    // Check grayscale ramp (232..=255) when channels are close.
    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    if max_c - min_c < 10 {
        if r < 8 {
            return 16;
        }
        if r > 248 {
            return 231;
        }
        return 232 + (((r as u16 - 8) * 24) / 247) as u8;
    }
    let ri = ((r as u16 * 5) / 255) as u8;
    let gi = ((g as u16 * 5) / 255) as u8;
    let bi = ((b as u16 * 5) / 255) as u8;
    16 + 36 * ri + 6 * gi + bi
}

fn rgb_to_ansi16(r: u8, g: u8, b: u8) -> u8 {
    let bright = (r as u16 + g as u16 + b as u16) > 382;
    let r_bit = u8::from(r >= 128);
    let g_bit = u8::from(g >= 128);
    let b_bit = u8::from(b >= 128);
    let base = (b_bit << 2) | (g_bit << 1) | r_bit;
    if bright { base + 8 } else { base }
}

/// Collapse pixel spacing into terminal character cells per `docs/nsh-ui-development.md` §4.2:
/// - `< 4px` -> `0 cell`
/// - `4px..=12px` -> `1 cell`
/// - `> 12px` -> `(px / 8.0).ceil()` cells
pub fn collapse_spacing(px: f32) -> u16 {
    if px < 4.0 {
        0
    } else if px <= 12.0 {
        1
    } else {
        (px / 8.0).ceil() as u16
    }
}

/// Unicode box-drawing border styles used to preserve OreUI elevation & modal hierarchy in Terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxBorder {
    /// Single-line crisp frame (`┌─┐│└─┘`) for Cards, Containers, Inputs.
    Single,
    /// Double-line frame (`╔═╗║╚═╝`) for Modals (`Dialog`) and elevated overlays.
    Double,
    /// Rounded frame (`╭─╮│╰─╯`) for Tooltips, Toasts, and floating Menus.
    Rounded,
}

impl BoxBorder {
    /// Return `(top_left, horizontal, top_right, vertical, bottom_left, bottom_right)`.
    pub const fn glyphs(self) -> (char, char, char, char, char, char) {
        match self {
            Self::Single => ('┌', '─', '┐', '│', '└', '┘'),
            Self::Double => ('╔', '═', '╗', '║', '╚', '╝'),
            Self::Rounded => ('╭', '─', '╮', '│', '╰', '╯'),
        }
    }
}

/// Render a deterministic Unicode cell frame for Terminal backend & snapshot testing.
pub fn render_box(
    title: Option<&str>,
    body_lines: &[&str],
    border: BoxBorder,
    inner_width: usize,
) -> String {
    let (tl, h, tr, v, bl, br) = border.glyphs();
    let w = inner_width.max(2);
    let mut out = String::new();

    // Top edge (with optional embedded title).
    out.push(tl);
    if let Some(t) = title {
        let label = format!(" {t} ");
        let label_len = label.chars().count();
        if label_len < w {
            out.push_str(&label);
            for _ in 0..(w - label_len) {
                out.push(h);
            }
        } else {
            for ch in label.chars().take(w) {
                out.push(ch);
            }
        }
    } else {
        for _ in 0..w {
            out.push(h);
        }
    }
    out.push(tr);
    out.push('\n');

    // Body rows.
    for line in body_lines {
        out.push(v);
        let len = line.chars().count();
        if len <= w {
            out.push_str(line);
            for _ in 0..(w - len) {
                out.push(' ');
            }
        } else {
            for ch in line.chars().take(w) {
                out.push(ch);
            }
        }
        out.push(v);
        out.push('\n');
    }

    // Bottom edge.
    out.push(bl);
    for _ in 0..w {
        out.push(h);
    }
    out.push(br);
    out
}

/// Format an interactive Terminal control label with reverse-video / focus markers.
pub fn format_focus_cell(label: &str, focused: bool, disabled: bool) -> String {
    if disabled {
        format!("( {label} )")
    } else if focused {
        format!("[> {label} <]")
    } else {
        format!("[ {label} ]")
    }
}
