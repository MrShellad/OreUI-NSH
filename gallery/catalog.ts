export interface ComponentEntry {
  name: string;
  oreSource: string;
  category: "layout" | "actions" | "forms" | "overlays" | "feedback";
  tier: "Tier 1" | "Tier 2";
  summary: string;
}

export const COMPONENT_CATALOG: ComponentEntry[] = [
  // Layout & Surfaces (7)
  { name: "Container", oreSource: "ore-container", category: "layout", tier: "Tier 1", summary: "Beveled surface container (Surface / Raised / Sunken / Deep)" },
  { name: "Card", oreSource: "ore-card", category: "layout", tier: "Tier 1", summary: "Structured panel with title, header, body, and footer slots" },
  { name: "DetailedCard", oreSource: "bedrock-detailedCard", category: "layout", tier: "Tier 1", summary: "Interactive media card with cover slot, badge, 4px lip, and drop shadow" },
  { name: "ListItem", oreSource: "bedrock-listItem", category: "layout", tier: "Tier 1", summary: "Interactive 3D beveled list row with leading slot & separated additionalAction" },
  { name: "Avatar", oreSource: "bedrock-avatar", category: "layout", tier: "Tier 1", summary: "Sharp-cornered pixel avatar with Online/Away/Party/Offline status badge" },
  { name: "Badge", oreSource: "ore-badge", category: "feedback", tier: "Tier 1", summary: "Pixel numeric counter (99+) and red-dot notification badge (standalone or anchored)" },
  { name: "DescriptionList", oreSource: "bedrock-descriptionList", category: "layout", tier: "Tier 1", summary: "Structured key-value metadata & statistics list with StatItem rows" },
  { name: "EmptyState", oreSource: "bedrock-emptyPanel", category: "layout", tier: "Tier 1", summary: "Standardized empty-list / no-results placeholder with emblem, text, and CTA" },
  { name: "Divider", oreSource: "ore-divider", category: "layout", tier: "Tier 1", summary: "Horizontal / vertical pixel divider line" },
  { name: "Tag", oreSource: "ore-tag", category: "layout", tier: "Tier 1", summary: "Flat semantic tint pills (Primary, Info, Notice, Neutral, Realms, Danger)" },
  { name: "ScrollArea", oreSource: "ore-scrollbar", category: "layout", tier: "Tier 1", summary: "Framed scroll container preserving 100% native scroll physics" },

  // Actions (4)
  { name: "Button", oreSource: "ore-button", category: "actions", tier: "Tier 1", summary: "3-layer OreUI 3D beveled button with 10 variants, flat mode, and press depression" },
  { name: "IconButton", oreSource: "ore-icon-button", category: "actions", tier: "Tier 1", summary: "Square 3D icon button with mandatory accessibilityLabel & >=44pt touch target" },
  { name: "ToggleGroup", oreSource: "ore-toggles", category: "actions", tier: "Tier 1", summary: "Segmented single/multi toggle bar with keyboard roving focus" },
  { name: "SegmentedControl", oreSource: "bedrock-segmented", category: "actions", tier: "Tier 1", summary: "Bedrock 3D segmented control (raised Secondary gray vs depressed Primary green + white bottom bar)" },

  // Forms & Inputs (9)
  { name: "TextField", oreSource: "ore-textfield", category: "forms", tier: "Tier 1", summary: "Sunken input with label, 4px recessed inner shadow, description, error state & native IME" },
  { name: "TextFieldWithButton", oreSource: "bedrock-textFieldWithButton", category: "forms", tier: "Tier 1", summary: "Recessed input seamlessly joined to a beveled action button sharing a 2px seam" },
  { name: "TextArea", oreSource: "ore-textarea", category: "forms", tier: "Tier 1", summary: "Multi-line sunken input preserving native caret, selection, and IME" },
  { name: "FilterBar", oreSource: "bedrock-filterBar", category: "forms", tier: "Tier 1", summary: "Bedrock search & filter toolbar with clear button, active filter count & trailing actions" },
  { name: "CodeInput", oreSource: "bedrock-codeInput", category: "forms", tier: "Tier 1", summary: "Segmented Realms invite / OTP code input backed by nsh_base::otp_input" },
  { name: "Checkbox", oreSource: "ore-checkbox", category: "forms", tier: "Tier 1", summary: "3D beveled checkbox supporting checked, unchecked, and indeterminate states" },
  { name: "Switch", oreSource: "ore-switch", category: "forms", tier: "Tier 1", summary: "Bedrock I/O switch with oversized 3D square thumb overhanging recessed track" },
  { name: "RadioGroup", oreSource: "ore-radio-group", category: "forms", tier: "Tier 1", summary: "Arrow-key radio group container" },
  { name: "Radio", oreSource: "ore-radio", category: "forms", tier: "Tier 1", summary: "45-degree rotated pixel diamond indicator with Primary/Realms/Neutral variants" },
  { name: "Slider", oreSource: "ore-slider", category: "forms", tier: "Tier 1", summary: "Continuous green & segmented track with 32x32pt 3D thumb and Rust drag throttling" },
  { name: "Stepper", oreSource: "ore-stepper", category: "forms", tier: "Tier 1", summary: "Joined 3D beveled [-]/[value]/[+] numeric stepper with keyboard support & Zero Layout Shift" },

  // Overlays & Navigation (11)
  { name: "Select", oreSource: "ore-select", category: "overlays", tier: "Tier 1", summary: "Secondary-bevel selector (Desktop In-Place Dropdown / Mobile Sheet / Terminal Filter List)" },
  { name: "Dialog", oreSource: "ore-modal", category: "overlays", tier: "Tier 1", summary: "Modal dialog with Focus Trap, Esc restoration & Unicode double-line Terminal box" },
  { name: "Drawer", oreSource: "bedrock-drawer", category: "overlays", tier: "Tier 1", summary: "Left/Right/Bottom slide-over modal panel backed by nsh_base::dialog" },
  { name: "Menu", oreSource: "ore-dropdown", category: "overlays", tier: "Tier 1", summary: "Action menu (Desktop Popup / Mobile Bottom Sheet / Terminal List)" },
  { name: "Bubble", oreSource: "bedrock-bubble", category: "overlays", tier: "Tier 1", summary: "Rich anchored guidance popover with 4px inner pixel rim and nsh_base::popover" },
  { name: "Tooltip", oreSource: "ore-tooltip", category: "overlays", tier: "Tier 1", summary: "Hover/focus hint layer degrading to bottom status bar on Terminal" },
  { name: "Tabs", oreSource: "ore-tab-button", category: "overlays", tier: "Tier 1", summary: "Top-highlighted tab bar with Left/Right keyboard arrow switching" },
  { name: "Navigation", oreSource: "ore-navbar", category: "overlays", tier: "Tier 1", summary: "Cross-platform bar with title, leading, and trailing slots" },
  { name: "Accordion", oreSource: "ore-accordion", category: "overlays", tier: "Tier 1", summary: "Collapsible disclosure section with expanded A11y state" },
  { name: "Carousel", oreSource: "bedrock-carousel", category: "overlays", tier: "Tier 1", summary: "Marketplace-style hero banner carousel with 3D pixel arrows, dots & keyboard support" },
  { name: "Table", oreSource: "ore-table", category: "overlays", tier: "Tier 1", summary: "Structured data table with keyboard row focus & Unicode grid fallback" },
  { name: "Keycap", oreSource: "bedrock-buttonIconKeyboard", category: "overlays", tier: "Tier 1", summary: "3D beveled keyboard/gamepad keycap badge with optional action hint" },
  { name: "InputLegend", oreSource: "bedrock-inputLegend", category: "overlays", tier: "Tier 1", summary: "Bottom shortcut legend bar with hairline top border and Keycap hints" },

  // Feedback (5)
  { name: "CalloutBanner", oreSource: "bedrock-calloutBanner", category: "feedback", tier: "Tier 1", summary: "Inline dark banner with tone accent bar, drop shadow & separated clear button" },
  { name: "Rating", oreSource: "bedrock-averageRating", category: "feedback", tier: "Tier 1", summary: "Procedural pixel-art golden star rating supporting read-only half-stars and picking" },
  { name: "ProgressBar", oreSource: "ore-progress-bar", category: "feedback", tier: "Tier 1", summary: "Bordered progress bar with 2px inner gap and centered percentage label" },
  { name: "ProgressRing", oreSource: "ore-progress-ring", category: "feedback", tier: "Tier 2", summary: "Circular progress indicator with built-in Braille Terminal fallback" },
  { name: "Spinner", oreSource: "ore-spinner", category: "feedback", tier: "Tier 2", summary: "Pixel loader respecting ReducedMotion with Braille Terminal fallback" },
  { name: "Skeleton", oreSource: "ore-skeleton", category: "feedback", tier: "Tier 1", summary: "Pixel-stepped loading skeleton placeholder (Rect / multi-line Text / Avatar) with ReducedMotion" },
  { name: "Toast", oreSource: "ore-toast", category: "feedback", tier: "Tier 1", summary: "Non-blocking status toast (Info / Success / Warning / Danger)" },
];
