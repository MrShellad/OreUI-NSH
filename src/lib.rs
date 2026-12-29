//! `nsh-oreui`: Minecraft Bedrock Ore UI design system for Native Shell (`nsh`).
//!
//! Single source of truth in Rust (`nshm`) for both Rust apps (`use nsh_oreui::*`)
//! and TSX apps (`import { Button } from "nsh-oreui"`), across Desktop, Mobile,
//! Web (HTML), GPUI, and Terminal (Cells).

pub mod components;
pub mod foundation;
pub mod theme;

use nsh_core::prelude::*;

pub use crate::{
    components::{
        accordion::{Accordion, AccordionElement, AccordionEvent, AccordionProps, accordion},
        avatar::{Avatar, AvatarElement, AvatarProps, AvatarStatus, avatar},
        badge::{Badge, BadgeElement, BadgeProps, BadgeTone, badge},
        bubble::{Bubble, BubbleElement, BubbleEvent, BubbleProps, bubble},
        button::{Button, ButtonElement, ButtonEvent, ButtonProps, button},
        callout_banner::{
            BannerTone, CalloutBanner, CalloutBannerElement, CalloutBannerEvent,
            CalloutBannerProps, callout_banner,
        },
        card::{Card, CardElement, CardProps, card},
        carousel::{
            Carousel, CarouselElement, CarouselEvent, CarouselProps, CarouselSlide,
            CarouselSlideElement, CarouselSlideProps, CarouselState, carousel, carousel_slide,
        },
        checkbox::{CheckState, Checkbox, CheckboxElement, CheckboxEvent, CheckboxProps, checkbox},
        code_input::{
            CodeInput, CodeInputElement, CodeInputEvent, CodeInputMode, CodeInputProps, code_input,
        },
        container::{Container, ContainerElement, ContainerProps, ContainerVariant, container},
        description_list::{
            DescriptionList, DescriptionListElement, DescriptionListProps, StatItem,
            StatItemElement, StatItemProps, description_list, stat_item,
        },
        detailed_card::{
            DetailedCard, DetailedCardElement, DetailedCardEvent, DetailedCardProps, detailed_card,
        },
        dialog::{
            Dialog, DialogElement, DialogEvent, DialogFooterLayout, DialogHeaderAlign, DialogProps,
            DialogRole, DialogSize, DialogState, dialog,
        },
        divider::{Divider, DividerElement, DividerOrientation, DividerProps, divider},
        drawer::{Drawer, DrawerElement, DrawerEvent, DrawerProps, DrawerSide, drawer},
        empty_state::{EmptyState, EmptyStateElement, EmptyStateProps, empty_state},
        filter_bar::{FilterBar, FilterBarElement, FilterBarEvent, FilterBarProps, filter_bar},
        icon_button::{
            IconButton, IconButtonElement, IconButtonEvent, IconButtonProps, icon_button,
        },
        input_legend::{
            InputLegend, InputLegendElement, InputLegendProps, Keycap, KeycapElement, KeycapProps,
            input_legend, keycap,
        },
        list_item::{ListItem, ListItemElement, ListItemEvent, ListItemProps, list_item},
        menu::{
            Menu, MenuElement, MenuEvent, MenuItem, MenuItemElement, MenuItemEvent, MenuItemProps,
            MenuProps, MenuState, menu, menu_item,
        },
        navigation::{
            Navigation, NavigationElement, NavigationPlacement, NavigationProps, navigation,
        },
        progress_bar::{
            ProgressBar, ProgressBarElement, ProgressBarProps, ProgressBarTone, progress_bar,
        },
        progress_ring::{ProgressRing, ProgressRingElement, ProgressRingProps, progress_ring},
        radio_group::{
            Radio, RadioElement, RadioEvent, RadioGroup, RadioGroupElement, RadioGroupEvent,
            RadioGroupProps, RadioGroupState, RadioProps, radio, radio_group,
        },
        range_slider::{
            RangeSlider, RangeSliderElement, RangeSliderEvent, RangeSliderProps, RangeSliderState,
            RangeThumb, range_slider,
        },
        rating::{Rating, RatingElement, RatingEvent, RatingProps, RatingState, rating},
        screen_header::{
            ScreenHeader, ScreenHeaderElement, ScreenHeaderEvent, ScreenHeaderProps, screen_header,
        },
        scroll_area::{
            ScrollArea, ScrollAreaElement, ScrollAreaEvent, ScrollAreaProps, scroll_area,
        },
        segmented_control::{
            SegmentedControl, SegmentedControlElement, SegmentedControlEvent, SegmentedControlItem,
            SegmentedControlItemElement, SegmentedControlItemEvent, SegmentedControlItemProps,
            SegmentedControlProps, SegmentedControlState, segmented_control,
            segmented_control_item,
        },
        select::{Select, SelectElement, SelectEvent, SelectProps, SelectState, select},
        side_menu::{
            SideMenu, SideMenuElement, SideMenuItem, SideMenuItemElement, SideMenuItemEvent,
            SideMenuItemProps, SideMenuProps, side_menu, side_menu_item,
        },
        skeleton::{Skeleton, SkeletonElement, SkeletonProps, SkeletonVariant, skeleton},
        slider::{Slider, SliderElement, SliderEvent, SliderProps, SliderState, slider},
        spinner::{Spinner, SpinnerElement, SpinnerProps, spinner},
        stepper::{Stepper, StepperElement, StepperEvent, StepperProps, StepperState, stepper},
        switch::{Switch, SwitchElement, SwitchEvent, SwitchProps, switch},
        table::{
            Table, TableAlign, TableCell, TableCellElement, TableCellProps, TableElement,
            TableHeader, TableHeaderElement, TableHeaderProps, TableProps, TableRow,
            TableRowElement, TableRowEvent, TableRowProps, TableState, table, table_cell,
            table_header, table_row,
        },
        tabs::{
            Tab, TabElement, TabEvent, TabProps, Tabs, TabsElement, TabsEvent, TabsOrientation,
            TabsProps, TabsState, tab, tabs,
        },
        tag::{Tag, TagElement, TagProps, TagTone, tag},
        text_area::{TextArea, TextAreaElement, TextAreaEvent, TextAreaProps, text_area},
        text_field::{TextField, TextFieldElement, TextFieldEvent, TextFieldProps, text_field},
        text_field_with_button::{
            TextFieldWithButton, TextFieldWithButtonElement, TextFieldWithButtonEvent,
            TextFieldWithButtonProps, text_field_with_button,
        },
        theme_provider::{ThemeProvider, ThemeProviderElement, ThemeProviderProps, theme_provider},
        toast::{Toast, ToastElement, ToastEvent, ToastProps, ToastTone, toast},
        toggle_group::{
            ToggleGroup, ToggleGroupElement, ToggleGroupEvent, ToggleGroupProps, ToggleGroupState,
            ToggleItem, ToggleItemElement, ToggleItemEvent, ToggleItemProps, ToggleSelectionMode,
            toggle_group, toggle_item,
        },
        tooltip::{Tooltip, TooltipElement, TooltipProps, tooltip},
    },
    foundation::{
        BevelState, BevelStyle, BoxBorder, ColorCapability, OreFocus, Size, TerminalColor,
        set_external_focus_visible,
    },
    theme::{
        ColorScheme, Contrast, Direction, HostSignals, OreTheme, OreVariant, default_theme_json,
        high_contrast_theme_json, provide_theme, theme,
    },
};

/// Generate exact TypeScript declarations (`.d.ts`) for `"nsh-oreui"` directly from the Rust SSOT registry.
pub fn typescript_declarations() -> String {
    format!(
        "// Generated from nsh-oreui Rust SSOT — do not edit manually.\nimport type {{ Align, CommonProps, JSX, Placement, ViewRef, ViewStyle }} from \"nsh\";\n\n{}",
        nsh_core::element::declarations(&registry(), &[])
    )
}

/// The `nsh-oreui` UI set: what TSX apps import from `"nsh-oreui"`.
#[native_module("nsh-oreui")]
fn native(registry: &mut Registry) {
    registry
        .register::<Accordion>()
        .register::<Avatar>()
        .register::<Badge>()
        .register::<Bubble>()
        .register::<Button>()
        .register::<CalloutBanner>()
        .register::<Card>()
        .register::<Carousel>()
        .register::<CarouselSlide>()
        .register::<Checkbox>()
        .register::<CodeInput>()
        .register::<Container>()
        .register::<DescriptionList>()
        .register::<DetailedCard>()
        .register::<Dialog>()
        .register::<Divider>()
        .register::<Drawer>()
        .register::<EmptyState>()
        .register::<FilterBar>()
        .register::<IconButton>()
        .register::<InputLegend>()
        .register::<Keycap>()
        .register::<ListItem>()
        .register::<Menu>()
        .register::<MenuItem>()
        .register::<Navigation>()
        .register::<ProgressBar>()
        .register::<ProgressRing>()
        .register::<Radio>()
        .register::<RadioGroup>()
        .register::<RangeSlider>()
        .register::<Rating>()
        .register::<ScreenHeader>()
        .register::<ScrollArea>()
        .register::<SegmentedControl>()
        .register::<SegmentedControlItem>()
        .register::<Select>()
        .register::<SideMenu>()
        .register::<SideMenuItem>()
        .register::<Skeleton>()
        .register::<Slider>()
        .register::<Spinner>()
        .register::<Stepper>()
        .register::<StatItem>()
        .register::<Switch>()
        .register::<Table>()
        .register::<TableHeader>()
        .register::<TableRow>()
        .register::<TableCell>()
        .register::<Tab>()
        .register::<Tabs>()
        .register::<Tag>()
        .register::<TextArea>()
        .register::<TextField>()
        .register::<TextFieldWithButton>()
        .register::<ThemeProvider>()
        .register::<Toast>()
        .register::<ToggleGroup>()
        .register::<ToggleItem>()
        .register::<Tooltip>()
        .module::<OreFocus>();
}
