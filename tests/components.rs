//! Comprehensive verification suite for all 41 `nsh-oreui` component families (46 exported elements):
//! - Rust SSOT state machines (keyboard navigation, Focus Trap, Slider throttling, Rating stepping)
//! - Headless multi-platform rendering via `nsh-testing`
//! - Terminal (Cells) lossless degradation snapshots
//! - TSX UI set registration parity

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_oreui::{
    components::{
        accordion::terminal_accordion_snapshot,
        avatar::{AvatarStatus, terminal_avatar_snapshot},
        badge::{format_badge_text, terminal_badge_snapshot},
        bubble::terminal_bubble_snapshot,
        button::terminal_button_snapshot,
        callout_banner::{BannerTone, terminal_callout_banner_snapshot},
        card::terminal_card_snapshot,
        carousel::{CarouselState, terminal_carousel_snapshot},
        checkbox::{CheckState, terminal_checkbox_snapshot},
        code_input::terminal_code_input_snapshot,
        container::terminal_container_snapshot,
        description_list::terminal_description_list_snapshot,
        detailed_card::terminal_detailed_card_snapshot,
        dialog::{DialogState, terminal_dialog_snapshot},
        divider::{DividerOrientation, terminal_divider_snapshot},
        drawer::terminal_drawer_snapshot,
        empty_state::terminal_empty_state_snapshot,
        filter_bar::terminal_filter_bar_snapshot,
        icon_button::terminal_icon_button_snapshot,
        input_legend::terminal_input_legend_snapshot,
        list_item::terminal_list_item_snapshot,
        menu::{MenuState, terminal_menu_snapshot},
        navigation::terminal_navigation_snapshot,
        progress_bar::terminal_progress_bar_snapshot,
        progress_ring::terminal_progress_ring_snapshot,
        radio_group::{RadioGroupState, terminal_radio_group_snapshot},
        rating::{RatingState, terminal_rating_snapshot},
        scroll_area::terminal_scrollbar_column,
        segmented_control::{SegmentedControlState, terminal_segmented_control_snapshot},
        select::{SelectState, terminal_select_snapshot},
        skeleton::terminal_skeleton_snapshot,
        slider::{SliderState, terminal_slider_snapshot},
        spinner::terminal_spinner_snapshot,
        stepper::{StepperState, format_stepper_value, terminal_stepper_snapshot},
        switch::terminal_switch_snapshot,
        table::{TableState, terminal_table_snapshot},
        tabs::{TabsState, terminal_tabs_snapshot},
        tag::terminal_tag_snapshot,
        text_area::terminal_text_area_snapshot,
        text_field::terminal_text_field_snapshot,
        text_field_with_button::terminal_text_field_with_button_snapshot,
        toast::{ToastTone, terminal_toast_snapshot},
        toggle_group::{ToggleGroupState, ToggleSelectionMode, terminal_toggle_group_snapshot},
        tooltip::terminal_tooltip_status_bar,
    },
    *,
};
use nsh_testing::Headless;

#[test]
fn state_machines_keyboard_and_focus_trap_loops() {
    // 1. ToggleGroup (Single & Multiple + Arrow roving focus)
    let mut single = ToggleGroupState::new(ToggleSelectionMode::Single, vec!["a".into()]);
    assert!(!single.toggle("a"));
    assert!(single.toggle("b"));
    assert!(single.is_selected("b"));
    assert!(!single.is_selected("a"));
    single.move_focus(-1, 3);
    assert_eq!(single.focused_index, 2);

    let mut multi = ToggleGroupState::new(ToggleSelectionMode::Multiple, vec![]);
    assert!(multi.toggle("bold"));
    assert!(multi.toggle("italic"));
    assert!(multi.is_selected("bold") && multi.is_selected("italic"));
    assert!(multi.toggle("bold"));
    assert!(!multi.is_selected("bold"));

    // 2. Checkbox tri-state
    assert_eq!(CheckState::Unchecked.toggle(), CheckState::Checked);
    assert_eq!(CheckState::Indeterminate.toggle(), CheckState::Checked);
    assert_eq!(CheckState::Checked.toggle(), CheckState::Unchecked);

    // 3. RadioGroup wrapping arrow navigation
    let mut radio = RadioGroupState::new(vec!["survival".into(), "creative".into()], Some("survival".into()));
    assert_eq!(radio.step(1), Some("creative"));
    assert_eq!(radio.step(1), Some("survival"));

    // 4. Slider step snapping & high-frequency drag deduplication
    let mut slider = SliderState::new(0.0, 100.0, 10.0, 23.0);
    assert_eq!(slider.value, 20.0);
    assert_eq!(slider.update_raw(24.0), None); // converged to same step -> no bridge event
    assert_eq!(slider.update_raw(26.0), Some(30.0));
    assert_eq!(slider.step_by(1), Some(40.0));
    assert_eq!(slider.step_by(-10), Some(0.0));

    // 5. Dialog Focus Trap & Esc focus restoration
    let mut dlg = DialogState::new(vec!["confirm".into(), "cancel".into()]);
    dlg.open_from("delete-world-btn");
    assert!(dlg.open);
    assert_eq!(dlg.trap_tab(false), Some("cancel"));
    assert_eq!(dlg.trap_tab(false), Some("confirm")); // wraps inside trap
    assert_eq!(dlg.trap_tab(true), Some("cancel")); // Shift+Tab wraps backwards
    assert_eq!(dlg.close(), Some("delete-world-btn".into()));
    assert!(!dlg.open);

    // 6. Menu keyboard arrows, confirm, dismiss
    let mut menu = MenuState::new(vec!["Copy".into(), "Rename".into(), "Delete".into()]);
    menu.open();
    assert_eq!(menu.move_active(1), Some("Rename"));
    assert_eq!(menu.confirm(), Some("Rename".into()));
    assert!(!menu.open);
    menu.open();
    menu.dismiss();
    assert!(!menu.open);

    // 7. Select filterable list + arrows + confirm
    let mut sel = SelectState::new(
        vec!["Overworld".into(), "Nether".into(), "The End".into()],
        None,
    );
    sel.open = true;
    sel.filter = "er".into();
    assert_eq!(sel.filtered_options(), vec!["Overworld", "Nether"]);
    sel.move_highlight(1);
    assert_eq!(sel.confirm(), Some("Nether".into()));

    // 8. Tabs Left/Right arrow navigation
    let mut tabs = TabsState::new(vec!["Play".into(), "Realms".into(), "Servers".into()], "Play");
    assert_eq!(tabs.step(1), Some("Realms"));
    assert_eq!(tabs.step(-2), Some("Servers"));

    // 9. Table row navigation
    let mut tbl = TableState::new(3);
    assert_eq!(tbl.active_row, Some(0));
    assert_eq!(tbl.move_row(1), Some(1));
    assert_eq!(tbl.move_row(5), Some(2));

    // 10. SegmentedControl wrapping Left/Right arrow navigation
    let mut seg = SegmentedControlState::new(
        vec!["invited".into(), "friends".into(), "fof".into()],
        "friends",
    );
    assert_eq!(seg.step(1), Some("fof"));
    assert_eq!(seg.step(1), Some("invited"));
    assert_eq!(seg.step(-1), Some("fof"));

    // 11. Rating keyboard stepping & clamping
    let mut rat = RatingState::new(5, 3.0);
    assert_eq!(rat.step(1), Some(4.0));
    assert_eq!(rat.step(5), Some(5.0));
    assert_eq!(rat.step(1), None);
    assert_eq!(rat.step(-2), Some(3.0));
}

#[test]
fn terminal_cell_snapshots_cover_all_27_components() {
    assert_eq!(terminal_button_snapshot("Play", true, false), "[> Play <]");
    assert_eq!(terminal_icon_button_snapshot("⚙", false, false), "[ ⚙ ]");
    assert!(terminal_container_snapshot(Some("World"), &["Seed: 42"], 14, 8.0).contains("┌ World "));
    assert!(terminal_card_snapshot(Some("Server"), &["Online"], Some("Join"), 12).contains("────"));
    assert_eq!(terminal_divider_snapshot(DividerOrientation::Horizontal, 4), "────");
    assert_eq!(terminal_tag_snapshot("NEW"), "<NEW>");
    assert_eq!(terminal_scrollbar_column(4, 0.0), vec!['█', '░', '░', '░']);
    assert_eq!(terminal_toggle_group_snapshot(&["A", "B"], &["A"]), "[*A*] [ B ]");
    assert_eq!(
        terminal_segmented_control_snapshot(&["受邀玩家", "好友", "好友的好友"], "好友"),
        "[ 受邀玩家 ]│[*好友*]│[ 好友的好友 ]"
    );
    assert_eq!(terminal_text_field_snapshot("Steve", "Name", true, 6), "[>Steve_<]");
    assert!(terminal_text_area_snapshot("Line 1\nLine 2", 8).contains("│Line 2  │"));
    assert_eq!(terminal_checkbox_snapshot(CheckState::Checked, "Auto-save"), "[x] Auto-save");
    assert_eq!(terminal_switch_snapshot(true, "Fancy Graphics"), "[ON ] Fancy Graphics");
    assert_eq!(
        terminal_radio_group_snapshot(&["Easy", "Hard"], Some("Hard")),
        "( ) Easy\n(*) Hard"
    );
    let slider = SliderState::new(0.0, 100.0, 10.0, 50.0);
    assert_eq!(terminal_slider_snapshot(&slider, 5), "[==●--]");
    assert!(terminal_dialog_snapshot("Delete?", &["Are you sure?"], 16).starts_with("╔ Delete? "));
    assert!(terminal_menu_snapshot(&["Edit", "Delete"], 1, 10).contains("> Delete"));
    let sel = SelectState::new(vec!["Peaceful".into(), "Normal".into()], Some("Normal".into()));
    assert!(terminal_select_snapshot(&sel, 12).contains("✓ Normal"));
    assert_eq!(terminal_tooltip_status_bar("Press F3 for debug"), "Hint: Press F3 for debug");
    assert_eq!(terminal_tabs_snapshot(&["Worlds", "Friends"], "Worlds"), "[_Worlds_]│  Friends  ");
    assert_eq!(terminal_navigation_snapshot(&["Play", "Settings"], 0), "[1:Play*] |  2:Settings ");
    assert_eq!(terminal_accordion_snapshot("Video", true, "FOV: 70"), "▾ Video\n  FOV: 70");
    assert!(terminal_table_snapshot(&["Name", "Ping"], &[&["Local", "12ms"]]).contains("┌───────┬──────┐"));
    assert_eq!(terminal_progress_bar_snapshot(50.0, 100.0, 8), "████░░░░ 50%");
    assert_eq!(terminal_progress_ring_snapshot(100.0, 100.0), "⣿ 100%");
    assert_eq!(terminal_spinner_snapshot(0, false), "⠋ Loading");
    assert_eq!(terminal_spinner_snapshot(0, true), "● Loading");
    assert!(terminal_toast_snapshot(ToastTone::Success, "World saved", 14).contains("╭ OK "));
    assert!(terminal_list_item_snapshot("My World", Some("Survival"), true, 16).contains("> My World"));
    assert!(terminal_detailed_card_snapshot("Cherry Valley", Some("Official"), true, 20).contains("* Cherry Valley *"));
    assert!(terminal_callout_banner_snapshot(BannerTone::Info, "1.27 Update", 16).contains("┌ INFO "));
    assert_eq!(terminal_avatar_snapshot("Alex Builder", AvatarStatus::Online), "[AB]●");
    assert!(terminal_drawer_snapshot("Friends", &["Alex"], 14).starts_with("╔ Friends "));
    assert_eq!(terminal_filter_bar_snapshot("survival", 2), "[⌕ survival] (Filters: 2)");
    assert_eq!(terminal_input_legend_snapshot(&[("Enter", "Select"), ("Esc", "Back")]), "[Enter] Select   [Esc] Back");
    assert_eq!(terminal_code_input_snapshot("MC2", 6), "[M] [C] [2] [·] [·] [·]");
    assert!(terminal_empty_state_snapshot("No Worlds", Some("Create one"), 16).contains("◇ No Worlds"));
    assert!(terminal_bubble_snapshot(Some("Tip"), "Rich popover", 16).starts_with("╭ Tip "));
    assert_eq!(terminal_rating_snapshot(4.5, 5, Some(128)), "★★★★⯨ 4.5 (128)");
    assert_eq!(terminal_text_field_with_button_snapshot("86753", "Seed", "Roll", 6), "[ 86753_ ][ Roll ]");
    assert!(terminal_description_list_snapshot(Some("Stats"), &[("Score", "G 10")], 16).contains("Score: G 10"));

    // New low-priority components: Badge, Skeleton, Carousel, Stepper
    assert_eq!(format_badge_text(Some(0), 99, false, false, None), None);
    assert_eq!(format_badge_text(Some(0), 99, true, false, None), Some("0".into()));
    assert_eq!(format_badge_text(Some(120), 99, false, false, None), Some("99+".into()));
    assert_eq!(terminal_badge_snapshot(Some(5), 99, false, None), "(5)");
    assert_eq!(terminal_badge_snapshot(None, 99, true, None), "(●)");
    assert_eq!(terminal_skeleton_snapshot(2, 6), "▒▒▒▒▒▒\n▒▒▒▒");

    let mut car = CarouselState::new(3, 0, true);
    assert_eq!(car.prev_slide(), Some(2));
    assert_eq!(car.next_slide(), Some(0));
    assert_eq!(car.go_to(1), Some(1));
    assert!(terminal_carousel_snapshot(&["Slide A", "Slide B"], 1, 20).contains("Slide B"));

    let mut stp = StepperState::new(2.0, 10.0, 2.0, 4.0);
    assert_eq!(stp.increment(), Some(6.0));
    assert_eq!(stp.decrement(), Some(4.0));
    assert_eq!(stp.set_clamped(99.0), Some(10.0));
    assert!(!stp.can_increment());
    assert_eq!(format_stepper_value(16.0, Some("区块")), "16 区块");
    assert_eq!(terminal_stepper_snapshot(16.0, Some("区块")), "[-] [ 16 区块 ] [+]");
}

#[component]
fn GallerySmokeApp() -> impl IntoElement {
    container()
        .variant(ContainerVariant::Surface)
        .child(
            navigation()
                .title(SharedString::from("OreUI-NSH"))
                .child(tag().tone(TagTone::Primary).label(SharedString::from("0.10"))),
        )
        .child(
            callout_banner()
                .tone(BannerTone::Info)
                .title(SharedString::from("Bedrock 1.27 Ready"))
                .dismissible(true),
        )
        .child(
            filter_bar()
                .placeholder(SharedString::from("Search..."))
                .active_filter_count(1),
        )
        .child(
            card()
                .title(SharedString::from("World Settings"))
                .child(
                    list_item()
                        .title(SharedString::from("New World"))
                        .description(SharedString::from("Survival"))
                        .leading(avatar().name(SharedString::from("Steve")).status(AvatarStatus::Online))
                        .is_selected(true),
                )
                .child(
                    detailed_card()
                        .title(SharedString::from("Cherry Valley"))
                        .subtitle(SharedString::from("Official Template")),
                )
                .child(
                    button()
                        .variant(OreVariant::Primary)
                        .size(nsh_oreui::Size::Md)
                        .child("Play World"),
                )
                .child(code_input().length(6).groups(2).mode(CodeInputMode::Alphanumeric))
                .child(
                    text_field_with_button()
                        .label(SharedString::from("Seed"))
                        .default_value(SharedString::from("8675309"))
                        .button_label(SharedString::from("Roll")),
                )
                .child(rating().default_value(4.5).show_value(true).count(128))
                .child(
                    description_list()
                        .title(SharedString::from("Stats"))
                        .child(stat_item().label(SharedString::from("Score")).value(SharedString::from("G 10"))),
                )
                .child(empty_state().compact(true).title(SharedString::from("No invites")))
                .child(divider())
                .child(switch().default_checked(true).child("Multiplayer"))
                .child(checkbox().default_checked(true).child("Allow Cheats"))
                .child(progress_bar().value(75.0))
                .child(progress_ring().value(50.0))
                .child(spinner())
                .child(badge().count(Some(12)).tone(BadgeTone::Danger))
                .child(skeleton().variant(SkeletonVariant::Text).lines(2))
                .child(stepper().label(SharedString::from("Max Players")).default_value(8.0).min(2.0).max(30.0))
                .child(
                    carousel()
                        .slide_count(2)
                        .height(140.0)
                        .child(carousel_slide().index(0).title(SharedString::from("Marketplace Pass")))
                        .child(carousel_slide().index(1).title(SharedString::from("Realms Plus"))),
                ),
        )
        .child(
            input_legend()
                .child(keycap().label(SharedString::from("Enter")).hint(SharedString::from("Select")))
                .child(keycap().label(SharedString::from("Esc")).hint(SharedString::from("Back"))),
        )
}

#[test]
fn headless_renders_oreui_components_on_desktop_and_mobile() {
    for os in [Os::Windows, Os::Ios] {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(800.0), px(600.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<GallerySmokeApp>())
        };
        config.environment.os = os;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
    }
}

#[test]
fn tsx_registry_exports_nsh_oreui_ui_set_and_syncs_dts() {
    let full_dts = nsh_oreui::typescript_declarations();
    for expected in [
        "Accordion",
        "Avatar",
        "Badge",
        "Bubble",
        "Button",
        "CalloutBanner",
        "Carousel",
        "CarouselSlide",
        "CodeInput",
        "DescriptionList",
        "DetailedCard",
        "Dialog",
        "Drawer",
        "EmptyState",
        "FilterBar",
        "InputLegend",
        "Keycap",
        "ListItem",
        "Menu",
        "MenuItem",
        "Rating",
        "Select",
        "Skeleton",
        "Slider",
        "ProgressRing",
        "Spinner",
        "Stepper",
        "StatItem",
        "SegmentedControl",
        "SegmentedControlItem",
        "Table",
        "TableHeader",
        "TableRow",
        "TableCell",
        "TextFieldWithButton",
        "isDisabled",
        "isReadOnly",
        "clearable",
        "\"sm\" | \"md\" | \"lg\"",
    ] {
        assert!(
            full_dts.contains(expected),
            "Generated index.d.ts missing `{expected}`"
        );
    }

    // Keep `types/index.d.ts` automatically synchronized with the Rust SSOT registry.
    let dts_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("types/index.d.ts");
    if let Some(parent) = dts_path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let existing = std::fs::read_to_string(&dts_path).unwrap_or_default();
    if existing != full_dts {
        std::fs::write(&dts_path, &full_dts).unwrap();
    }
}
