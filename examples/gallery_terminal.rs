//! Interactive Terminal (Cells) Gallery for `nsh-oreui`.
//!
//! Run directly with:
//! ```bash
//! cargo run --example gallery_terminal
//! cargo run --example gallery_terminal -- --light --high-contrast
//! cargo run --example gallery_terminal -- --ansi16 --reduced-motion
//! ```

use nsh_oreui::{
    components::{
        accordion::terminal_accordion_snapshot,
        button::terminal_button_snapshot,
        card::terminal_card_snapshot,
        checkbox::{CheckState, terminal_checkbox_snapshot},
        container::terminal_container_snapshot,
        dialog::terminal_dialog_snapshot,
        divider::{DividerOrientation, terminal_divider_snapshot},
        icon_button::terminal_icon_button_snapshot,
        menu::terminal_menu_snapshot,
        navigation::terminal_navigation_snapshot,
        progress_bar::terminal_progress_bar_snapshot,
        progress_ring::terminal_progress_ring_snapshot,
        radio_group::terminal_radio_group_snapshot,
        scroll_area::terminal_scrollbar_column,
        select::{SelectState, terminal_select_snapshot},
        slider::{SliderState, terminal_slider_snapshot},
        spinner::terminal_spinner_snapshot,
        switch::terminal_switch_snapshot,
        table::terminal_table_snapshot,
        tabs::terminal_tabs_snapshot,
        tag::terminal_tag_snapshot,
        text_area::terminal_text_area_snapshot,
        text_field::terminal_text_field_snapshot,
        toast::{ToastTone, terminal_toast_snapshot},
        toggle_group::terminal_toggle_group_snapshot,
        tooltip::terminal_tooltip_status_bar,
    },
    foundation::{ColorCapability, TerminalColor, degrade_color, ensure_readable_fg},
    theme::{ColorScheme, Contrast, HostSignals, OreTheme},
};

fn ansi_fg(c: TerminalColor) -> String {
    match c {
        TerminalColor::Rgb(r, g, b) => format!("\x1b[38;2;{r};{g};{b}m"),
        TerminalColor::Ansi256(n) => format!("\x1b[38;5;{n}m"),
        TerminalColor::Ansi16(n) => {
            if n < 8 {
                format!("\x1b[{}m", 30 + n)
            } else {
                format!("\x1b[{}m", 90 + (n - 8))
            }
        }
    }
}

fn ansi_bg(c: TerminalColor) -> String {
    match c {
        TerminalColor::Rgb(r, g, b) => format!("\x1b[48;2;{r};{g};{b}m"),
        TerminalColor::Ansi256(n) => format!("\x1b[48;5;{n}m"),
        TerminalColor::Ansi16(n) => {
            if n < 8 {
                format!("\x1b[{}m", 40 + n)
            } else {
                format!("\x1b[{}m", 100 + (n - 8))
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let signals = HostSignals {
        color_scheme: if args.iter().any(|a| a == "--light") {
            ColorScheme::Light
        } else {
            ColorScheme::Dark
        },
        contrast: if args.iter().any(|a| a == "--high-contrast") {
            Contrast::High
        } else {
            Contrast::Normal
        },
        reduced_motion: args.iter().any(|a| a == "--reduced-motion"),
        ..HostSignals::default()
    };
    let cap = if args.iter().any(|a| a == "--ansi16") {
        ColorCapability::Ansi16
    } else if args.iter().any(|a| a == "--ansi256") {
        ColorCapability::Ansi256
    } else {
        ColorCapability::TrueColor
    };

    let theme = OreTheme::resolve(signals, None, None);
    let primary_bg = ansi_bg(degrade_color(theme.semantic.primary.bg, cap));
    let primary_fg = ansi_fg(ensure_readable_fg(
        theme.semantic.primary.fg,
        theme.semantic.primary.bg,
        cap,
    ));
    let danger_bg = ansi_bg(degrade_color(theme.semantic.destructive.bg, cap));
    let danger_fg = ansi_fg(ensure_readable_fg(
        theme.semantic.destructive.fg,
        theme.semantic.destructive.bg,
        cap,
    ));
    let reset = "\x1b[0m";

    println!(
        "{primary_bg}{primary_fg}  OreUI-NSH Terminal (Cells) Gallery — {:?} / {:?} / {:?}  {reset}\n",
        signals.color_scheme, signals.contrast, cap
    );

    println!(
        "Navigation : {}",
        terminal_navigation_snapshot(&["Play", "Realms", "Settings"], 0)
    );
    println!(
        "Tabs       : {}",
        terminal_tabs_snapshot(&["Actions", "Forms", "Overlays", "Feedback"], "Actions")
    );
    println!(
        "{}\n",
        terminal_divider_snapshot(DividerOrientation::Horizontal, 62)
    );

    println!(
        "Buttons    : {primary_bg}{primary_fg}{}{reset}  {}  {danger_bg}{danger_fg}{}{reset}  {}",
        terminal_button_snapshot("Play World", true, false),
        terminal_button_snapshot("Settings", false, false),
        terminal_button_snapshot("Delete", false, false),
        terminal_button_snapshot("Disabled", false, true),
    );
    println!(
        "IconButton : {}   Tags: {} {} {}",
        terminal_icon_button_snapshot("⚙", false, false),
        terminal_tag_snapshot("PRIMARY"),
        terminal_tag_snapshot("REALMS"),
        terminal_tag_snapshot("nsh 0.10"),
    );
    println!(
        "ToggleGroup: {}\n",
        terminal_toggle_group_snapshot(&["Survival", "Creative", "Adventure"], &["Survival"])
    );

    println!(
        "TextField  : {}",
        terminal_text_field_snapshot("Bedrock", "World Name", true, 16)
    );
    println!(
        "Checkbox   : {}   {}",
        terminal_checkbox_snapshot(CheckState::Checked, "Auto-save"),
        terminal_checkbox_snapshot(CheckState::Indeterminate, "Partial")
    );
    println!(
        "Switch     : {}   {}",
        terminal_switch_snapshot(true, "Multiplayer"),
        terminal_switch_snapshot(false, "Cheats")
    );
    let slider = SliderState::new(4.0, 32.0, 2.0, 16.0);
    println!(
        "Slider     : {} (16 chunks)",
        terminal_slider_snapshot(&slider, 14)
    );
    println!(
        "RadioGroup :\n{}",
        terminal_radio_group_snapshot(&["Peaceful", "Normal", "Hard"], Some("Normal"))
    );
    println!(
        "TextArea   :\n{}\n",
        terminal_text_area_snapshot("Seed: 8675309\nMode: Survival", 28)
    );

    println!(
        "Container  :\n{}",
        terminal_container_snapshot(Some("Container"), &["OreUI 2px Pixel Grid"], 28, 8.0)
    );
    println!(
        "Card       :\n{}",
        terminal_card_snapshot(Some("World Card"), &["Chunks: 1024"], Some("[ Play ]"), 28)
    );
    println!(
        "ScrollArea : {}\n",
        terminal_scrollbar_column(5, 0.25)
            .into_iter()
            .collect::<String>()
    );

    println!(
        "Dialog     :\n{}",
        terminal_dialog_snapshot(
            "Delete World?",
            &["Cannot be undone.", "[Delete]  [Cancel]"],
            28
        )
    );
    println!(
        "Menu       :\n{}",
        terminal_menu_snapshot(&["Duplicate", "Export", "Delete"], 0, 20)
    );
    let mut sel = SelectState::new(
        vec!["Overworld".into(), "Nether".into(), "The End".into()],
        Some("Overworld".into()),
    );
    sel.highlighted = 1;
    println!("Select     :\n{}", terminal_select_snapshot(&sel, 20));
    println!(
        "Accordion  :\n{}",
        terminal_accordion_snapshot("Video Settings", true, "Fancy Graphics: ON")
    );
    println!(
        "Table      :\n{}\n",
        terminal_table_snapshot(
            &["Server", "Players", "Ping"],
            &[&["Local", "1/8", "4ms"], &["Realms", "5/10", "32ms"]]
        )
    );

    println!(
        "ProgressBar : {}",
        terminal_progress_bar_snapshot(72.0, 100.0, 16)
    );
    println!(
        "ProgressRing: {}",
        terminal_progress_ring_snapshot(68.0, 100.0)
    );
    println!(
        "Spinner     : {}",
        terminal_spinner_snapshot(0, signals.reduced_motion)
    );
    println!(
        "Toast       :\n{}",
        terminal_toast_snapshot(ToastTone::Success, "World saved successfully", 28)
    );
    println!(
        "Tooltip     : {}",
        terminal_tooltip_status_bar("Use --light, --high-contrast, --ansi16, --reduced-motion")
    );
}
