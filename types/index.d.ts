// Generated from nsh-oreui Rust SSOT — do not edit manually.
import type { Align, CommonProps, JSX, Placement, ViewRef, ViewStyle } from "nsh";

/** How an overlay lines up with its anchor along the side it is on (`align`), as `gpui-base`'s `Align`: `start` and `end` follow the layout direction above or below the anchor. */
export type Align = "start" | "center" | "end";

/** Presence status indicator shown in the bottom-right corner of `Avatar`. */
export type AvatarStatus = "none" | "online" | "away" | "party" | "offline";

/** Semantic color tone for `Badge`. */
export type BadgeTone = "danger" | "primary" | "info" | "warning" | "realms" | "neutral";

/** Semantic tone of a `CalloutBanner`. */
export type BannerTone = "neutral" | "info" | "success" | "warning" | "danger";

/** Allowed character mode for `CodeInput`. */
export type CodeInputMode = "numeric" | "alphanumeric";

/** Surface elevation variant for `Container`. */
export type ContainerVariant = "surface" | "raised" | "sunken" | "deep";

/** Footer button arrangement for `Dialog`. */
export type DialogFooterLayout = "stacked" | "inline";

/** Orientation of `Divider`. */
export type DividerOrientation = "horizontal" | "vertical";

/** Edge from which `Drawer` slides in. */
export type DrawerSide = "right" | "left" | "bottom";

/** Placement mode for `Navigation`. */
export type NavigationPlacement = "auto" | "top" | "bottom";

/** Visual button / action variant mapping to OreUI's accent ramps. */
export type OreVariant = "hero" | "primary" | "secondary" | "neutral" | "danger" | "ghost" | "legends" | "dungeons" | "gold" | "realms";

/** The side of the anchor an overlay goes on (`placement`), as `gpui-base`'s `Placement`. */
export type Placement = "top" | "bottom" | "left" | "right";

/** Standard semantic size enum (`'sm' | 'md' | 'lg'` in TSX). */
export type Size = "sm" | "md" | "lg";

/** Shape preset for `Skeleton`. */
export type SkeletonVariant = "rect" | "text" | "avatar";

/** Horizontal cell content alignment in `TableCell`. */
export type TableAlign = "start" | "center" | "end";

/** Semantic tone for `Tag`. */
export type TagTone = "neutral" | "primary" | "success" | "info" | "warning" | "danger" | "realms";

/** Semantic status tone for `Toast`. */
export type ToastTone = "info" | "success" | "warning" | "danger";

/** Selection mode for `ToggleGroup`. */
export type ToggleSelectionMode = "single" | "multiple";

export interface AccordionProps extends ComponentHostProps {
  /** Section heading text. */
  title: string;
  /** Optional muted item count displayed as `(count)` (e.g. `"1"` or `"100+"`). */
  count?: string | null;
  /** Controlled expanded state. */
  expanded?: boolean | null;
  /** Uncontrolled initial expanded state. */
  defaultExpanded?: boolean;
  /** Disables expanding / collapsing. */
  isDisabled?: boolean;
  /** Collapsible panel content. */
  children?: JSX.Element;
  /** Emitted when expanded state toggles. */
  onExpandedChange?: (event: { expanded: boolean }) => void;
}

/** OreUI collapsible accordion item. */
export declare const Accordion: ((props: AccordionProps) => JSX.Element);

export interface AvatarProps extends ComponentHostProps {
  /** Player / entity name (used to derive initials fallback & accessibility label). */
  name?: string;
  /** Explicit initials override (e.g. `"ST"` for Steve). */
  initials?: string | null;
  /** Avatar dimension preset (`sm` = 32pt, `md` = 44pt, `lg` = 56pt). */
  size?: Size;
  /** Presence status badge (`none` | `online` | `away` | `party` | `offline`). */
  status?: AvatarStatus;
  /** Optional custom avatar visual (e.g. pixel portrait or image element). */
  children?: JSX.Element;
}

/** Official Bedrock 1.27 sharp-cornered pixel avatar with optional presence badge. */
export declare const Avatar: ((props: AvatarProps) => JSX.Element);

export interface BadgeProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional numeric count (`0` hidden unless `show_zero` is `true`; values `> max_count` render as `"{max_count}+"`). */
  count?: number | null;
  /** Upper cap before formatting with `+` suffix (default `99`). */
  maxCount?: number;
  /** Renders a compact square notification dot (`5u × 5u` = `10 × 10pt`) instead of text/count. */
  dot?: boolean;
  /** Optional short text override (e.g. `"NEW"`, `"!"`); takes precedence over `count`. */
  label?: string | null;
  /** Whether to display `"0"` when `count` is `Some(0)` (default `false`). */
  showZero?: boolean;
  /** Semantic color tone (default `Danger`). */
  tone?: BadgeTone;
  /** Draws crisp `2px` `#1E1E1F` pixel border around the badge (default `true`). */
  bordered?: boolean;
  /** Optional accessibility label override. */
  accessibilityLabel?: string | null;
  /** Optional anchored target element (e.g. `Avatar`, `IconButton`). When omitted, renders standalone. */
  children?: JSX.Element;
}

/** OreUI pixel numeric & dot notification badge (standalone or anchored overlay). */
export declare const Badge: ((props: BadgeProps) => JSX.Element);

export interface BubbleProps extends ComponentHostProps {
  /** Controlled open state (`None` = uncontrolled). */
  open?: boolean | null;
  /** Initial open state when uncontrolled. */
  defaultOpen?: boolean;
  /** Preferred anchor placement relative to trigger (default `Bottom`). */
  placement?: Placement;
  /** Alignment along the placement edge (default `Center`). */
  align?: Align;
  /** Optional header title rendered at the top of the bubble. */
  title?: string | null;
  /** Maximum bubble width in points (scaled by `ui_scale`, default `320.0`). */
  maxWidth?: number;
  /** Whether pressing `Esc` closes the bubble (default `true`). */
  closeOnEscape?: boolean;
  /** Whether clicking outside closes the bubble (default `true`). */
  closeOnOutsideClick?: boolean;
  /** Trigger element that toggles and anchors the bubble. */
  trigger?: JSX.Element;
  /** Optional footer action slot inside the bubble (e.g. `"知道了"` `Button`). */
  footer?: JSX.Element;
  /** Rich popover body content (lazily created per opening). */
  children?: JSX.Element;
  /** Emitted when open state changes. */
  onOpenChange?: (event: { open: boolean }) => void;
  /** Emitted when the bubble finishes closing. */
  onClose?: () => void;
}

/** Official Bedrock 1.27 rich anchored popover (`bubbleBase` / `bubbleAction`). */
export declare const Bubble: ((props: BubbleProps) => JSX.Element);

export interface ButtonProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Visual OreUI accent variant (`hero` | `primary` | `secondary` | `neutral` | `danger` | `ghost` | `legends` | `dungeons` | `gold` | `realms`). */
  variant?: OreVariant;
  /** Control size (`sm` | `md` | `lg`). */
  size?: Size;
  /** Disables presses and applies OreUI flat disabled styling. */
  isDisabled?: boolean;
  /** Busy / loading state (refuses presses while true and signals `busy` to screen readers). */
  isLoading?: boolean;
  /** Selected / toggled state (signals `selected` to screen readers). */
  isSelected?: boolean;
  /** Optional minimum button width in points (scaled by `ui_scale`) to keep width identical across dynamic label/state changes (e.g. `"加入 Realm"` <-> `"正在连接..."`). */
  minWidth?: number | null;
  /** Renders flat OreUI pressable without bottom 4px 3D lip (`pressable_*` vs `pressable_elevated_*`). */
  flat?: boolean;
  /** Optional leading slot (e.g. icon). */
  prefix?: JSX.Element;
  /** Optional trailing slot (e.g. shortcut badge or icon). */
  suffix?: JSX.Element;
  /** Explicit accessibility label (useful when children are non-text). */
  accessibilityLabel?: string | null;
  /** Button label / content. */
  children?: JSX.Element;
  /** Emitted when activated via pointer click or keyboard `Enter`/`Space`. */
  onPress?: () => void;
}

/** OreUI 3D beveled interactive button with full 5-state (`Normal / Hovered / Focused / Pressed / Disabled`) loop. */
export declare const Button: ((props: ButtonProps) => JSX.Element);

export interface CalloutBannerProps extends ComponentHostProps {
  /** Banner tone (`neutral` | `info` | `success` | `warning` | `danger`). */
  tone?: BannerTone;
  /** Banner heading text. */
  title: string;
  /** Optional supporting description text. */
  description?: string | null;
  /** Whether the banner is visible. */
  open?: boolean;
  /** Whether a separated clear/dismiss button (`✕`) is rendered on the right. */
  dismissible?: boolean;
  /** Optional trailing inline action slot (e.g., `Button`). */
  action?: JSX.Element;
  /** Emitted when the user presses the dismiss button. */
  onDismiss?: () => void;
}

/** Official Bedrock 1.27 inline `CalloutBanner` with pixel drop shadow and separated clear button. */
export declare const CalloutBanner: ((props: CalloutBannerProps) => JSX.Element);

export interface CardProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional card title string (reactive). */
  title?: string | null;
  /** Optional custom header slot. */
  header?: JSX.Element;
  /** Optional custom footer slot. */
  footer?: JSX.Element;
  /** Accessibility label for the card region. */
  accessibilityLabel?: string | null;
  /** Main card body content. */
  children?: JSX.Element;
}

/** Structured OreUI card panel with header, body, and footer slots. */
export declare const Card: ((props: CardProps) => JSX.Element);

export interface CarouselProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Total number of `CarouselSlide` items (default `1`). */
  slideCount?: number;
  /** Controlled zero-based active slide index. */
  activeIndex?: number | null;
  /** Uncontrolled initial zero-based slide index (default `0`). */
  defaultIndex?: number;
  /** Wraps from last slide to first and vice versa (default `true`). */
  loopSlides?: boolean;
  /** Shows left/right 3D beveled navigation buttons (default `true`). */
  showArrows?: boolean;
  /** Shows bottom clickable pixel-block pagination indicators (default `true`). */
  showIndicators?: boolean;
  /** Optional fixed viewport height in points (scaled by `ui_scale`, enforces Zero Layout Shift). */
  height?: number | null;
  /** Disables all carousel navigation controls. */
  isDisabled?: boolean;
  /** Accessibility label for the carousel region. */
  accessibilityLabel?: string | null;
  /** `CarouselSlide` children. */
  children?: JSX.Element;
  /** Emitted when the active slide index changes. */
  onChange?: (event: { index: number }) => void;
}

/** Minecraft Bedrock Marketplace-style 3D beveled carousel with keyboard & pagination support. */
export declare const Carousel: ((props: CarouselProps) => JSX.Element);

export interface CarouselSlideProps extends ComponentHostProps {
  /** Zero-based slide index matched against parent `Carousel`'s `active_index`. */
  index: number;
  /** Optional featured banner title. */
  title?: string | null;
  /** Optional subtitle / promotional description. */
  subtitle?: string | null;
  /** Optional top-left pill badge label (e.g. `"精选"`, `"Realms"`, `"新品"`). */
  badge?: string | null;
  /** Accent band tone for the slide header bar (default `Primary`). */
  tone?: OreVariant;
  /** Optional action slot (e.g. `<Button>` CTA) placed at the bottom-right. */
  action?: JSX.Element;
  /** Custom body content inside the slide. */
  children?: JSX.Element;
}

/** Individual slide panel inside `Carousel`. Stays mounted once and toggles visibility reactively. */
export declare const CarouselSlide: ((props: CarouselSlideProps) => JSX.Element);

export interface CheckboxProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled checked state. */
  checked?: boolean | null;
  /** Uncontrolled initial checked state. */
  defaultChecked?: boolean;
  /** Indeterminate / mixed state (overrides visual checkmark). */
  indeterminate?: boolean;
  /** Disables user interaction. */
  isDisabled?: boolean;
  /** Marks checkbox as invalid. */
  isInvalid?: boolean;
  /** Accessible label when no text children are provided. */
  accessibilityLabel?: string | null;
  /** Optional label content next to the checkbox box. */
  children?: JSX.Element;
  /** Emitted with the new checked boolean when toggled. */
  onChange?: (event: { checked: boolean }) => void;
}

/** OreUI pixel checkbox component with full 5-state directional bevel and `ui_scale`. */
export declare const Checkbox: ((props: CheckboxProps) => JSX.Element);

export interface CodeInputProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Number of code cells (default `6`). */
  length?: number;
  /** Number of visual groups (e.g. `2` splits 6 cells into `3 + 3`; default `1`). */
  groups?: number;
  /** Input character filter (`numeric` | `alphanumeric`). */
  mode?: CodeInputMode;
  /** Controlled code value. */
  value?: string | null;
  /** Uncontrolled initial code value. */
  defaultValue?: string | null;
  /** Masks entered characters with bullets (`•`). */
  masked?: boolean;
  /** Optional label displayed above the cells. */
  label?: string | null;
  /** Optional helper description displayed below the cells. */
  description?: string | null;
  /** Marks the input invalid (red border + error message). */
  isInvalid?: boolean;
  /** Error message displayed when `is_invalid` is true. */
  errorMessage?: string | null;
  /** Disables editing and applies Bedrock 1.27 disabled styling. */
  isDisabled?: boolean;
  /** Accessible label override (defaults to `label`). */
  accessibilityLabel?: string | null;
  /** Emitted when the code string changes. */
  onChange?: (event: { value: string }) => void;
  /** Emitted when all `length` cells are filled. */
  onComplete?: (event: { value: string }) => void;
}

/** Official Bedrock 1.27 segmented `CodeInput` (Realms invite codes / OTP verification). */
export declare const CodeInput: ((props: CodeInputProps) => JSX.Element);

export interface ContainerProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Surface elevation variant (reactive). */
  variant?: ContainerVariant;
  /** Optional inner padding in points (scaled by `ui_scale`; defaults to semantic surface padding). */
  padding?: number | null;
  /** Whether to show the OreUI pixel border (reactive). */
  bordered?: boolean;
  /** Accessibility label for landmark / region identification. */
  accessibilityLabel?: string | null;
  /** Container content. */
  children?: JSX.Element;
}

/** OreUI beveled surface container with reactive elevation and `ui_scale` padding. */
export declare const Container: ((props: ContainerProps) => JSX.Element);

export interface DescriptionListProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional heading displayed at the top of the description list. */
  title?: string | null;
  /** Renders an outer OreUI framed container around the rows (default `true`). */
  bordered?: boolean;
  /** Accessibility label override. */
  accessibilityLabel?: string | null;
  /** `StatItem` children. */
  children?: JSX.Element;
}

/** Official Bedrock 1.27 `DescriptionList` container for `StatItem` rows. */
export declare const DescriptionList: ((props: DescriptionListProps) => JSX.Element);

export interface DetailedCardProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Card heading title. */
  title: string;
  /** Optional secondary subtitle (e.g., author, mode, date). */
  subtitle?: string | null;
  /** Optional body description line. */
  description?: string | null;
  /** Whether this card is currently selected. */
  isSelected?: boolean;
  /** Disables card activation. */
  isDisabled?: boolean;
  /** Optional cover media slot rendered at top of card. */
  media?: JSX.Element;
  /** Optional top-right overlay badge slot over media (e.g. `Tag`). */
  badge?: JSX.Element;
  /** Optional footer action slot (`detailedCardAdditionalAction`). */
  footer?: JSX.Element;
  /** Accessible label override (defaults to `title`). */
  accessibilityLabel?: string | null;
  /** Extra body content inside the card. */
  children?: JSX.Element;
  /** Emitted when the card is activated via pointer or keyboard. */
  onPress?: () => void;
}

/** Official Bedrock 1.27 interactive media card (`detailedCard`). */
export declare const DetailedCard: ((props: DetailedCardProps) => JSX.Element);

export interface DialogProps extends ComponentHostProps {
  /** Whether the dialog is currently open (controlled). */
  open?: boolean | null;
  /** Initial open state when uncontrolled. */
  defaultOpen?: boolean;
  /** Dialog heading title. */
  title?: string | null;
  /** Footer layout (`stacked` = 1 full-width button per row for gamepad navigation [default], `inline` = horizontal row). */
  footerLayout?: DialogFooterLayout;
  /** Optional footer action slot (e.g. Confirm / Cancel buttons). */
  footer?: JSX.Element;
  /** Whether pressing `Esc` (or Android back) closes the dialog. */
  closeOnEscape?: boolean;
  /** Whether clicking the scrim backdrop closes the dialog. */
  closeOnBackdropPress?: boolean;
  /** Maximum dialog panel width in points (scaled by `ui_scale`). */
  maxWidth?: number;
  /** Dialog body content (created lazily on each opening so repeated open/close never fails). */
  children?: JSX.Element;
  /** Emitted when open state changes (`Esc`, scrim tap, close button). */
  onOpenChange?: (event: { open: boolean }) => void;
}

/** OreUI semantic modal dialog with native Focus Trap, `Esc` & scrim dismiss, and `ui_scale`. */
export declare const Dialog: ((props: DialogProps) => JSX.Element);

export interface DividerProps extends ComponentHostProps {
  /** Line orientation (`horizontal` | `vertical`). */
  orientation?: DividerOrientation;
}

/** OreUI pixel divider line. */
export declare const Divider: ((props: DividerProps) => JSX.Element);

export interface DrawerProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled open state (`None` = uncontrolled). */
  open?: boolean | null;
  /** Uncontrolled initial open state. */
  defaultOpen?: boolean;
  /** Edge where the drawer docks (`right` | `left` | `bottom`). */
  side?: DrawerSide;
  /** Drawer header title. */
  title?: string | null;
  /** Optional drawer width in points (for `left` / `right` drawers; default `380.0`, scaled by `ui_scale`). */
  width?: number;
  /** Whether pressing `Esc` closes the drawer. */
  closeOnEscape?: boolean;
  /** Whether clicking the dimmed backdrop closes the drawer. */
  closeOnOutsideClick?: boolean;
  /** Optional footer action slot. */
  footer?: JSX.Element;
  /** Accessible label override (defaults to `title`). */
  accessibilityLabel?: string | null;
  /** Drawer body content (lazily instantiated per opening so repeated toggles never fail). */
  children?: JSX.Element;
  /** Emitted when the drawer requests an open state change. */
  onOpenChange?: (event: { open: boolean }) => void;
}

/** Official Bedrock 1.27 modal slide-over `Drawer` with native Focus Trap and scrim backdrop. */
export declare const Drawer: ((props: DrawerProps) => JSX.Element);

export interface EmptyStateProps extends ComponentHostProps {
  /** Primary empty-state heading (e.g. `"未找到匹配的世界"`). */
  title: string;
  /** Optional supporting description explaining how to populate or reset. */
  description?: string | null;
  /** Optional leading icon / illustration slot (falls back to a procedural pixel emblem). */
  icon?: JSX.Element;
  /** Optional primary action slot (e.g. `"重置筛选"` or `"创建新世界"` `Button`). */
  action?: JSX.Element;
  /** Uses tighter vertical padding suitable for inline panels / accordions. */
  compact?: boolean;
  /** Draws a recessed pixel border and background container (default `true`). */
  bordered?: boolean;
  /** Optional extra content rendered below `description`. */
  children?: JSX.Element;
}

/** Official Bedrock 1.27 standardized `EmptyState` placeholder panel. */
export declare const EmptyState: ((props: EmptyStateProps) => JSX.Element);

export interface FilterBarProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled search query value. */
  value?: string | null;
  /** Uncontrolled initial query value. */
  defaultValue?: string;
  /** Placeholder text inside the search field. */
  placeholder?: string | null;
  /** Number of active filters (renders a compact green pixel count pill when `> 0`). */
  activeFilterCount?: number;
  /** Optional result summary label (e.g. `"3 个结果"`). */
  resultCount?: string | null;
  /** Disables the search input. */
  isDisabled?: boolean;
  /** Optional trailing controls slot (e.g. Sort/Filter `Button` or `Select`). */
  trailing?: JSX.Element;
  /** Accessible label for the search field. */
  accessibilityLabel?: string | null;
  /** Emitted whenever the search query changes. */
  onChange?: (event: { value: string }) => void;
  /** Emitted when the user submits the search query (`Enter`). */
  onSubmit?: (event: { value: string }) => void;
  /** Emitted when the clear button (`✕`) is pressed. */
  onClear?: () => void;
}

/** Official Bedrock 1.27 `FilterBar` combining search input, clear button, active filter badge, and trailing actions. */
export declare const FilterBar: ((props: FilterBarProps) => JSX.Element);

export interface IconButtonProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Mandatory accessible name announced by VoiceOver / TalkBack / UIA / ARIA. */
  accessibilityLabel: string;
  /** Visual OreUI accent variant. */
  variant?: OreVariant;
  /** Control size (`sm` | `md` | `lg`). */
  size?: Size;
  /** Disables presses. */
  isDisabled?: boolean;
  /** Busy / loading state. */
  isLoading?: boolean;
  /** Selected / pressed toggle state. */
  isSelected?: boolean;
  /** Icon content. */
  children?: JSX.Element;
  /** Emitted when activated via pointer or keyboard. */
  onPress?: () => void;
}

/** Square OreUI icon button with mandatory accessibility label. */
export declare const IconButton: ((props: IconButtonProps) => JSX.Element);

export interface InputLegendProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Accessible label for the shortcut bar. */
  accessibilityLabel?: string | null;
  /** `Keycap` items (with optional `hint` text) displayed across the legend bar. */
  children?: JSX.Element;
}

/** Official Bedrock 1.27 bottom shortcut legend bar (`inputLegend`). */
export declare const InputLegend: ((props: InputLegendProps) => JSX.Element);

export interface KeycapProps extends ComponentHostProps {
  /** Key label text (e.g. `"Esc"`, `"Enter"`, `"Tab"`, `"A"`). */
  label: string;
  /** Optional action hint rendered immediately to the right of the keycap (`8pt` gap). */
  hint?: string | null;
}

/** Official Bedrock 1.27 3D beveled keyboard/gamepad keycap badge (`buttonIconKeyboard`). */
export declare const Keycap: ((props: KeycapProps) => JSX.Element);

export interface ListItemProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Primary row title. */
  title: string;
  /** Optional secondary subtitle or metadata line. */
  description?: string | null;
  /** Marks the row as currently selected / active. */
  isSelected?: boolean;
  /** Disables pointer and keyboard interaction. */
  isDisabled?: boolean;
  /** Optional leading slot (e.g. `Avatar`, pack icon, world thumbnail). */
  leading?: JSX.Element;
  /** Optional inline trailing slot inside the main row (e.g. `Tag`, chevron, status text). */
  trailing?: JSX.Element;
  /** Optional separated right-hand action slot (`listItemAdditionalAction`, e.g. Activate/Settings button). */
  additionalAction?: JSX.Element;
  /** Accessible label override (defaults to `title`). */
  accessibilityLabel?: string | null;
  /** Optional extra body content rendered below `description`. */
  children?: JSX.Element;
  /** Emitted when the main row action is activated. */
  onPress?: () => void;
}

/** Official Bedrock 1.27 `listItem` interactive row with separated optional `additional_action`. */
export declare const ListItem: ((props: ListItemProps) => JSX.Element);

export interface MenuProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled open state. */
  open?: boolean | null;
  /** Uncontrolled initial open state. */
  defaultOpen?: boolean;
  /** Whether pressing `Esc` closes the menu. */
  closeOnEscape?: boolean;
  /** Whether clicking outside closes the menu. */
  closeOnPressOutside?: boolean;
  /** Trigger slot that opens the menu. */
  trigger?: JSX.Element;
  /** Accessible label for the menu list. */
  accessibilityLabel?: string | null;
  /** Menu items (lazily instantiated on open so repeated toggles never fail). */
  children?: JSX.Element;
  /** Emitted when open state changes. */
  onOpenChange?: (event: { open: boolean }) => void;
}

/** OreUI semantic cross-platform Menu (Desktop anchored Popover / Mobile Bottom Sheet). */
export declare const Menu: ((props: MenuProps) => JSX.Element);

export interface MenuItemProps extends ComponentHostProps {
  /** Item identifier emitted on selection. */
  value: string;
  /** Disables this item. */
  isDisabled?: boolean;
  /** Explicit active/checked override (auto-derived when inside `crate::Select`). */
  isActive?: boolean | null;
  /** Item content. */
  children?: JSX.Element;
  /** Emitted when activated via click or `Enter`/`Space`. */
  onSelect?: (event: { value: string }) => void;
}

/** Individual OreUI dropdown/menu item matching `katorlys/OreUI` `dropdown.css` & `preview.html`: - Full-width `#313233` (`GRAY_80`) dark row (`min-height: 36px`, `padding: 6px 14px`) - Unchanged `#313233` fill on hover/focus with a crisp `2px` `#6d6e6f` outline border - 7-block pixel-art checkmark (`✓`) shown exclusively on the active/selected item */
export declare const MenuItem: ((props: MenuItemProps) => JSX.Element);

export interface NavigationProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Page / section title shown in the navigation bar (reactive). */
  title?: string | null;
  /** Bar placement (`auto` | `top` | `bottom`). */
  placement?: NavigationPlacement;
  /** Optional leading slot (e.g. Back button or Menu toggle). */
  leading?: JSX.Element;
  /** Optional trailing action slot. */
  trailing?: JSX.Element;
  /** Accessible label for the navigation landmark. */
  accessibilityLabel?: string | null;
  /** Navigation items. */
  children?: JSX.Element;
}

/** OreUI semantic cross-platform navigation bar. */
export declare const Navigation: ((props: NavigationProps) => JSX.Element);

export interface ProgressBarProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Current progress value (reactive). */
  value?: number;
  /** Maximum value (default `100.0`, reactive). */
  max?: number;
  /** Optional label displayed above the progress bar. */
  label?: string | null;
  /** Whether to display the centered numeric percentage below the bar (default `true`). */
  showPercentage?: boolean;
  /** Accessible label describing the operation in progress. */
  accessibilityLabel?: string | null;
}

/** OreUI pixel progress bar with reactive `value`/`max` and RTL support. */
export declare const ProgressBar: ((props: ProgressBarProps) => JSX.Element);

export interface ProgressRingProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Current progress value (reactive). */
  value?: number;
  /** Maximum progress value (reactive). */
  max?: number;
  /** Ring diameter in points (scaled by `ui_scale`). */
  size?: number;
  /** Optional custom Terminal fallback slot (Tier 2 contract). */
  terminalFallback?: JSX.Element;
  /** Accessible label describing progress. */
  accessibilityLabel?: string | null;
}

/** Tier 2 OreUI 12-segment pixel circular progress indicator with reactive `value`/`max` and `ui_scale`. */
export declare const ProgressRing: ((props: ProgressRingProps) => JSX.Element);

export interface RadioProps extends ComponentHostProps {
  /** Option value represented by this radio button. */
  value: string;
  /** Accent variant when checked (`Primary` green / `Realms` purple / `Neutral` gray). */
  variant?: OreVariant;
  /** Optional secondary description rendered below the option label (`captionShort`). */
  description?: string | null;
  /** Optional explicit selected state (auto-derived from `RadioGroup` context when omitted). */
  isSelected?: boolean | null;
  /** Disables this specific radio option. */
  isDisabled?: boolean;
  /** Label content. */
  children?: JSX.Element;
  /** Emitted when this radio option is selected. */
  onSelect?: (event: { value: string }) => void;
}

/** Individual OreUI 45° diamond radio option with full 5-state reactive feedback and `ui_scale`. */
export declare const Radio: ((props: RadioProps) => JSX.Element);

export interface RadioGroupProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled selected value. */
  value?: string | null;
  /** Uncontrolled default selected value. */
  defaultValue?: string | null;
  /** Disables all radio items. */
  isDisabled?: boolean;
  /** Accessibility label for the radio group. */
  accessibilityLabel?: string | null;
  /** Radio items. */
  children?: JSX.Element;
  /** Emitted when selection changes. */
  onChange?: (event: { value: string }) => void;
}

/** OreUI radio group container. */
export declare const RadioGroup: ((props: RadioGroupProps) => JSX.Element);

export interface RatingProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled rating value (`0.0..=max`, supports `.5` half stars in read-only mode). */
  value?: number | null;
  /** Uncontrolled initial rating value (default `0.0`). */
  defaultValue?: number;
  /** Total number of stars (default `5`). */
  max?: number;
  /** Visual preset controlling star pixel size (`sm` | `md` | `lg`). */
  size?: Size;
  /** Disables user picking (pure display mode, e.g. marketplace average rating). */
  isReadOnly?: boolean;
  /** Disables interaction and dims stars. */
  isDisabled?: boolean;
  /** Shows numeric score next to the stars (e.g. `4.5`). */
  showValue?: boolean;
  /** Optional review count shown in parentheses (e.g. `(128)`). */
  count?: number | null;
  /** Optional label rendered above or beside the rating row. */
  label?: string | null;
  /** Accessibility label override. */
  accessibilityLabel?: string | null;
  /** Emitted when the user picks a new star rating. */
  onChange?: (event: { value: number }) => void;
}

/** Official Bedrock 1.27 pixel star rating (`AverageRating` / `iconStarGolden`). */
export declare const Rating: ((props: RatingProps) => JSX.Element);

export interface ScrollAreaProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional fixed maximum height in points (scaled by `ui_scale`). */
  maxHeight?: number | null;
  /** Whether to frame the scrollable area with OreUI's sunken border. */
  bordered?: boolean;
  /** Whether to show the custom Minecraft Bedrock 3D scrollbar overlay (default `true`). */
  showScrollbar?: boolean;
  /** Accessibility label for the scroll region. */
  accessibilityLabel?: string | null;
  /** Scrollable content. */
  children?: JSX.Element;
}

/** Native-physics scrollable container with Minecraft Bedrock 3D beveled scrollbar. */
export declare const ScrollArea: ((props: ScrollAreaProps) => JSX.Element);

export interface SegmentedControlProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional section title displayed above the segmented bar. */
  title?: string | null;
  /** Optional description displayed below the title and above the bar. */
  description?: string | null;
  /** Optional dynamic description for the currently active segment displayed below the bar. */
  activeDescription?: string | null;
  /** Controlled active segment value. */
  value?: string | null;
  /** Uncontrolled default active segment value. */
  defaultValue?: string;
  /** Control size (`sm` | `md` | `lg`) cascaded to items. */
  size?: Size;
  /** Optional maximum width in points (scaled by `ui_scale`). */
  maxWidth?: number | null;
  /** Disables all segments. */
  isDisabled?: boolean;
  /** Accessible group label for screen readers. */
  accessibilityLabel?: string | null;
  /** `SegmentedControlItem` children. */
  children?: JSX.Element;
  /** Emitted when the selected segment changes. */
  onChange?: (event: { value: string }) => void;
}

/** Minecraft Bedrock OreUI segmented control container. */
export declare const SegmentedControl: ((props: SegmentedControlProps) => JSX.Element);

export interface SegmentedControlItemProps extends ComponentHostProps {
  /** Unique value identifying this segment. */
  value: string;
  /** Optional explicit selected state (auto-derived from `SegmentedControl` context when omitted). */
  isSelected?: boolean | null;
  /** Disables this segment. */
  isDisabled?: boolean;
  /** Optional size override (inherits from `SegmentedControl` when omitted). */
  size?: Size | null;
  /** Segment label / content. */
  children?: JSX.Element;
  /** Emitted when this segment is activated. */
  onSelect?: (event: { value: string }) => void;
}

/** Individual segment inside `SegmentedControl`. */
export declare const SegmentedControlItem: ((props: SegmentedControlItemProps) => JSX.Element);

export interface SelectProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled selected value. */
  value?: string | null;
  /** Uncontrolled initial selected value. */
  defaultValue?: string | null;
  /** Placeholder text when nothing is selected. */
  placeholder?: string | null;
  /** Control size (`sm` | `md` | `lg` | `xl`). */
  size?: Size;
  /** Disables opening and selection. */
  isDisabled?: boolean;
  /** Controlled open state (`None` = uncontrolled). */
  open?: boolean | null;
  /** Uncontrolled initial open state. */
  defaultOpen?: boolean;
  /** Accessible label. */
  accessibilityLabel?: string | null;
  /** Option items (`MenuItem`) rendered when open (lazily instantiated per opening). */
  children?: JSX.Element;
  /** Emitted when the selected option changes. */
  onChange?: (event: { value: string }) => void;
  /** Emitted when open state toggles. */
  onOpenChange?: (event: { open: boolean }) => void;
}

/** OreUI semantic Select control (`ore-select-btn` + `ore-dropdown-list`): - Closed: 5-state 3D Secondary beveled button with pixel-art chevron. - Open (Desktop): Full-width `#313233` dark dropdown panel covering the trigger in-place (`top: 0; inset-inline: 0;`) with `2px` `#1e1e1f` outer border and `2px` inner padding. - Open (Mobile): Bottom Sheet picker over scrim backdrop. */
export declare const Select: ((props: SelectProps) => JSX.Element);

export interface SkeletonProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Shape preset (`rect` | `text` | `avatar`). */
  variant?: SkeletonVariant;
  /** Optional explicit width in points (scaled by `ui_scale`; defaults to `w_full()` for `rect`/`text`). */
  width?: number | null;
  /** Optional explicit height in points (scaled by `ui_scale`). */
  height?: number | null;
  /** Number of text placeholder rows when `variant` is `Text` (default `1`). */
  lines?: number;
  /** Enables pixel-stepped pulse animation (automatically disabled under `ReducedMotion`). */
  animated?: boolean;
  /** Renders crisp `2px` `#1E1E1F` outer pixel border (default `true`). */
  bordered?: boolean;
  /** Accessibility status label (default `"Loading"`). */
  accessibilityLabel?: string | null;
}

/** OreUI pixel-stepped loading skeleton supporting `Rect`, multi-line `Text`, and `Avatar` presets. */
export declare const Skeleton: ((props: SkeletonProps) => JSX.Element);

export interface SliderProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional header label rendered above the start of the slider track. */
  label?: string | null;
  /** Whether to display the current numeric value above the end of the track. */
  showValue?: boolean;
  /** Minimum slider value. */
  min?: number;
  /** Maximum slider value. */
  max?: number;
  /** Step size. */
  step?: number;
  /** Controlled value. */
  value?: number | null;
  /** Uncontrolled initial value. */
  defaultValue?: number;
  /** Whether to render discrete `2px` black segment dividers across the track. */
  segmented?: boolean;
  /** Disables dragging and keyboard stepping. */
  isDisabled?: boolean;
  /** Accessible name for the slider. */
  accessibilityLabel?: string | null;
  /** Emitted only when the snapped value changes (high-frequency drag converged in Rust). */
  onChange?: (event: { value: number }) => void;
}

/** OreUI pixel slider component. */
export declare const Slider: ((props: SliderProps) => JSX.Element);

export interface SpinnerProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Spinner diameter in points (scaled by `ui_scale`). */
  size?: number;
  /** Optional custom Terminal fallback slot (Tier 2 contract). */
  terminalFallback?: JSX.Element;
  /** Accessible status label (default `"Loading"`). */
  accessibilityLabel?: string | null;
}

/** Tier 2 OreUI 8-block pixel spinner with `ReducedMotion`, `ui_scale`, & Terminal fallback. */
export declare const Spinner: ((props: SpinnerProps) => JSX.Element);

export interface StatItemProps extends ComponentHostProps {
  /** Left-hand metric / property label (e.g. `"玩家分数"` / `"世界大小"`). */
  label: string;
  /** Right-hand metric value (e.g. `"G 10"` / `"12.4 MB"`). */
  value?: string;
  /** Optional muted helper note beneath the label. */
  description?: string | null;
  /** Uses subtle alternating surface fill for readability in dense lists. */
  striped?: boolean;
  /** Highlights the value in Bedrock primary green accent. */
  highlight?: boolean;
  /** Draws a bottom pixel divider line (default `true`). */
  divider?: boolean;
  /** Optional leading icon / badge slot on the left of `label`. */
  leading?: JSX.Element;
  /** Optional custom trailing slot (rendered beside or in place of `value`, e.g. `Tag` or `Rating`). */
  trailing?: JSX.Element;
}

/** Single key-value statistic row inside `DescriptionList`. */
export declare const StatItem: ((props: StatItemProps) => JSX.Element);

export interface StepperProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional visible label rendered above the stepper. */
  label?: string | null;
  /** Optional helper description rendered below the stepper. */
  description?: string | null;
  /** Optional validation error message displayed when `is_invalid` is `true`. */
  errorMessage?: string | null;
  /** Controlled numeric value. */
  value?: number | null;
  /** Uncontrolled initial value (default `0.0`). */
  defaultValue?: number;
  /** Minimum allowed value (default `0.0`). */
  min?: number;
  /** Maximum allowed value (default `100.0`). */
  max?: number;
  /** Step increment per click/key press (default `1.0`). */
  step?: number;
  /** Optional unit suffix displayed inside the readout (e.g. `"人"`, `"区块"`, `"%"`). */
  unitLabel?: string | null;
  /** Control height preset (`sm` | `md` | `lg`). */
  size?: Size;
  /** Minimum width of the center value readout in points (scaled by `ui_scale`, prevents width jitter). */
  minValueWidth?: number;
  /** Disables both step buttons and keyboard stepping. */
  isDisabled?: boolean;
  /** Marks the control as invalid (danger border + error shake + error message). */
  isInvalid?: boolean;
  /** Marks the field as required (`*` beside label). */
  isRequired?: boolean;
  /** Optional accessibility label override. */
  accessibilityLabel?: string | null;
  /** Emitted when the numeric value changes. */
  onChange?: (event: { value: number }) => void;
}

/** OreUI 3D beveled numeric stepper with recessed value box and Zero Layout Shift. */
export declare const Stepper: ((props: StepperProps) => JSX.Element);

export interface SwitchProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled on/off state. */
  checked?: boolean | null;
  /** Uncontrolled initial on/off state. */
  defaultChecked?: boolean;
  /** Disables user interaction. */
  isDisabled?: boolean;
  /** Accessible label when no text children are provided. */
  accessibilityLabel?: string | null;
  /** Optional label content beside the switch. */
  children?: JSX.Element;
  /** Emitted when toggled. */
  onChange?: (event: { checked: boolean }) => void;
}

/** OreUI pixel toggle switch with `I` / `O` track indicators, `ui_scale`, and RTL support. */
export declare const Switch: ((props: SwitchProps) => JSX.Element);

export interface TabProps extends ComponentHostProps {
  /** Tab value identifier. */
  value: string;
  /** Optional explicit selected state (auto-derived from `Tabs` context when omitted). */
  isSelected?: boolean | null;
  /** Disables this tab. */
  isDisabled?: boolean;
  /** Optional leading icon slot (e.g. World / Realms / Server pixel icon). */
  icon?: JSX.Element;
  /** Optional item count badge displayed as `(N)` beside the label. */
  count?: number | null;
  /** Tab label content. */
  children?: JSX.Element;
  /** Emitted when this tab is activated. */
  onSelect?: (event: { value: string }) => void;
}

/** Individual Minecraft Bedrock OreUI 3D beveled tab button. */
export declare const Tab: ((props: TabProps) => JSX.Element);

export interface TableProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Accessible caption / label for the table. */
  accessibilityLabel?: string | null;
  /** Table header / rows / children. */
  children?: JSX.Element;
}

/** OreUI bordered data table container. */
export declare const Table: ((props: TableProps) => JSX.Element);

export interface TableCellProps extends ComponentHostProps {
  /** Horizontal content alignment (`start` | `center` | `end`). */
  align?: TableAlign;
  /** Fixed width in points (scaled by `ui_scale`); when omitted, fills proportionally (`flex_1`). */
  width?: number | null;
  /** Renders bold header typography (`TableHeader` cell). */
  header?: boolean;
  /** Cell content. */
  children?: JSX.Element;
}

/** OreUI aligned cell inside `TableHeader` or `TableRow`. */
export declare const TableCell: ((props: TableCellProps) => JSX.Element);

export interface TableHeaderProps extends ComponentHostProps {
  /** Header cells (`TableCell`). */
  children?: JSX.Element;
}

/** OreUI distinct raised header row for `Table`. */
export declare const TableHeader: ((props: TableHeaderProps) => JSX.Element);

export interface TableRowProps extends ComponentHostProps {
  /** Whether this row is currently selected / highlighted. */
  isSelected?: boolean;
  /** Whether hovering or clicking the row is interactive. */
  interactive?: boolean;
  /** Row cells (`TableCell`) or content. */
  children?: JSX.Element;
  /** Emitted when an interactive row is pressed. */
  onPress?: () => void;
}

/** OreUI data row inside `Table` with hover and selection highlight support. */
export declare const TableRow: ((props: TableRowProps) => JSX.Element);

export interface TabsProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Controlled active tab value. */
  value?: string | null;
  /** Uncontrolled initial tab value. */
  defaultValue?: string;
  /** Disables all tabs in the bar. */
  isDisabled?: boolean;
  /** Accessible label for the tab list. */
  accessibilityLabel?: string | null;
  /** Tab buttons. */
  children?: JSX.Element;
  /** Emitted when active tab changes. */
  onChange?: (event: { value: string }) => void;
}

/** OreUI Minecraft Bedrock 3D beveled segmented tab bar container. */
export declare const Tabs: ((props: TabsProps) => JSX.Element);

export interface TagProps extends ComponentHostProps {
  /** Semantic color tone (reactive). */
  tone?: TagTone;
  /** Optional 2px outer border (`data-outlined` in OreUI, reactive). */
  outlined?: boolean;
  /** Text label displayed inside the tag (reactive). */
  label: string;
}

/** OreUI compact semantic tint tag. */
export declare const Tag: ((props: TagProps) => JSX.Element);

export interface TextAreaProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Optional visible label rendered above the text area. */
  label?: string | null;
  /** Optional helper description rendered below the control. */
  description?: string | null;
  /** Optional validation error message rendered in red when `is_invalid` is true. */
  errorMessage?: string | null;
  /** Controlled text value. */
  value?: string | null;
  /** Uncontrolled initial value. */
  defaultValue?: string;
  /** Placeholder text shown when empty. */
  placeholder?: string | null;
  /** Minimum visible rows. */
  rows?: number;
  /** Disables editing and dims the control. */
  isDisabled?: boolean;
  /** Makes the text selectable & copyable without allowing edits. */
  isReadOnly?: boolean;
  /** Marks the field as required (`*` indicator beside label). */
  isRequired?: boolean;
  /** Marks the field as invalid (red border + reactive `error_message`). */
  isInvalid?: boolean;
  /** Optional maximum character count (`Unicode` scalar values). */
  maxLength?: number | null;
  /** Accessibility label. */
  accessibilityLabel?: string | null;
  /** Emitted when text changes. */
  onChange?: (event: { value: string }) => void;
}

/** OreUI sunken multi-line text area with full `TextField` form symmetry. */
export declare const TextArea: ((props: TextAreaProps) => JSX.Element);

export interface TextFieldProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Visible label rendered above the text field (`ore-textfield-label`). */
  label?: string | null;
  /** Helper description rendered below the control. */
  description?: string | null;
  /** Validation error message rendered in red below the control when invalid. */
  errorMessage?: string | null;
  /** Controlled text value. */
  value?: string | null;
  /** Uncontrolled initial value. */
  defaultValue?: string;
  /** Placeholder text shown when empty. */
  placeholder?: string | null;
  /** Control size (`sm` | `md` | `lg`). */
  size?: Size;
  /** Disables editing and dims the field. */
  isDisabled?: boolean;
  /** Makes the text selectable & copyable without allowing edits. */
  isReadOnly?: boolean;
  /** Marks the field as required (`*` indicator beside label). */
  isRequired?: boolean;
  /** Masks characters as a password input. */
  isPassword?: boolean;
  /** Marks the input as invalid (applies OreUI danger border & reactive error message). */
  isInvalid?: boolean;
  /** Optional maximum character count (`Unicode` scalar values). */
  maxLength?: number | null;
  /** Shows an inline `✕` clear button when non-empty and editable. */
  clearable?: boolean;
  /** Optional leading slot (e.g. search icon). */
  prefix?: JSX.Element;
  /** Optional trailing slot (e.g. action badge). */
  suffix?: JSX.Element;
  /** Accessibility label for screen readers. */
  accessibilityLabel?: string | null;
  /** Emitted when text value changes. */
  onChange?: (event: { value: string }) => void;
  /** Emitted on Enter / return key submit. */
  onSubmit?: (event: { value: string }) => void;
}

/** OreUI sunken single-line text field with full reactive validation and standard form props. */
export declare const TextField: ((props: TextFieldProps) => JSX.Element);

export interface TextFieldWithButtonProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Visible label rendered above the control. */
  label?: string | null;
  /** Helper description rendered below the control. */
  description?: string | null;
  /** Validation error message rendered when `is_invalid` is true. */
  errorMessage?: string | null;
  /** Controlled input text value. */
  value?: string | null;
  /** Uncontrolled initial input text value. */
  defaultValue?: string;
  /** Placeholder text shown when empty. */
  placeholder?: string | null;
  /** Label displayed on the joined trailing action button (e.g. `"随机"` / `"复制"`). */
  buttonLabel: string;
  /** Visual variant of the trailing action button (default `Secondary`). */
  buttonVariant?: OreVariant;
  /** Control height preset (`sm` | `md` | `lg`). */
  size?: Size;
  /** Disables both input and trailing button. */
  isDisabled?: boolean;
  /** Disables only the trailing action button independently. */
  isButtonDisabled?: boolean;
  /** Makes the input text read-only (copyable, not editable; button stays active). */
  isReadOnly?: boolean;
  /** Marks the field as required (`*` indicator beside label). */
  isRequired?: boolean;
  /** Marks the field as invalid (danger border & reactive `error_message`). */
  isInvalid?: boolean;
  /** Shows an inline `✕` clear button when non-empty and editable. */
  clearable?: boolean;
  /** Optional accessibility label for the input field. */
  accessibilityLabel?: string | null;
  /** Emitted whenever the input text changes. */
  onChange?: (event: { value: string }) => void;
  /** Emitted when the user submits with Enter. */
  onSubmit?: (event: { value: string }) => void;
  /** Emitted when the joined trailing action button is pressed (carries current input value). */
  onAction?: (event: { value: string }) => void;
}

/** Official Bedrock 1.27 joined recessed `TextField` + beveled action button sharing a `2px` seam. */
export declare const TextFieldWithButton: ((props: TextFieldWithButtonProps) => JSX.Element);

export interface ToastProps extends ComponentHostProps {
  /** Short title for the toast notification. */
  title: string;
  /** Optional supporting description text. */
  description?: string | null;
  /** Semantic status tone (reactive). */
  tone?: ToastTone;
  /** Optional inline action slot (e.g. Retry / Undo button). */
  action?: JSX.Element;
  /** Whether the toast is visible. */
  open?: boolean;
  /** Emitted when the user dismisses the toast. */
  onDismiss?: () => void;
}

/** OreUI pixel toast notification with reactive tone and optional action slot. */
export declare const Toast: ((props: ToastProps) => JSX.Element);

export interface ToggleGroupProps extends Omit<ComponentHostProps, "accessibilityLabel"> {
  /** Selection mode (`single` | `multiple`). */
  mode?: ToggleSelectionMode;
  /** Controlled selected values. */
  value?: (string)[] | null;
  /** Uncontrolled initial selected values. */
  defaultValue?: (string)[];
  /** Control size cascaded to items. */
  size?: Size;
  /** Disables all items in the group. */
  isDisabled?: boolean;
  /** Accessibility label for the toggle group. */
  accessibilityLabel?: string | null;
  /** Items inside the toggle group. */
  children?: JSX.Element;
  /** Emitted when selection changes. */
  onChange?: (event: { value: (string)[] }) => void;
}

/** OreUI segmented toggle group container. */
export declare const ToggleGroup: ((props: ToggleGroupProps) => JSX.Element);

export interface ToggleItemProps extends ComponentHostProps {
  /** Unique value identifying this toggle option. */
  value: string;
  /** Optional explicit selected state (auto-derived from `ToggleGroup` context when omitted). */
  isSelected?: boolean | null;
  /** Whether this item is disabled. */
  isDisabled?: boolean;
  /** Item label / content. */
  children?: JSX.Element;
  /** Emitted when toggled. */
  onToggle?: (event: { value: string }) => void;
}

/** Individual OreUI 3D beveled segmented toggle item. */
export declare const ToggleItem: ((props: ToggleItemProps) => JSX.Element);

export interface TooltipProps extends ComponentHostProps {
  /** Hint text shown in the tooltip / status bar. */
  content: string;
  /** Optional controlled visibility (`None` = automatic hover & keyboard focus!). */
  open?: boolean | null;
  /** Hover delay in milliseconds before showing automatically (default `350.0`). */
  delayMs?: number;
  /** Preferred side relative to the trigger (default `Top`). */
  placement?: Placement;
  /** Disables showing the tooltip. */
  isDisabled?: boolean;
  /** Trigger element wrapped by the tooltip. */
  children?: JSX.Element;
}

/** OreUI semantic floating tooltip wrapper with automatic hover & keyboard focus support. */
export declare const Tooltip: ((props: TooltipProps) => JSX.Element);

