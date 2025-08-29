#![allow(dead_code)]
pub struct STYLES;

impl STYLES {
    pub const RELATIVE: &'static str = "relative";
    pub const ABSOLUTE: &'static str = "absolute";
    //
    pub const BG_MUTED: &'static str = "bg-muted";
    pub const BG_TRANSPARENT: &'static str = "bg-transparent";
    pub const BLOCK_WIDTH_FULL: &'static str = "block w-full";
    pub const BLOCK_INSET_ZERO: &'static str = "block inset-0";
    pub const BORDER_INPUT: &'static str = "border border-input";
    pub const BORDER_PRIMARY: &'static str = "border border-primary";
    pub const CHECKBOX_DATA_STATE_PRIMARY: &'static str =
        "data-[state=checked]:bg-primary data-[state=checked]:text-primary-foreground";
    pub const DISABLED_NOT_ALLOWED: &'static str =
        "disabled:cursor-not-allowed disabled:opacity-50";
    pub const DISABLED_EVENTS_NONE: &'static str =
        "disabled:pointer-events-none disabled:opacity-50";
    pub const DISABLED_NOT_ALLOWED_PEER: &'static str =
        "peer-disabled:cursor-not-allowed peer-disabled:opacity-70";
    pub const FLEX_WIDTH_FULL: &'static str = "flex w-full";
    pub const FLEX_ITEMS_CENTER: &'static str = "flex items-center";
    pub const FLEX_ITEMS_JUSTIFY_CENTER: &'static str = "flex items-center justify-center";
    pub const FULL_CENTER_INLINE: &'static str = "inline-flex items-center justify-center";
    pub const FIELD_SIZING_CONTENT: &'static str = "field-sizing-content";
    pub const FILE_STYLES: &'static str =
        "file:bg-transparent file:text-sm file:font-medium  file:border-0";
    pub const FOCUS_VISIBLE_RING: &'static str = "focus-visible:outline-hidden focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-offset-1";
    pub const FOCUS_VISIBLE_BG_ACCCENT_70: &'static str =
        "focus-visible:outline-hidden focus-visible:bg-accent/70";
    pub const GRID_START: &'static str = "grid w-full grid-cols-1 items-start";
    pub const HOVER_BG_ACCENT: &'static str = "hover:bg-accent";
    pub const RING_OFFSET_BG: &'static str = "ring-offset-background";
    pub const PLACEHOLDER_MUTED_FOREGROUND: &'static str = "placeholder:text-muted-foreground";
    pub const TEXT_MUTED_FOREGROUND: &'static str = "text-muted-foreground";
    pub const TRANSITION_COLORS: &'static str = "transition-colors";
    pub const SIZE_FULL: &'static str = "h-full w-full";
    pub const WIDTH_FIT: &'static str = "w-fit";
    pub const WIDTH_FULL: &'static str = "w-full";
    // MODALS
    pub const DIALOG_BACKDROP: &'static str = "backdrop:backdrop-black/80";
    pub const DIALOG_OPEN_STATE: &'static str =
        "[&:not([open])]:pointer-events-none [&[open]]:translate-y-0 [&[open]]:opacity-100";
    pub const DIALOG_OPACITY_TRANSITION: &'static str = "opacity-0 transition-[opacity,transform";
    // DATA STATES
    pub const DATA_STATE_ON_TOGGLE: &'static str =
        "data-[state=on]:bg-accent data-[state=on]:text-accent-foreground";
    // OTHERS
    pub const TOAST: &'static str =
        "absolute bottom-0 left-0 w-full h-1 bg-current origin-left !ml-0";
    pub const TOAST_GROUP: &'static str = "group-hover/toast:[animation-play-state:paused] group-focus/toast:[animation-play-state:paused]";
}
