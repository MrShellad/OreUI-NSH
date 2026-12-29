//! Layer 3: Component Design Tokens derived strictly from `SemanticTokens`.

use nsh_core::{Color, prelude::PropEnum};

use super::semantic::{AccentRamp, SemanticTokens};

/// Button component tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonTokens {
    /// Outer border width in points (`1 unit` = `2px`).
    pub border_width: f32,
    /// Bottom 3D lip height at rest in points (`2 units` = `4px`).
    pub lip_height: f32,
    /// Horizontal padding for medium button.
    pub padding_x: f32,
    /// Focus ring width.
    pub focus_ring_width: f32,
    /// Outer border color.
    pub border: Color,
    /// Focus ring color.
    pub focus_ring: Color,
    /// Disabled fill color.
    pub disabled_bg: Color,
    /// Disabled lip shadow color.
    pub disabled_shadow: Color,
    /// Disabled foreground color.
    pub disabled_fg: Color,
    /// Disabled border color.
    pub disabled_border: Color,
}

/// Surface / Container / Card tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceTokens {
    /// Default surface fill.
    pub bg: Color,
    /// Elevated / raised surface fill.
    pub bg_raised: Color,
    /// Sunken surface fill.
    pub bg_sunken: Color,
    /// Outer pixel border color.
    pub border: Color,
    /// Top/left specular highlight bevel.
    pub highlight: Color,
    /// Bottom/right bevel shadow.
    pub shadow: Color,
    /// Divider line color.
    pub divider: Color,
    /// Border thickness in points.
    pub border_width: f32,
    /// Inner padding in points.
    pub padding: f32,
    /// Official Bedrock 1.27 `listItemAction` / `detailedCard` pixel drop shadow (`rgba(0,0,0,0.2)`).
    pub drop_shadow: Color,
    /// Official Bedrock 1.27 `listItemAction` default bevel top/left edge (`#5a5b5c`).
    pub item_bevel_tl: Color,
    /// Official Bedrock 1.27 `listItemAction` default bevel bottom/right edge (`#323334`).
    pub item_bevel_br: Color,
    /// Official Bedrock 1.27 `listItemAction` hovered bevel top/left edge (`#69696b`).
    pub item_hover_bevel_tl: Color,
    /// Official Bedrock 1.27 `listItemAction` hovered bevel bottom/right edge (`#3e3e3f`).
    pub item_hover_bevel_br: Color,
    /// Official Bedrock 1.27 `listItemAction` pressed bevel top/left edge (`#464747`).
    pub item_press_bevel_tl: Color,
    /// Official Bedrock 1.27 `listItemAction` pressed bevel bottom/right edge (`#222324`).
    pub item_press_bevel_br: Color,
    /// High-contrast secondary description text on `ListItem` `selected_accent` emerald surface (`>= 6.0:1` contrast).
    pub item_accent_desc: Color,
    /// Directional top/left specular bevel on `ListItem` `selected_accent` emerald surface.
    pub item_accent_bevel_tl: Color,
    /// Directional bottom/right shadow bevel on `ListItem` `selected_accent` emerald surface.
    pub item_accent_bevel_br: Color,
    /// Official Bedrock 1.27 `Accordion` header rest fill (`neutral80`: `#313233` in Dark).
    pub accordion_header_bg: Color,
    /// Official Bedrock 1.27 `Accordion` header hover fill (`#48494a` in Dark).
    pub accordion_header_hover_bg: Color,
    /// Official Bedrock 1.27 `Accordion` header pressed fill (`#242425` in Dark).
    pub accordion_header_press_bg: Color,
    /// Official Bedrock 1.27 `Accordion` header rest bevel top/left edge (`#464747` in Dark).
    pub accordion_header_bevel_tl: Color,
    /// Official Bedrock 1.27 `Accordion` header rest bevel bottom/right edge (`#222324` in Dark).
    pub accordion_header_bevel_br: Color,
    /// Official Bedrock 1.27 `Accordion` header hover bevel top/left edge (`#5a5b5c` in Dark).
    pub accordion_header_hover_bevel_tl: Color,
    /// Official Bedrock 1.27 `Accordion` header hover bevel bottom/right edge (`#323334` in Dark).
    pub accordion_header_hover_bevel_br: Color,
    /// Pixel Skeleton base surface block fill.
    pub skeleton_bg: Color,
    /// Pixel Skeleton inner specular highlight band.
    pub skeleton_highlight: Color,
    /// Official Bedrock 1.27 `inputLegend` top hairline (`rgba(255,255,255,0.2)`).
    pub legend_top_border: Color,
    /// Official Bedrock 1.27 `buttonIconKeyboard` keycap face (`#e6e8eb`).
    pub keycap_bg: Color,
    /// Official Bedrock 1.27 `buttonIconKeyboard` keycap top specular (`#ffffff`).
    pub keycap_highlight: Color,
    /// Official Bedrock 1.27 `buttonIconKeyboard` keycap 3D bottom lip (`#b1b2b5`).
    pub keycap_lip: Color,
    /// Official Bedrock 1.27 `buttonIconKeyboard` keycap border (`#242425`).
    pub keycap_border: Color,
    /// Official Bedrock 1.27 `buttonIconKeyboard` keycap text (`#313233`).
    pub keycap_fg: Color,
    /// Official Bedrock 1.27 Avatar badge colors: Online (`#6cc349`).
    pub badge_online: Color,
    /// Official Bedrock 1.27 Avatar badge colors: Away (`#d3791f`).
    pub badge_away: Color,
    /// Official Bedrock 1.27 Avatar badge colors: Party (`#2e6be5`).
    pub badge_party: Color,
    /// Official Bedrock 1.27 Avatar badge colors: Offline (`#8c8d90`).
    pub badge_offline: Color,
    /// Official Bedrock 1.27 Avatar badge crisp outer frame (`#ffffff`).
    pub badge_border: Color,
    /// Official Bedrock 1.27 `iconStarGolden` filled star color (`#f7db53`).
    pub star_filled: Color,
    /// Official Bedrock 1.27 unfilled rating star interior (`#58585a`).
    pub star_empty: Color,
    /// Official Bedrock 1.27 unfilled rating star top highlight (`#8c8d90`).
    pub star_empty_highlight: Color,
    /// Official Bedrock 1.27 rating star pixel outline (`#1e1e1f`).
    pub star_outline: Color,
    /// Official Bedrock 1.27 `SideMenu` (`neutral80`) container fill (`#313233` in Dark).
    pub side_menu_bg: Color,
    /// Official Bedrock 1.27 `SideMenu` (`neutral80`) selected/hovered item fill (`#48494a` in Dark).
    pub side_menu_item_active_bg: Color,
    /// Official Bedrock 1.27 `SideMenu` (`neutral80`) pressed item fill (`#242425` in Dark).
    pub side_menu_item_press_bg: Color,
    /// Official Bedrock 1.27 `SideMenu` (`neutral80`) light bevel edge (`rgba(255,255,255,0.1)`).
    pub side_menu_bevel_light: Color,
    /// Official Bedrock 1.27 `SideMenu` (`neutral80`) dark bevel edge (`rgba(0,0,0,0.4)`).
    pub side_menu_bevel_dark: Color,
    /// Official Bedrock 1.27 `SideMenu` (`neutral80`) pressed dark bevel edge (`rgba(0,0,0,0.8)`).
    pub side_menu_bevel_press_dark: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) light surface fill (`#e6e8eb`).
    pub header_bg: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) hover fill (`#f4f6f9`).
    pub header_hover_bg: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) pressed fill (`#d0d1d4`).
    pub header_press_bg: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) 4px bottom 3D shadow lip (`#b1b2b5`).
    pub header_shadow: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) primary dark text/icon (`#1e1e1f`).
    pub header_fg: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) primary accent action text (`#1d4d13`, 8.1:1 AAA on `#e6e8eb`).
    pub header_fg_accent: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) disabled text/icon (`#8c8d90`).
    pub header_fg_disabled: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) vertical divider dark groove (`rgba(0,0,0,0.2)`).
    pub header_divider_dark: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) vertical divider specular highlight (`rgba(255,255,255,0.8)`).
    pub header_divider_light: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) bottom drop-shadow hairline (`rgba(0,0,0,0.3)`).
    pub header_drop_shadow: Color,
    /// Official Bedrock 1.27 `NavigationBar` (`neutral20`) focus ring outline (`#000000`).
    pub header_focus: Color,
}

/// Form input (`TextField`, `TextArea`, `Select`, `Checkbox`, `Switch`, `Radio`, `Slider`, `ScrollArea`) tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputTokens {
    /// Input recessed surface fill (`#313233` `GRAY_80` in Bedrock 1.27 `baseTextField_default`).
    pub bg: Color,
    /// Input recessed 4px top inner shadow (`#242425` `GRAY_90` in Bedrock 1.27 `baseTextField_default`).
    pub inner_shadow: Color,
    /// Disabled input 4px top inner shadow (`#8C8D90` `GRAY_50` in Bedrock 1.27 `baseTextField_disabled`).
    pub disabled_inner_shadow: Color,
    /// Input text color.
    pub fg: Color,
    /// Input placeholder color.
    pub placeholder: Color,
    /// Official Bedrock 1.27 text input caret color (`--baseTextFieldCaretColor: #6cc349`).
    pub caret: Color,
    /// High-contrast text selection highlight fill (WCAG AAA against `fg` on `bg`).
    pub selection_bg: Color,
    /// Official Bedrock 1.27 clear-button hover fill (`#48494a`).
    pub clear_hover_bg: Color,
    /// Official Bedrock 1.27 clear-button pressed fill (`#242425`).
    pub clear_pressed_bg: Color,
    /// Default border color.
    pub border: Color,
    /// Focus border color.
    pub border_focus: Color,
    /// Invalid / error border color.
    pub border_invalid: Color,
    /// Active selection / checked track fill.
    pub active_fill: Color,
    /// Official Bedrock 1.27 Switch OFF track fill (`#8C8D90` `GRAY_50`, `offRole="neutral50"`).
    pub switch_off_bg: Color,
    /// Official Bedrock 1.27 Switch OFF `O` glyph color (`#242425` `--mcPrimitiveSwitchOffIconColor`).
    pub switch_off_glyph: Color,
    /// Official Bedrock 1.27 Radio unchecked fill (`#8C8D90` `GRAY_50`, `uncheckedRole="neutral50"`).
    pub radio_unchecked_bg: Color,
    /// Official Bedrock 1.27 Radio unchecked hover fill (`#58585A` `GRAY_60`).
    pub radio_unchecked_hover_bg: Color,
    /// Official Bedrock 1.27 Radio unchecked pressed fill (`#48494A` `GRAY_70`).
    pub radio_unchecked_press_bg: Color,
    /// Official Bedrock 1.27 Radio disabled fill (`#58585A` `GRAY_60`, recessed & dimmer than normal).
    pub radio_disabled_bg: Color,
    /// Official Bedrock 1.27 Radio center 2×2 pixel gem top facet (`#FFFFFF`).
    pub radio_gem_tl: Color,
    /// Official Bedrock 1.27 Radio center 2×2 pixel gem left/right facets (`#E6E8EB`).
    pub radio_gem_mid: Color,
    /// Official Bedrock 1.27 Radio center 2×2 pixel gem bottom facet (`#D0D1D4`).
    pub radio_gem_br: Color,
    /// Official Bedrock 1.27 Radio center 2×2 pixel gem disabled bottom facet (`#B1B2B5`).
    pub radio_gem_br_disabled: Color,
    /// Active thumb / knob fill.
    pub thumb_fill: Color,
    /// Unfilled slider track fill (`#8C8D90` `GRAY_50` matching official `slider-bar-right`).
    pub slider_track_bg: Color,
    /// Unfilled slider track inner highlight bevel.
    pub slider_track_highlight: Color,
    /// Slider thumb resting face fill (`#D0D1D4` `GRAY_30`).
    pub slider_thumb_bg: Color,
    /// Slider thumb hovered face fill (`#B1B2B5` `GRAY_40`).
    pub slider_thumb_hover_bg: Color,
    /// Top & left translucent specular bevel highlight at rest (`WHITE_OPACITY_60`).
    pub bevel_highlight_tl: Color,
    /// Right & bottom translucent soft bevel highlight at rest (`WHITE_OPACITY_40`).
    pub bevel_highlight_br: Color,
    /// Top & left translucent specular bevel highlight on hover (`WHITE_OPACITY_80`).
    pub bevel_highlight_tl_hover: Color,
    /// Right & bottom translucent soft bevel highlight on hover (`WHITE_OPACITY_60`).
    pub bevel_highlight_br_hover: Color,
    /// Translucent track top/left inner highlight overlay (`WHITE_OPACITY_20`, matching `slider-bar-*`).
    pub track_highlight_overlay: Color,
    /// Translucent track bottom/right inner highlight overlay (`WHITE_OPACITY_10`, matching `slider-bar-*`).
    pub track_highlight_overlay_br: Color,
    /// Official Bedrock 1.27 scrollbar track color (`#58585a`).
    pub scrollbar_track_bg: Color,
    /// Official Bedrock 1.27 scrollbar thumb fill (`#e6e8eb`).
    pub scrollbar_thumb_bg: Color,
    /// Official Bedrock 1.27 scrollbar thumb border (`#000000`).
    pub scrollbar_thumb_border: Color,
    /// Official Bedrock 1.27 scrollbar thumb 4px bottom lip (`#58585a`).
    pub scrollbar_thumb_lip: Color,
    /// Official Bedrock 1.27 scrollbar thumb bottom drop shadow (`rgba(0,0,0,0.2)`).
    pub scrollbar_thumb_shadow: Color,
    /// Border width in points.
    pub border_width: f32,
}

/// Overlay (`Dialog`, `Menu`, `Select`, `Tooltip`, `Toast`) tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayTokens {
    /// Scrim backdrop color.
    pub scrim: Color,
    /// Floating panel background.
    pub panel_bg: Color,
    /// Floating panel border.
    pub panel_border: Color,
    /// Dark dropdown / select menu background (`--gray-80` `#313233` in all color schemes).
    pub menu_bg: Color,
    /// Menu item foreground text (`--white` `#ffffff` in all color schemes).
    pub menu_fg: Color,
    /// Disabled menu item foreground text on dark menu surface.
    pub menu_disabled_fg: Color,
    /// Highlighted / hovered menu item fill (`--gray-80` `#313233`, unchanged on hover per OreUI spec).
    pub item_hover_bg: Color,
    /// Highlighted / hovered menu item 2px outline (`color-mix(in srgb, var(--gray-70), var(--white) 20%)`).
    pub item_hover_border: Color,
    /// Active item text color.
    pub item_hover_fg: Color,
    /// Transparent border color for unhovered menu items.
    pub item_rest_border: Color,
    /// Tooltip background.
    pub tooltip_bg: Color,
    /// Tooltip text color.
    pub tooltip_fg: Color,
    /// Official Bedrock 1.27 `bubbleBase` / `bubbleAction` interior fill (`#5d5d5d`).
    pub bubble_bg: Color,
    /// Official Bedrock 1.27 `bubbleBase` / `bubbleAction` inner pixel bevel rim (`#8b8b8b`).
    pub bubble_rim: Color,
    /// Official Bedrock 1.27 `bubbleBase` / `bubbleAction` outer border (`#1e1e1f`).
    pub bubble_border: Color,
    /// Official Bedrock 1.27 Modal header & footer chrome fill (`#48494A` `GRAY_70` in Dark).
    pub modal_chrome_bg: Color,
    /// Official Bedrock 1.27 Modal recessed body tray fill (`#313233` `GRAY_80` in Dark).
    pub modal_body_bg: Color,
    /// Official Bedrock 1.27 Modal sunken metadata footer strip (`#242425` `GRAY_90` in Dark, e.g. Achievement Gamerscore bar).
    pub modal_footer_meta_bg: Color,
    /// Official Bedrock 1.27 Modal outer chrome top/left/right inner pixel bevel highlight.
    pub modal_bevel_tl: Color,
    /// Official Bedrock 1.27 Modal outer chrome bottom/right subtle pixel bevel shadow.
    pub modal_bevel_br: Color,
    /// Official Bedrock 1.27 Modal header bottom inner highlight right above the dark seam.
    pub modal_header_bevel_b: Color,
    /// Official Bedrock 1.27 Modal recessed body inner pixel rim.
    pub modal_body_bevel: Color,
    /// Official Bedrock 1.27 Modal crisp `2px` section divider (`#1E1E1F` in Dark Normal).
    pub modal_divider: Color,
    /// Official Bedrock 1.27 Modal bottom pixel drop shadow (`rgba(0,0,0,0.3)`).
    pub modal_drop_shadow: Color,
    /// Official Bedrock 1.27 Modal close button (`✕`) hovered background (`#58585A` in Dark).
    pub modal_close_hover_bg: Color,
    /// Official Bedrock 1.27 Modal close button (`✕`) pressed background (`#313233` in Dark).
    pub modal_close_press_bg: Color,
    /// Official Bedrock 1.27 Modal close button (`✕`) pixel glyph foreground.
    pub modal_close_fg: Color,
}

/// Aggregated Layer 3 Component Tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComponentTokens {
    /// Button tokens.
    pub button: ButtonTokens,
    /// Surface/Card/Container tokens.
    pub surface: SurfaceTokens,
    /// Form control tokens.
    pub input: InputTokens,
    /// Overlay/Dialog/Menu/Tooltip tokens.
    pub overlay: OverlayTokens,
}

impl ComponentTokens {
    /// Derive all component tokens from semantic tokens.
    pub fn from_semantic(s: &SemanticTokens) -> Self {
        Self {
            button: ButtonTokens {
                border_width: s.unit,
                lip_height: s.unit * 2.0,
                padding_x: s.space_step * 4.0,
                focus_ring_width: s.unit,
                border: s.border_default,
                focus_ring: s.border_focus,
                disabled_bg: s.disabled_bg,
                disabled_shadow: s.disabled_shadow,
                disabled_fg: s.text_disabled,
                disabled_border: s.border_disabled,
            },
            surface: SurfaceTokens {
                bg: s.bg_surface,
                bg_raised: s.bg_surface_raised,
                bg_sunken: s.bg_surface_sunken,
                border: s.border_default,
                highlight: s.bevel_highlight,
                shadow: s.bevel_shadow,
                divider: s.border_divider,
                border_width: s.unit,
                padding: s.space_step * 3.0,
                drop_shadow: crate::theme::primitive::BLACK_OPACITY_20,
                item_bevel_tl: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_70,
                    crate::theme::primitive::WHITE,
                    0.10,
                ),
                item_bevel_br: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_70,
                    crate::theme::primitive::BLACK,
                    0.30,
                ),
                item_hover_bevel_tl: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_60,
                    crate::theme::primitive::WHITE,
                    0.10,
                ),
                item_hover_bevel_br: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_60,
                    crate::theme::primitive::BLACK,
                    0.30,
                ),
                item_press_bevel_tl: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_80,
                    crate::theme::primitive::WHITE,
                    0.10,
                ),
                item_press_bevel_br: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_80,
                    crate::theme::primitive::BLACK,
                    0.30,
                ),
                item_accent_desc: crate::theme::primitive::mix_srgb(
                    s.primary.fg,
                    s.primary.bg_hover,
                    0.14,
                ),
                item_accent_bevel_tl: crate::theme::primitive::mix_srgb(
                    s.primary.bg_hover,
                    crate::theme::primitive::WHITE,
                    0.22,
                ),
                item_accent_bevel_br: crate::theme::primitive::mix_srgb(
                    s.primary.bg_hover,
                    crate::theme::primitive::BLACK,
                    0.34,
                ),
                accordion_header_bg: s.bg_surface_raised,
                accordion_header_hover_bg: s.bg_surface,
                accordion_header_press_bg: s.bg_surface_sunken,
                accordion_header_bevel_tl: crate::theme::primitive::mix_srgb(
                    s.bg_surface_raised,
                    crate::theme::primitive::WHITE,
                    0.10,
                ),
                accordion_header_bevel_br: crate::theme::primitive::mix_srgb(
                    s.bg_surface_raised,
                    crate::theme::primitive::BLACK,
                    0.30,
                ),
                accordion_header_hover_bevel_tl: crate::theme::primitive::mix_srgb(
                    s.bg_surface,
                    crate::theme::primitive::WHITE,
                    0.10,
                ),
                accordion_header_hover_bevel_br: crate::theme::primitive::mix_srgb(
                    s.bg_surface,
                    crate::theme::primitive::BLACK,
                    0.30,
                ),
                skeleton_bg: s.bg_surface_raised,
                skeleton_highlight: crate::theme::primitive::mix_srgb(
                    s.bg_surface,
                    crate::theme::primitive::WHITE,
                    0.12,
                ),
                legend_top_border: crate::theme::primitive::WHITE_OPACITY_20,
                keycap_bg: crate::theme::primitive::GRAY_20,
                keycap_highlight: crate::theme::primitive::WHITE,
                keycap_lip: crate::theme::primitive::GRAY_40,
                keycap_border: crate::theme::primitive::GRAY_90,
                keycap_fg: crate::theme::primitive::GRAY_80,
                badge_online: crate::theme::primitive::GREEN_30,
                badge_away: crate::theme::primitive::ORANGE_20,
                badge_party: crate::theme::primitive::BLUE_20,
                badge_offline: crate::theme::primitive::GRAY_50,
                badge_border: crate::theme::primitive::WHITE,
                star_filled: crate::theme::primitive::STAR_GOLD,
                star_empty: crate::theme::primitive::GRAY_60,
                star_empty_highlight: crate::theme::primitive::GRAY_50,
                star_outline: crate::theme::primitive::GRAY_100,
                side_menu_bg: s.bg_surface_raised,
                side_menu_item_active_bg: s.bg_surface,
                side_menu_item_press_bg: s.bg_surface_sunken,
                side_menu_bevel_light: crate::theme::primitive::WHITE_OPACITY_10,
                side_menu_bevel_dark: crate::theme::primitive::BLACK_OPACITY_40,
                side_menu_bevel_press_dark: crate::theme::primitive::BLACK_OPACITY_80,
                header_bg: crate::theme::primitive::GRAY_20,
                header_hover_bg: crate::theme::primitive::GRAY_10,
                header_press_bg: crate::theme::primitive::GRAY_30,
                header_shadow: crate::theme::primitive::GRAY_40,
                header_fg: crate::theme::primitive::GRAY_100,
                header_fg_accent: crate::theme::primitive::GREEN_70,
                header_fg_disabled: crate::theme::primitive::GRAY_50,
                header_divider_dark: crate::theme::primitive::BLACK_OPACITY_20,
                header_divider_light: crate::theme::primitive::WHITE_OPACITY_80,
                header_drop_shadow: crate::theme::primitive::BLACK_OPACITY_30,
                header_focus: crate::theme::primitive::BLACK,
            },
            input: InputTokens {
                bg: s.bg_surface_raised,
                inner_shadow: s.bg_surface_sunken,
                disabled_inner_shadow: crate::theme::primitive::GRAY_50,
                fg: s.text_primary,
                placeholder: s.text_muted,
                caret: crate::theme::primitive::GREEN_30,
                selection_bg: s.selection_bg,
                clear_hover_bg: crate::theme::primitive::GRAY_70,
                clear_pressed_bg: crate::theme::primitive::GRAY_90,
                border: s.border_default,
                border_focus: s.border_focus,
                border_invalid: s.destructive.bg,
                active_fill: s.primary.bg,
                switch_off_bg: crate::theme::primitive::GRAY_50,
                switch_off_glyph: crate::theme::primitive::GRAY_90,
                radio_unchecked_bg: crate::theme::primitive::GRAY_50,
                radio_unchecked_hover_bg: crate::theme::primitive::GRAY_60,
                radio_unchecked_press_bg: crate::theme::primitive::GRAY_70,
                radio_disabled_bg: crate::theme::primitive::GRAY_60,
                radio_gem_tl: crate::theme::primitive::WHITE,
                radio_gem_mid: crate::theme::primitive::GRAY_20,
                radio_gem_br: crate::theme::primitive::GRAY_30,
                radio_gem_br_disabled: crate::theme::primitive::GRAY_40,
                thumb_fill: s.secondary.bg,
                slider_track_bg: crate::theme::primitive::GRAY_50,
                slider_track_highlight: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_50,
                    crate::theme::primitive::WHITE,
                    0.20,
                ),
                slider_thumb_bg: s.secondary.bg,
                slider_thumb_hover_bg: crate::theme::primitive::GRAY_40,
                bevel_highlight_tl: crate::theme::primitive::WHITE_OPACITY_60,
                bevel_highlight_br: crate::theme::primitive::WHITE_OPACITY_40,
                bevel_highlight_tl_hover: crate::theme::primitive::WHITE_OPACITY_80,
                bevel_highlight_br_hover: crate::theme::primitive::WHITE_OPACITY_60,
                track_highlight_overlay: crate::theme::primitive::WHITE_OPACITY_20,
                track_highlight_overlay_br: crate::theme::primitive::WHITE_OPACITY_10,
                scrollbar_track_bg: crate::theme::primitive::GRAY_60,
                scrollbar_thumb_bg: crate::theme::primitive::GRAY_20,
                scrollbar_thumb_border: crate::theme::primitive::BLACK,
                scrollbar_thumb_lip: crate::theme::primitive::GRAY_60,
                scrollbar_thumb_shadow: crate::theme::primitive::BLACK_OPACITY_20,
                border_width: s.unit,
            },
            overlay: OverlayTokens {
                scrim: s.bg_overlay,
                panel_bg: s.bg_surface,
                panel_border: s.border_default,
                menu_bg: crate::theme::primitive::GRAY_80,
                menu_fg: crate::theme::primitive::WHITE,
                menu_disabled_fg: crate::theme::primitive::GRAY_50,
                item_hover_bg: crate::theme::primitive::GRAY_80,
                item_hover_border: crate::theme::primitive::mix_srgb(
                    crate::theme::primitive::GRAY_70,
                    crate::theme::primitive::WHITE,
                    0.20,
                ),
                item_hover_fg: crate::theme::primitive::WHITE,
                item_rest_border: crate::theme::primitive::TRANSPARENT,
                tooltip_bg: s.bg_surface_deep,
                tooltip_fg: s.text_primary,
                bubble_bg: crate::theme::primitive::BUBBLE_BG,
                bubble_rim: crate::theme::primitive::BUBBLE_RIM,
                bubble_border: crate::theme::primitive::GRAY_100,
                modal_chrome_bg: s.bg_surface,
                modal_body_bg: s.bg_surface_raised,
                modal_footer_meta_bg: s.bg_surface_sunken,
                modal_bevel_tl: s.bevel_highlight,
                modal_bevel_br: s.bevel_shadow,
                modal_header_bevel_b: crate::theme::primitive::mix_srgb(
                    s.bg_surface,
                    crate::theme::primitive::WHITE,
                    0.16,
                ),
                modal_body_bevel: crate::theme::primitive::mix_srgb(
                    s.bg_surface_raised,
                    crate::theme::primitive::WHITE,
                    0.10,
                ),
                modal_divider: s.border_default,
                modal_drop_shadow: crate::theme::primitive::BLACK_OPACITY_30,
                modal_close_hover_bg: s.neutral.bg_hover,
                modal_close_press_bg: s.neutral.bg_pressed,
                modal_close_fg: s.text_primary,
            },
        }
    }
}

/// Visual button / action variant mapping to OreUI's accent ramps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OreVariant {
    /// Hero prominent green action (Display uppercase bold typography + pixel drop shadow).
    Hero,
    /// Primary green action (regular body typography).
    #[default]
    Primary,
    /// Secondary light-gray action.
    Secondary,
    /// Neutral dark-gray action.
    Neutral,
    /// Destructive red action.
    Danger,
    /// Ghost transparent action (no 3D lip at rest).
    Ghost,
    /// Minecraft Legends cyan accent.
    Legends,
    /// Minecraft Dungeons warm orange accent.
    Dungeons,
    /// Gold highlight accent.
    Gold,
    /// Realms purple accent.
    Realms,
}

impl OreVariant {
    /// Resolve the semantic `AccentRamp` for this variant.
    pub fn ramp(self, s: &SemanticTokens) -> AccentRamp {
        match self {
            Self::Hero | Self::Primary => s.primary,
            Self::Secondary => s.secondary,
            Self::Neutral | Self::Ghost => s.neutral,
            Self::Danger => s.destructive,
            Self::Legends => s.legends,
            Self::Dungeons => s.dungeons,
            Self::Gold => s.gold,
            Self::Realms => s.realms,
        }
    }
}
