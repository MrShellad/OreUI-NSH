//! Verification tests for the 3-layer OreUI Design Token system, host signals,
//! 3D bevel states, mobile >= 44pt touch target, and Terminal cell degradation.

use nsh_oreui::{
    foundation::{
        BevelState, BevelStyle, BoxBorder, ColorCapability, MIN_TOUCH_TARGET_PT, Size,
        TerminalColor, collapse_spacing, degrade_color, ensure_readable_fg, format_focus_cell,
        render_box,
    },
    theme::{
        ColorScheme, Contrast, Direction, HostSignals, OreTheme, OreVariant, default_theme_json,
        high_contrast_theme_json, primitive,
    },
};

#[test]
fn host_signals_drive_semantic_and_component_tokens() {
    let dark = OreTheme::default();
    assert_eq!(dark.semantic.bg_surface, primitive::GRAY_70);
    assert_eq!(dark.semantic.text_primary, primitive::WHITE);
    assert_eq!(dark.semantic.motion_fast_ms, primitive::MOTION_FAST_MS);

    let light_hc = OreTheme::resolve(
        HostSignals {
            color_scheme: ColorScheme::Light,
            contrast: Contrast::High,
            font_scale: 1.5,
            ui_scale: 1.0,
            reduced_motion: true,
            direction: Direction::Rtl,
        },
        Some("'Fusion Pixel', sans-serif"),
        None,
    );
    assert_eq!(light_hc.semantic.bg_surface, primitive::GRAY_20);
    assert_eq!(light_hc.semantic.text_primary, primitive::GRAY_100);
    assert_eq!(light_hc.semantic.border_default, primitive::BLACK);
    assert_eq!(light_hc.semantic.motion_fast_ms, 0.0);
    assert_eq!(light_hc.semantic.font_size_body, 24.0);
    assert_eq!(light_hc.semantic.font_body, "'Fusion Pixel', sans-serif");
    assert_eq!(light_hc.signals.direction, Direction::Rtl);
}

#[test]
fn theme_json_exports_valid_json() {
    let default_val: serde_json::Value = serde_json::from_str(&default_theme_json()).unwrap();
    assert_eq!(default_val["colorScheme"], "dark");
    assert_eq!(default_val["contrast"], "normal");

    let hc_val: serde_json::Value = serde_json::from_str(&high_contrast_theme_json()).unwrap();
    assert_eq!(hc_val["contrast"], "high");
}

#[test]
fn bevel_depresses_on_press_and_respects_reduced_motion() {
    let normal = OreTheme::default();
    let rest = BevelStyle::for_variant(&normal, OreVariant::Primary, BevelState::Rest);
    let hover = BevelStyle::for_variant(&normal, OreVariant::Primary, BevelState::Hover);
    let pressed = BevelStyle::for_variant(&normal, OreVariant::Primary, BevelState::Pressed);
    let disabled = BevelStyle::for_variant(&normal, OreVariant::Primary, BevelState::Disabled);
    let flat_disabled =
        BevelStyle::for_variant_flat(&normal, OreVariant::Primary, BevelState::Disabled);
    assert_eq!(rest.lip_height, 4.0);
    assert_eq!(rest.translate_y, 0.0);
    // Official Bedrock 1.27: Hover deepens face to GREEN_60 and doubles TL/BR specular white alpha.
    assert_eq!(hover.fill, primitive::GREEN_60);
    assert_eq!(hover.highlight_tl, primitive::WHITE_OPACITY_40);
    assert_eq!(hover.highlight_br, primitive::WHITE_OPACITY_30);
    assert_eq!(pressed.lip_height, 0.0);
    assert_eq!(pressed.translate_y, 4.0);
    // Elevated disabled retains 4px GRAY_50 lip; flat disabled collapses lip to 0.
    assert_eq!(disabled.fill, primitive::GRAY_40);
    assert_eq!(disabled.lip_height, 4.0);
    assert_eq!(flat_disabled.lip_height, 0.0);

    let reduced = OreTheme::resolve(
        HostSignals {
            reduced_motion: true,
            ..HostSignals::default()
        },
        None,
        None,
    );
    let pressed_reduced =
        BevelStyle::for_variant(&reduced, OreVariant::Primary, BevelState::Pressed);
    assert_eq!(pressed_reduced.lip_height, 0.0);
    assert_eq!(pressed_reduced.translate_y, 0.0);
}

#[test]
fn mobile_touch_targets_always_meet_44pt_minimum() {
    for size in [Size::Sm, Size::Md, Size::Lg] {
        assert!(size.touch_height() >= MIN_TOUCH_TARGET_PT);
        assert!(size.height(false) >= MIN_TOUCH_TARGET_PT);
        assert!(size.scaled_height(false, 0.5) >= MIN_TOUCH_TARGET_PT);
    }
}

#[test]
fn ui_scale_scales_geometry_and_typography_proportionally() {
    let base = OreTheme::resolve(HostSignals::default(), None, None);
    let scaled = OreTheme::resolve(
        HostSignals {
            ui_scale: 1.5,
            ..HostSignals::default()
        },
        None,
        None,
    );
    assert_eq!(scaled.semantic.ui_scale, 1.5);
    assert_eq!(scaled.semantic.unit, base.semantic.unit * 1.5);
    assert_eq!(scaled.semantic.space_step, base.semantic.space_step * 1.5);
    assert_eq!(
        scaled.semantic.font_size_body,
        base.semantic.font_size_body * 1.5
    );
    assert_eq!(
        scaled.component.button.border_width,
        base.component.button.border_width * 1.5
    );
    assert_eq!(
        scaled.component.button.lip_height,
        base.component.button.lip_height * 1.5
    );
    assert_eq!(
        Size::Lg.scaled_height(true, 1.5),
        Size::Lg.pointer_height() * 1.5
    );
}

#[test]
fn terminal_degradation_rules_match_spec() {
    // Spacing collapse: <4px -> 0, 4..=12px -> 1, >12px -> ceil(px/8)
    assert_eq!(collapse_spacing(0.0), 0);
    assert_eq!(collapse_spacing(3.9), 0);
    assert_eq!(collapse_spacing(4.0), 1);
    assert_eq!(collapse_spacing(12.0), 1);
    assert_eq!(collapse_spacing(16.0), 2);
    assert_eq!(collapse_spacing(20.0), 3);

    // Color degradation across TrueColor, Ansi256, Ansi16
    assert_eq!(
        degrade_color(primitive::GREEN_50, ColorCapability::TrueColor),
        TerminalColor::Rgb(0x3c, 0x85, 0x27)
    );
    assert!(matches!(
        degrade_color(primitive::GREEN_50, ColorCapability::Ansi256),
        TerminalColor::Ansi256(_)
    ));
    assert!(matches!(
        degrade_color(primitive::GREEN_50, ColorCapability::Ansi16),
        TerminalColor::Ansi16(_)
    ));

    // Contrast guard flips unreadable fg on dark bg to white
    assert_eq!(
        ensure_readable_fg(
            primitive::GRAY_100,
            primitive::GRAY_90,
            ColorCapability::TrueColor
        ),
        TerminalColor::Rgb(255, 255, 255)
    );

    // Box drawing & focus cell formatting
    let frame = render_box(Some("Dialog"), &["Confirm?"], BoxBorder::Double, 12);
    assert!(frame.starts_with("╔ Dialog ════╗\n"));
    assert!(frame.contains("║Confirm?    ║"));
    assert!(frame.ends_with("╚════════════╝"));
    assert_eq!(format_focus_cell("Play", true, false), "[> Play <]");
    assert_eq!(format_focus_cell("Play", false, true), "( Play )");
}

#[test]
fn bedrock_127_switch_stepped_keyframes_match_official_spec() {
    use nsh_oreui::foundation::motion::{
        DURATION_BUBBLE_MS, DURATION_COLLAPSE_MS, DURATION_DRAWER_MS, DURATION_EXPAND_MS,
        DURATION_PRESS_MS, DURATION_SHAKE_MS, DURATION_SLIDER_MS, DURATION_SPINNER_MS,
        DURATION_SWITCH_MS, SPINNER_TRAIL_ALPHA, spinner_block_trail, switch_stepped_keyframes,
    };

    // Official Bedrock 1.27 durations
    assert_eq!(DURATION_PRESS_MS, 50.0);
    assert_eq!(DURATION_COLLAPSE_MS, 100.0);
    assert_eq!(DURATION_SHAKE_MS, 200.0);
    assert_eq!(DURATION_EXPAND_MS, 225.0);
    assert_eq!(DURATION_SWITCH_MS, 250.0);
    assert_eq!(DURATION_SLIDER_MS, 300.0);
    assert_eq!(DURATION_BUBBLE_MS, 350.0);
    assert_eq!(DURATION_DRAWER_MS, 400.0);
    assert_eq!(DURATION_SPINNER_MS, 880.0);

    // 8-block clockwise stepped pixel Spinner trail: head reaches block `k` at step `k`.
    for block in 0..8 {
        let trail = spinner_block_trail(block);
        assert_eq!(trail[block], SPINNER_TRAIL_ALPHA[0]);
        assert_eq!(trail[(block + 1) % 8], SPINNER_TRAIL_ALPHA[1]);
        assert_eq!(trail[(block + 7) % 8], SPINNER_TRAIL_ALPHA[7]);
    }

    // 1:1 pixel-stepped Switch ON keyframes (LTR, travel=28pt, unit=2pt):
    // 0% start -> 25% 1.25x stretch -> 50% hit end -> 75% rebound -2pt -> 100% settle.
    let on_ltr = switch_stepped_keyframes(true, 28.0, 2.0, false);
    assert_eq!(on_ltr[0].offset, 0.0);
    assert_eq!(on_ltr[0].translate_x, 0.0);
    assert_eq!(on_ltr[0].scale_x, 1.0);
    assert_eq!(on_ltr[1].offset, 0.25);
    assert_eq!(on_ltr[1].scale_x, 1.25);
    assert_eq!(on_ltr[2].offset, 0.50);
    assert_eq!(on_ltr[2].translate_x, 28.0);
    assert_eq!(on_ltr[2].scale_x, 1.0);
    assert_eq!(on_ltr[3].offset, 0.75);
    assert_eq!(on_ltr[3].translate_x, 26.0); // -2pt overshoot rebound!
    assert_eq!(on_ltr[4].offset, 1.0);
    assert_eq!(on_ltr[4].translate_x, 28.0);

    // OFF keyframes mirror ON cleanly, and RTL mirrors LTR cleanly.
    let off_ltr = switch_stepped_keyframes(false, 28.0, 2.0, false);
    assert_eq!(off_ltr[0].translate_x, 28.0);
    assert_eq!(off_ltr[1].scale_x, 1.25);
    assert_eq!(off_ltr[2].translate_x, 0.0);
    assert_eq!(off_ltr[3].translate_x, 2.0); // +2pt rebound!
    assert_eq!(off_ltr[4].translate_x, 0.0);

    let on_rtl = switch_stepped_keyframes(true, 28.0, 2.0, true);
    assert_eq!(on_rtl, off_ltr);

    // Directional Drawer slide origins match docked edges:
    // Right slides from +width, Left slides from -width, Bottom slides from +360*scale.
    use nsh_oreui::{
        DialogSize, DrawerSide,
        components::{dialog::resolve_dialog_max_width, drawer::drawer_slide_origin},
    };
    assert_eq!(drawer_slide_origin(DrawerSide::Right, 380.0, 1.0), 380.0);
    assert_eq!(drawer_slide_origin(DrawerSide::Left, 380.0, 1.0), -380.0);
    assert_eq!(drawer_slide_origin(DrawerSide::Bottom, 380.0, 1.0), 360.0);
    assert_eq!(drawer_slide_origin(DrawerSide::Right, 380.0, 1.5), 570.0);
    assert_eq!(drawer_slide_origin(DrawerSide::Left, 380.0, 1.5), -570.0);

    // Official Bedrock 1.27 Modal width presets & 3-zone layered surface tokens:
    // Header/Footer chrome (`#48494A`) must be brighter than recessed Body tray (`#313233`) in Dark.
    assert_eq!(resolve_dialog_max_width(DialogSize::Sm, None), 380.0);
    assert_eq!(resolve_dialog_max_width(DialogSize::Md, None), 476.0);
    assert_eq!(resolve_dialog_max_width(DialogSize::Lg, None), 600.0);
    assert_eq!(resolve_dialog_max_width(DialogSize::Md, Some(520.0)), 520.0);
    assert_eq!(resolve_dialog_max_width(DialogSize::Sm, Some(100.0)), 240.0);
    let dark_ot = OreTheme::default().component.overlay;
    assert_eq!(dark_ot.modal_chrome_bg, primitive::GRAY_70);
    assert_eq!(dark_ot.modal_body_bg, primitive::GRAY_80);
    assert_eq!(dark_ot.modal_footer_meta_bg, primitive::GRAY_90);
    assert_ne!(dark_ot.modal_chrome_bg, dark_ot.modal_body_bg);
}

#[test]
fn input_selection_highlight_meets_wcag_aaa_contrast() {
    use nsh_core::{Color, Hsla, geometry::percentage, selection::highlight_color};

    fn channel_lin(c: u8) -> f64 {
        let s = f64::from(c) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    fn luminance(c: Color) -> f64 {
        let r = ((c.0 >> 24) & 0xff) as u8;
        let g = ((c.0 >> 16) & 0xff) as u8;
        let b = ((c.0 >> 8) & 0xff) as u8;
        0.2126 * channel_lin(r) + 0.7152 * channel_lin(g) + 0.0722 * channel_lin(b)
    }
    fn composite_over(fg: Color, bg: Color) -> Color {
        let a = f64::from(fg.0 & 0xff) / 255.0;
        let inv = 1.0 - a;
        let blend = |shift: u32| -> u32 {
            let fc = f64::from((fg.0 >> shift) & 0xff);
            let bc = f64::from((bg.0 >> shift) & 0xff);
            (fc * a + bc * inv).round().clamp(0.0, 255.0) as u32
        };
        Color((blend(24) << 24) | (blend(16) << 16) | (blend(8) << 8) | 0xff)
    }
    fn contrast_ratio(a: Color, b: Color) -> f64 {
        let (l1, l2) = {
            let la = luminance(a);
            let lb = luminance(b);
            if la >= lb { (la, lb) } else { (lb, la) }
        };
        (l1 + 0.05) / (l2 + 0.05)
    }

    for scheme in [ColorScheme::Dark, ColorScheme::Light] {
        for contrast in [Contrast::Normal, Contrast::High] {
            let theme = OreTheme::resolve(
                HostSignals {
                    color_scheme: scheme,
                    contrast,
                    ..HostSignals::default()
                },
                None,
                None,
            );
            let it = theme.component.input;
            // Verify Hsla roundtrip preserves alpha < 0xff so NSH does not crush it to 30%.
            let roundtripped: Color = Hsla::from(it.selection_bg).into();
            let alpha = roundtripped.0 & 0xff;
            assert!(
                alpha > 0 && alpha < 0xff,
                "selection_bg must be translucent (0 < alpha < 255) for {:?}/{:?}, got {alpha}",
                scheme,
                contrast
            );
            let effective = highlight_color(roundtripped, percentage(0.3));
            let blended_bg = composite_over(effective, it.bg);
            let ratio = contrast_ratio(it.fg, blended_bg);
            assert!(
                ratio >= 7.0,
                "Input selection contrast must meet WCAG AAA (>= 7.0) for {:?}/{:?}, got {:.2}:1 (bg #{:08x}, fg #{:08x})",
                scheme,
                contrast,
                ratio,
                blended_bg.0,
                it.fg.0
            );
        }
    }
}
