// Phoenix editor metrics and labels. Controls use Lucide 1.94.0 (see LICENSE-LUCIDE).
pub const FIND_RIGHT: f32 = 16.0;
pub const FIND_RADIUS: f32 = 12.0;
pub const FIND_WIDTH: f32 = 280.0;
pub const FIND_OUTLINE: f32 = 3.0;
pub const FIND_PAD: f32 = 10.0;
pub const FIND_FONT: f32 = 14.0;
pub const FIND_MS: f32 = 100.0;
pub const FIND_HINT: &str = "Find or replace…";
pub const REPLACE_HINT: &str = "Replace with…";
pub const NOT_FOUND: &str = "Not found";
pub const TOGGLE_RADIUS: f32 = 4.0;
pub const TOGGLE_EM: f32 = 0.8;
pub const TOGGLE_MS: f32 = 200.0;
pub const TOGGLE_EMPTY_ALPHA: f32 = 0.5;
pub const TOGGLE_SIZE: f32 = 24.0;
pub const LIST_COLUMN: f32 = 24.0;
pub const BLOCK_PAD_Y: f32 = 8.0;
pub const BLOCK_PAD_X: f32 = 8.0;
pub const WRAPPER_PAD_Y: f32 = 6.0;
pub const WRAPPER_PAD_X: f32 = 6.0;
pub const TITLE_PAD_Y: f32 = 2.0;
pub const TITLE_PAD_X: f32 = 2.0;
pub const CAPTION_BLOCK_PAD_Y: f32 = 3.0;
pub const CAPTION_BLOCK_PAD_X: f32 = 2.0;
pub const GRIP_HEIGHT: f32 = 24.0;
pub const GRIP_WIDTH: f32 = 18.0;
pub const GRIP_GAP: f32 = 10.0;
pub const GRIP_SMALL: f32 = 1.5;
pub const H1_GRIP: (f32, f32) = (9.5, 2.5);
pub const H2_GRIP: (f32, f32) = (5.5, 2.0);
pub const H3_GRIP: (f32, f32) = (3.0, 1.5);
pub const H4_GRIP: (f32, f32) = (1.5, 1.0);
pub const DIVIDER_GRIP_Y: f32 = -5.0;
pub const TABLE_GRIP_Y: f32 = 14.0;
pub const QUOTE_BORDER: f32 = 3.0;
pub const QUOTE_GAP: f32 = 14.0;
pub const INSERT_SIZE: f32 = 24.0;
pub const GRIP_RADIUS: f32 = 4.0;
pub const GRIP_ICON: f32 = 20.0;
pub const GRIP_COLOR: u32 = 0x7d7a75;
pub const GRIP_TIP_MS: f32 = 300.0;
pub const GRIP_MOVE: &str = "Drag to move";
pub const GRIP_OPEN: &str = "Click or Ctrl+/ to open menu";
pub const INSERT_BELOW: &str = "Click to add below";
pub const INSERT_ABOVE: &str = "Alt-click to add a block above";
pub const EMPTY_TOGGLE: &str = "Empty toggle. Click or drop blocks inside.";
pub const NUMBER_SUFFIXES: &[&str] = &[". ", "。", "．", ") "];
pub const MARKDOWN_KEYS: &[(&str, &str)] = &[
    ("**", "Bold"),
    ("*", "Italic"),
    ("`", "InlineCode"),
    ("~", "Strikethrough"),
];
pub const FORMAT_HEIGHT: f32 = 36.0;
pub const FORMAT_FONT: f32 = 14.0;
pub const FORMAT_RADIUS: f32 = 8.0;
pub const FORMAT_PAD: f32 = 4.0;
pub const FORMAT_SCALE: f32 = 0.98;
pub const FORMAT_MS: f32 = 120.0;
pub const FORMAT_DELAY: f32 = 200.0;
pub const FORMAT_CLEARANCE: f32 = 25.0;
pub const FORMAT_SHIFT: f32 = 60.0;
pub const FORMAT_MARGIN: f32 = 12.0;
pub const FORMAT_DIVIDER: f32 = 24.0;
pub const FORMAT_DIVIDER_MARGIN: f32 = 6.0;
pub const FORMAT_BUTTON_RADIUS: f32 = 6.0;
pub const FORMAT_BUTTON_HEIGHT: f32 = 28.0;
pub const FORMAT_BUTTON_WIDTH: f32 = 28.0;
pub const FORMAT_BUTTON_PAD: f32 = 6.0;
pub const COLOR_BUTTON_SIZE: f32 = 20.0;
pub const COLOR_BUTTON_FONT: f32 = 12.0;
pub const FORMAT_END_MIN: f32 = 36.0;
pub const FORMAT_START_MIN: f32 = 24.0;
pub const FORMAT_START: f32 = 7.0;
pub const FORMAT_END: f32 = 6.0;
pub const FORMAT_GAP: f32 = 6.0;
pub const FORMAT_TURN_GAP: f32 = 4.0;
pub const FORMAT_LINK_GAP: f32 = 4.0;
pub const COLOR_POPUP_GAP: f32 = 4.0;
pub const SWATCH_BUTTON: f32 = 30.0;
pub const COLOR_RECENT: &str = "Recently used";
pub const SWATCH_COLUMNS: f32 = 5.0;
pub const SWATCH_GAP: f32 = 4.0;
pub const SWATCH_INSET: f32 = 8.0;
pub const SWATCH_WIDTH: f32 = 190.0;
pub const LINK_WIDTH: f32 = 330.0;
pub const PASTE_LINK: &str = "Paste link or search pages";
pub const EDIT_LINK: &str = "Edit link or search pages";
pub const REMOVE_LINK: &str = "Remove link";
pub const SELECTION: u32 = 0x2383e247;
pub const BOLD_WEIGHT: f32 = 600.0;
pub const POPOVER: u32 = 0x252525;
pub const TINTS: &[(&str, u32, u32)] = &[
    ("Gray", 0x8e8b86, 0x383836),
    ("Brown", 0xb68965, 0x45362d),
    ("Orange", 0xd5803b, 0x53361f),
    ("Yellow", 0xd8a32f, 0x504425),
    ("Green", 0x46a171, 0x263d30),
    ("Blue", 0x2783de, 0x233850),
    ("Purple", 0xb577d6, 0x3c2d47),
    ("Pink", 0xdb6999, 0x4e2b3c),
    ("Red", 0xe56458, 0x502c29),
];
pub const EDITOR_KEYS: &[(&str, &str)] = &[
    ("ctrl+b", "toggleBold"),
    ("ctrl+i", "toggleItalics"),
    ("ctrl+u", "toggleUnderline"),
    ("ctrl+shift+x", "toggleStrike"),
    ("ctrl+shift+s", "toggleStrike"),
    ("ctrl+e", "toggleCode"),
    ("ctrl+alt+\\", "clearTextFormat"),
    ("ctrl+shift+h", "toggleHighlight"),
    ("ctrl+/", "commandSlash"),
    ("ctrl+shift+up", "moveUp"),
    ("ctrl+shift+down", "moveDown"),
    ("ctrl+d", "duplicate"),
    ("ctrl+k", "openLinkMenuOrOpenSearch"),
    ("ctrl+shift+z", "redo"),
    ("ctrl+y", "redo"),
    ("ctrl+f", "search"),
    ("ctrl+shift+e", "openEquationMenu"),
    ("ctrl+alt+f", "toggleInPageFindReplace"),
    ("ctrl+alt+t", "toggleAllToggles"),
    ("ctrl+enter", "commandEnter"),
    ("tab", "tab"),
    ("shift+tab", "untab"),
    ("ctrl+shift+u", "goUp"),
    ("ctrl+shift+r", "rename"),
    ("ctrl+alt+p", "presentPage"),
    ("ctrl+shift+p", "moveTo"),
    ("ctrl+shift+c", "copyLinkToPageInCommandSearch"),
    ("ctrl+alt+shift+f", "toggleFavorite"),
    ("ctrl+shift+o", "openShareMenu"),
    ("ctrl+z", "undo"),
    ("alt+backspace", "undo"),
];
pub const TAB_MIN: f32 = 36.0;
pub const TAB_MAX: f32 = 200.0;
pub const TAB_PIN: f32 = 36.0;
pub const TAB_HEIGHT: f32 = 40.0;
pub const PLUS_WIDTH: f32 = 40.0;
pub const PAD_MIN: f32 = 9.0;
pub const PAD_PERCENT: f32 = 25.0;
pub const PAD_MAX: f32 = 10.0;
pub const ICON_GAP: f32 = 8.0;
pub const ICON_DIM: f32 = 75.0;
pub const TAB_WEIGHT: f32 = 500.0;
pub const TAB_FONT: f32 = 14.0;
pub const CLOSE_MS: f32 = 150.0;
pub const CLOSE_THRESHOLD: f32 = 52.0;
pub const CLOSE_FADE: f32 = 16.0;
pub const TAB_LINE: f32 = 20.0;
pub const TAB_FAVICON: f32 = 16.0;
pub const TAB_DROP_W: f32 = 4.0;
pub const TAB_DROP_HALF: f32 = 2.0;
pub const TAB_DROP_COLOR: u32 = 0x2383e26e;
pub const TAB_WHEEL_THRESHOLD: f32 = 100.0;
pub const TAB_HOVER_LIGHTNESS: f32 = 5.0;
pub const TAB_RULE: f32 = 1.0;
pub const TAB_CLOSE_INSET: f32 = 3.0;
pub const TITLE_FADE: f32 = 9.0;
pub const CLOSE_AREA: f32 = 26.0;
pub const CLOSE_PAD: f32 = 2.0;
pub const CLOSE_RADIUS: f32 = 6.0;
pub const CLOSE_SIZE: f32 = 16.0;
pub const SLIDE_MS: f32 = 200.0;
pub const DEFAULT_SLIDE: bool = false;
pub const TAB_HISTORY_MIN: f32 = 230.0;
pub const TAB_HISTORY_HEIGHT: f32 = 70.0;
pub const TAB_HISTORY_ICON: f32 = 20.0;
pub const TAB_HISTORY_Y: f32 = 40.0;
pub const TAB_HISTORY_X: f32 = 10.0;
pub const TAB_HISTORY_LIMIT: f32 = 10.0;
pub const TOC_RANKS: &[crate::workspace::Kind] = &[
    crate::workspace::Kind::Heading,
    crate::workspace::Kind::Subheading,
    crate::workspace::Kind::Heading3,
    crate::workspace::Kind::Heading4,
];
pub const TOC_MARK_MS: f32 = 200.0;
pub const TOC_COLOR_MS: f32 = 150.0;
pub const TOC_GLOW: f32 = 3.0;
pub const TOC_MARK_RADIUS: f32 = 2.0;
pub const TOC_UNDERLINE: f32 = 1.0;
pub const TOC_MIN: f32 = 2.0;
pub const TOC_TARGET_DIVISOR: f32 = 4.0;
pub const TOC_OFFSET: f32 = 18.0;
pub const TOC_MIN_TOP: f32 = 130.0;
pub const TOC_BOTTOM: f32 = 80.0;
pub const TOC_MAX: f32 = 400.0;
pub const TOC_FALLBACK: f32 = 113.0;
pub const TOC_RAIL: f32 = 56.0;
pub const TOC_RAIL_BOTTOM: f32 = 12.0;
pub const TOC_END: f32 = 8.0;
pub const TOC_GAP: f32 = 12.0;
pub const TOC_START: f32 = 20.0;
pub const TOC_PAD: f32 = 12.0;
pub const TOC_LINE_H: f32 = 2.0;
pub const TOC_LINE_W: f32 = 16.0;
pub const TOC_STEP: f32 = 4.0;
pub const TOC_MS: f32 = 200.0;
pub const TOC_SHIFT: f32 = 10.0;
pub const TOC_WIDTH: f32 = 242.0;
pub const TOC_INSET: f32 = 12.0;
pub const TOC_MARGIN: f32 = 10.0;
pub const TOC_RADIUS: f32 = 14.0;
pub const TOC_TOP: f32 = -10.0;
pub const TOC_REGION: f32 = 258.0;
pub const TOC_FONT: f32 = 13.0;
pub const TOC_LINE: f32 = 1.3;
pub const TOC_ITEM_PAD: f32 = 4.0;
pub const TOC_INDENT: f32 = 12.0;
pub const TOC_LIGHT_ACTIVE: u32 = 0x32302c;
pub const TOC_LIGHT_BG: u32 = 0x1c13011c;
pub const TEX_LIGHT_BG: u32 = 0x42230308;
pub const TOC_DARK_ACTIVE: u32 = 0xd3d3d3;
pub const TOC_DARK_BG: u32 = 0xfffceb4e;
pub const TEX_DARK_BG: u32 = 0xfcfcfc08;
pub const TOC_BLOCK_INDENT: f32 = 24.0;
pub const TOC_BLOCK_FACTOR: f32 = 2.0;
pub const TOC_BLOCK_FONT: f32 = 14.0;
pub const TOC_BLOCK_LINE: f32 = 1.3;
pub const BLOCK_PARENT_MAX: f32 = 200.0;
pub const BLOCK_CRUMB_MAX: f32 = 300.0;
pub const BLOCK_CRUMB_LIMIT: f32 = 3.0;
pub const TOC_HINT: &str =
    "Add headings to create a table of contents. <linktohelpbutton>Learn more</linktohelpbutton>.";
pub const TOC_HELP: &str =
    "https://www.notion.com/help/columns-headings-and-dividers#table-of-contents";
pub const TEX_HINT: &str = "Add a TeX equation";
pub const TEX_Y: f32 = 4.0;
pub const TEX_X: f32 = 8.0;
pub const TEX_RADIUS: f32 = 10.0;
pub const TEX_EMPTY_FONT: f32 = 14.0;
pub const TEX_EMPTY_PAD: f32 = 12.0;
pub const TEX_EMPTY_END: f32 = 36.0;
pub const TEX_ICON: f32 = 25.0;
pub const TEX_GAP: f32 = 12.0;
pub const TOC_HOVER_RADIUS: f32 = 4.0;
pub const TOC_LINES: f32 = 2.0;
pub const TAB_CONTROL: f32 = 24.0;
pub const TAB_CONTROL_R: f32 = 6.0;
pub const TAB_DISABLED: f32 = 0.4;
pub const TAB_GLYPH: f32 = 20.0;
pub const TAB_NAV_START: f32 = 8.0;
pub const TAB_NAV_COMPACT: f32 = 4.0;
pub const TAB_NAV_GAP: f32 = 4.0;
pub const TAB_NAV_END: f32 = 8.0;
pub const ZOOM_STEP: f32 = 0.1;
pub const ZOOM_MIN: f32 = 0.5;
pub const ZOOM_MAX: f32 = 4.9;
pub const ZOOM_RESET: f32 = 1.0;
pub const ZOOM_CAPTIONS: &[f32] = &[
    273.0, 228.0, 195.0, 171.0, 151.0, 136.0, 123.0, 113.0, 105.0, 97.0, 91.0, 85.0,
];
pub const TAB_CAPTION_WIDTH: f32 = 136.0;
pub const BETA_H: f32 = 24.0;
pub const BETA_GAP: f32 = 6.0;
pub const BETA_START: f32 = 6.0;
pub const BETA_END: f32 = 4.0;
pub const BETA_R: f32 = 6.0;
pub const BETA_FONT: f32 = 14.0;
pub const BETA_GLYPH: f32 = 16.0;
pub const BETA_CLOSE_R: f32 = 4.0;
pub const BETA_CLOSE_SIZE: f32 = 14.0;
pub const TAB_CAPTION_GAP: f32 = 8.0;
pub const TAB_BACK: &str = "Back";
pub const TAB_FORWARD: &str = "Forward";
pub const TAB_NEW: &str = "New Tab";
pub const BETA_LABEL: &str = "Connect Notion";
pub const BETA_CLOSE: &str = "Close";
pub const TAB_LIGHT_PRIMARY: u32 = 0x383836;
pub const TAB_LIGHT_INK: u32 = 0x8e8b86;
pub const TAB_LIGHT_DIM: u32 = 0xada9a3;
pub const TAB_LIGHT_BETA_HOVER: u32 = 0x211b170d;
pub const TAB_LIGHT_HOVER: u32 = 0x2a1c0012;
pub const TAB_DARK_PRIMARY: u32 = 0xe6e5e3;
pub const TAB_DARK_INK: u32 = 0xada9a3;
pub const TAB_DARK_DIM: u32 = 0x7d7a75;
pub const TAB_DARK_BETA_HOVER: u32 = 0xffffff0e;
pub const TAB_DARK_HOVER: u32 = 0xfffff315;
pub const TEXT: u32 = 0xf0efed;
pub const LABEL: u32 = 0xada9a3;
pub const MUTED: u32 = 0x7d7a75;
pub const CANVAS: u32 = 0x191919;
pub const SIDE: u32 = 0x202020;
pub const HOVER: u32 = 0x383836;
pub const PRIMARY_BORDER: u32 = 0x383836;
pub const BORDER: u32 = 0x2c2c2b;
pub const CARD_R: f32 = 12.0;
pub const CARD_H: f32 = 520.0;
pub const CARD_ACTION_Y: f32 = 8.0;
pub const CARD_ACTION_X: f32 = 8.0;
pub const CARD_ACTION_H: f32 = 28.0;
pub const CARD_COVER: f32 = 80.0;
pub const CARD_ICON_OVERLAP: f32 = 20.0;
pub const CARD_ICON_X: f32 = 24.0;
pub const CARD_ICON: f32 = 48.0;
pub const CARD_PAD: f32 = 24.0;
pub const CARD_TOP: f32 = 28.0;
pub const CARD_GAP: f32 = 6.0;
pub const CARD_PATH: f32 = 12.0;
pub const CARD_TITLE: f32 = 20.0;
pub const CARD_TITLE_LINE: f32 = 24.0;
pub const CARD_BAR_R: f32 = 6.0;
pub const CARD_BAR_PAD: f32 = 2.0;
pub const CARD_COPY: &str = "Copy link";
pub const CARD_OPEN: &str = "Open page";
pub const CARD_COPIED: &str = "Link copied";
pub const CARD_MORE: &str = "Open page to view more…";
pub const CARD_UNTITLED: &str = "Untitled";
pub const CARD_LIMIT: f32 = 200.0;
pub const CARD_MAX_LINES: f32 = 15.0;
pub const CARD_BODY: f32 = 13.0;
pub const CARD_LINE: f32 = 18.0;
pub const CARD_TEXT_TOP: f32 = 12.0;
pub const CARD_HEADINGS: [(f32, f32, f32); 4] = [
    (17.0, 20.0, 1.4),
    (15.0, 20.0, 1.2),
    (14.0, 18.0, 1.0),
    (13.0, 18.0, 0.8),
];
pub const CARD_BLOCK_GAP: f32 = 8.0;
pub const CARD_LIST: f32 = 18.0;
pub const CARD_CHECK: f32 = 14.0;
pub const CARD_CHECK_LINE: f32 = 1.5;
pub const CARD_CHECK_R: f32 = 3.0;
pub const CARD_TICK: f32 = 10.0;
pub const CARD_CALLOUT_GAP: f32 = 6.0;
pub const CARD_CALLOUT_TOP: f32 = 8.0;
pub const CARD_CALLOUT_PAD: f32 = 12.0;
pub const CARD_CALLOUT_RADIUS: f32 = 6.0;
pub const CARD_CALLOUT_FONT: f32 = 13.0;
pub const CARD_CALLOUT_ICON: f32 = 18.0;
pub const CARD_CALLOUT_EM: f32 = 1.2;
pub const CARD_QUOTE_Y: f32 = 2.0;
pub const CARD_QUOTE_LINE: f32 = 3.0;
pub const CARD_QUOTE_X: f32 = 12.0;
pub const CARD_CODE_PAD: f32 = 12.0;
pub const CARD_CODE: f32 = 11.0;
pub const CARD_CODE_R: f32 = 6.0;
pub const CARD_TABLE_GAP: f32 = 16.0;
pub const CARD_TABLE_R: f32 = 8.0;
pub const CARD_TABLE_TOP: f32 = 22.0;
pub const CARD_TABLE_PAD: f32 = 8.0;
pub const CARD_TABLE_ROW: f32 = 20.0;
pub const SEARCH_WIDE: f32 = 1006.0;
pub const SEARCH_COMPACT: f32 = 600.0;
pub const SEARCH_BOTTOM: f32 = 16.0;
pub const SEARCH_FULL: f32 = 700.0;
pub const SEARCH_SHORT: f32 = 652.0;
pub const SEARCH_RADIUS: f32 = 20.0;
pub const SEARCH_TOP: f32 = 9.0;
pub const SEARCH_MS: f32 = 200.0;
pub const FILTER_HEIGHT: f32 = 48.0;
pub const FILTER_OFFSET: f32 = 8.0;
pub const FONT_PAD: f32 = 10.0;
pub const FONT_RADIUS: f32 = 4.0;
pub const FONT_MS: f32 = 300.0;
pub const PEEK_GAP: f32 = 15.0;
pub const TOPBAR_HEIGHT: f32 = 44.0;
pub const SIDE_HIDDEN_INSET: f32 = 20.0;
pub const PEEK_RADIUS: f32 = 14.0;
pub const SIDE_BORDER_HOVER: f32 = 2.0;
pub const SIDE_MOTION_MS: f32 = 200.0;
pub const PEEK_BOTTOM: f32 = 32.0;
pub const PEEK_SEARCH_TOP: f32 = 12.0;
pub const PEEK_ACTION_GAP: f32 = 8.0;
pub const WINDOWS_APP_SLOT: f32 = 46.0;
pub const PEEK_EDGE: f32 = 24.0;
pub const PEEK_EXCLUDE_BOTTOM: f32 = 200.0;
pub const PEEK_MAX_SPEED: f32 = 4.0;
pub const PEEK_DELAY: f32 = 100.0;
pub const PEEK_SAMPLE_MS: f32 = 100.0;
pub const SIDE_MIN: f32 = 270.0;
pub const SIDE_MAX: f32 = 600.0;
pub const SIDE_RESIZER: f32 = 12.0;
pub const SIDE_STEP: f32 = 10.0;
pub const SIDE_OPEN_ICON: f32 = 20.0;
pub const SIDE_LOCK_LABEL: &str = "Lock sidebar open";
pub const SIDE_CLOSE_LABEL: &str = "Close sidebar";
pub const SIDE_SEARCH_LABEL: &str = "Search or ask";
pub const SIDE_COLLAPSE_HINT: &str = "Close Click or Ctrl+\\";
pub const SIDE_PIN_HINT: &str = "Lock open Click or Ctrl+\\";
pub const SIDE_DRAG_HINT: &str = "Resize Drag";
pub const SIDE_DIVIDER_COLOR: u32 = 0xffffeb1a;
pub const SIDE_INTERACTIVE: u32 = 0xffffff0e;
pub const SIDE_TAB_INSET: f32 = 3.0;
pub const SIDE_TAB_COMPACT: f32 = 32.0;
pub const SIDE_TAB_FIXED: f32 = 41.0;
pub const SIDE_TAB_EXTRA: f32 = 8.0;
pub const SIDE_TAB_MIN_LABEL: f32 = 50.0;
pub const SIDE_TAB_PAD: f32 = 5.0;
pub const SIDE_TAB_MARGIN: f32 = 4.0;
pub const SIDE_LABEL_END: f32 = 8.0;
pub const SIDE_LABEL_START: f32 = 6.0;
pub const SIDE_MENU_GAP: f32 = 4.0;
pub const SIDE_GLYPH: f32 = 20.0;
pub const SIDE_ADD_SPACE: f32 = 34.0;
pub const SIDE_MENU_WIDTH: f32 = 240.0;
pub const PICK_GRAY: u32 = 0xd3d3d3;
pub const PREVIEW_W: f32 = 406.0;
pub const PREVIEW_LEFT: f32 = 16.0;
pub const PREVIEW_RIGHT: f32 = 14.0;
pub const RESULT_PAD: f32 = 10.0;
pub const PREVIEW_RECENT_TOP: f32 = 33.898;
pub const SEARCH_MARGIN: f32 = 12.0;
pub const SEARCH_ICON_GAP: f32 = 8.0;
pub const FILTER_MARGIN: f32 = 4.0;
pub const SEARCH_END: f32 = 10.0;
pub const SEARCH_TIP_MS: f32 = 400.0;
pub const TRASH_BTN: f32 = 24.0;
pub const SEARCH_BTN: f32 = 32.0;
pub const SEARCH_XS: f32 = 14.0;
pub const ICON_SM: f32 = 16.0;
pub const SEARCH_BTN_ICON: f32 = 20.0;
pub const SEARCH_GLASS: f32 = 22.0;
pub const FILTER_HIDE: &str = "Hide filters";
pub const FILTER_SHOW: &str = "Show filters";
pub const PEEK_SHOW: &str = "Show highlight pane";
pub const PEEK_HIDE: &str = "Hide highlight pane";
pub const SEARCH_FOOT_Y: f32 = 8.0;
pub const SEARCH_FOOT_R: f32 = 12.0;
pub const SEARCH_FOOT_L: f32 = 16.0;
pub const SEARCH_HELP_GAP: f32 = 20.0;
pub const SEARCH_KEY_GAP: f32 = 6.0;
pub const SEARCH_SETTINGS_GAP: f32 = 8.0;
pub const SEARCH_SETTINGS_W: f32 = 300.0;
pub const DATE_FONT: f32 = 12.0;
pub const DATE_LINE: f32 = 16.0;
pub const DATE_INSET: f32 = 4.0;
pub const DATE_RADIUS: f32 = 4.0;
pub const DATE_TOP: f32 = 4.0;
pub const DATE_BOTTOM: f32 = 2.0;
pub const PILL_GAP: f32 = 6.0;
pub const PILL_Y: f32 = 10.0;
pub const PILL_X: f32 = 12.0;
pub const PILL_LABEL_W: f32 = 220.0;
pub const PILL_FONT: f32 = 14.0;
pub const PILL_RADIUS: f32 = 32.0;
pub const PILL_HEIGHT: f32 = 24.0;
pub const PILL_PAD: f32 = 8.0;
pub const ADD_FILTER_RADIUS: f32 = 12.0;
pub const ADD_FILTER_L: f32 = 5.0;
pub const ADD_FILTER_R: f32 = 9.0;
pub const ADD_FILTER_H: f32 = 250.0;
pub const ADD_FILTER_W: f32 = 200.0;
pub const SEARCH_FILTER_GAP: f32 = 4.0;
pub const TOKEN_W: f32 = 250.0;
pub const TOKEN_VH: f32 = 40.0;
pub const TOKEN_LIST_VH: f32 = 20.0;
pub const SORT_FONT: f32 = 12.0;
pub const SORT_LINE: f32 = 120.0;
pub const SORT_GAP: f32 = 2.0;
pub const RECENT_PAD: f32 = 4.0;
pub const RESULT_INSET: f32 = 8.0;
pub const RESULT_RADIUS: f32 = 12.0;
pub const RESULT_MIN: f32 = 36.0;
pub const RESULT_Y: f32 = 8.0;
pub const NO_RESULTS_PAD: f32 = 32.0;
pub const DAY_SIZE: f32 = 32.0;
pub const TODAY_SIZE: f32 = 26.0;
pub const DAY_RADIUS: f32 = 3.0;
pub const DAY_NAV: f32 = 24.0;
pub const DAY_NAV_PAD: f32 = 6.0;
pub const DAY_PAD: f32 = 8.0;
pub const DAY_TOP: f32 = 4.0;
pub const DATE_KIND_W: f32 = 190.0;
pub const FOOTER_GAP: f32 = 2.0;
pub const FOOTER_WIDTH: f32 = 240.0;
pub const FOOTER_TRASH_GAP: f32 = 6.0;
pub const SPACE_BUTTON: f32 = 28.0;
pub const FOOTER_TIP: &str = "Library, Trash, more…";
pub const FOOTER_NOTES: &str = "Notetaker";
pub const FOOTER_MARKET: &str = "Marketplace";
pub const FOOTER_TRASH: &str = "Trash";
pub const LIBRARY: &str = "Library";
pub const LIB_CREATE: &str = "New page";
pub const LIB_MEETING_CREATE: &str = "New meeting note";
pub const LIB_FILTER: &str = "Filter";
pub const LIB_SORT: &str = "Sort";
pub const LIB_SEARCH: &str = "Search";
pub const LIB_HINT: &str = "Type to search…";
pub const LIB_SETTINGS: &str = "Settings";
pub const LIB_QUERY_W: f32 = 150.0;
pub const LIB_QUERY_FONT: f32 = 14.0;
pub const LIB_QUERY_END: f32 = 4.0;
pub const LIB_QUERY_BOTTOM: f32 = 1.0;
pub const LIB_DEBOUNCE_MS: f32 = 250.0;
pub const LIB_ACTION_PAD: f32 = 6.0;
pub const LIB_ACTION: f32 = 28.0;
pub const LIB_ACTION_R: f32 = 6.0;
pub const LIB_NARROW: f32 = 24.0;
pub const LIB_RECENT: &str = "Recents";
pub const LIB_FAVORITES: &str = "Favorites";
pub const LIB_PRIVATE: &str = "Private";
pub const LIB_SHARED: &str = "Shared";
pub const LIB_NOTES: &str = "Meeting notes";
pub const LIB_TEAM: &str = "Teamspaces";
pub const LIB_LEFT: f32 = 102.0;
pub const LIB_RIGHT: f32 = 96.0;
pub const LIB_TOP: f32 = 8.0;
pub const LIB_BOTTOM: f32 = 8.0;
pub const LIB_GAP: f32 = 8.0;
pub const LIB_LINE: f32 = 1.2;
pub const LIB_TITLE: f32 = 32.0;
pub const LIB_TITLE_TOP: f32 = 3.0;
pub const LIB_TITLE_X: f32 = 2.0;
pub const LIB_ROW_R: f32 = 6.0;
pub const LIB_ROW: f32 = 30.0;
pub const LIB_ROW_X: f32 = 4.0;
pub const LIB_AFTER_TITLE: f32 = 6.0;
pub const SPACE_WIDTH: f32 = 300.0;
pub const SPACE_GAP: f32 = 4.0;
pub const SPACE_SHIFT: f32 = -4.0;
pub const SPACE_INSET: f32 = 8.0;
pub const SPACE_ARROW_GAP: f32 = 6.0;
pub const SPACE_ARROW: f32 = 14.0;
pub const SPACE_SLOT: f32 = 22.0;
pub const SPACE_SCALE: f32 = 0.888;
pub const SPACE_RADIUS: f32 = 0.25;
pub const SPACE_LETTER: f32 = 0.6875;
pub const SPACE_NAME: u32 = 0x8e8b86;
pub const SPACE_AVATAR: u32 = 0xfffceb4e;
pub const SPACE_PAD: f32 = 8.0;
pub const SPACE_LIST_END: f32 = 8.0;
pub const SPACE_MAX: f32 = 273.0;
pub const SPACE_MAX_VH: f32 = 70.0;
pub const SPACE_DIVIDER: f32 = 8.0;
pub const SPACE_TRIM: f32 = 8.0;
pub const SPACE_VH: f32 = 60.0;
pub const SPACE_LIMIT: f32 = 420.0;
pub const SPACE_HEAD_GAP: f32 = 8.0;
pub const SPACE_HEAD_END: f32 = 4.0;
pub const SPACE_BIG: f32 = 36.0;
pub const SPACE_ACTION_X: f32 = 6.0;
pub const SPACE_ACTION_GAP: f32 = 6.0;
pub const SPACE_ROW: f32 = 28.0;
pub const SPACE_ROW_MS: f32 = 150.0;
pub const SPACE_ROW_R: f32 = 6.0;
pub const SPACE_SETTINGS: &str = "Settings";
pub const PREF_TITLE_SIZE: f32 = 26.0;
pub const PREF_TITLE_LINE: f32 = 32.0;
pub const PREF_DESC_SIZE: f32 = 16.0;
pub const PREF_DESC_LINE: f32 = 24.0;
pub const PREF_BYLINE_SIZE: f32 = 13.0;
pub const PREF_BYLINE_LINE: f32 = 18.0;
pub const PREF_BODY_SIZE: f32 = 14.0;
pub const PREF_BODY_LINE: f32 = 20.0;
pub const PREF_CAPTION_SIZE: f32 = 12.0;
pub const PREF_CAPTION_LINE: f32 = 16.0;
pub const PREF_BYLINE_GAP: f32 = 4.0;
pub const PREF_VW: f32 = 90.0;
pub const PREF_MAX: f32 = 1512.0;
pub const PREF_MARGIN: f32 = 100.0;
pub const PREF_R: f32 = 12.0;
pub const PREF_SIDE: f32 = 240.0;
pub const PREF_PAD: f32 = 8.0;
pub const PREF_QUERY_BOTTOM: f32 = 4.0;
pub const PREF_QUERY_H: f32 = 28.0;
pub const PREF_QUERY_X: f32 = 6.0;
pub const PREF_TAB_GAP: f32 = 6.0;
pub const PREF_TAB_X: f32 = 6.0;
pub const PREF_TAB_H: f32 = 28.0;
pub const PREF_TAB_R: f32 = 6.0;
pub const PREF_CAP_X: f32 = 8.0;
pub const PREF_CAP_Y: f32 = 6.0;
pub const PREF_TAB_Y: f32 = 2.0;
pub const PREF_GROUP: f32 = 12.0;
pub const PREF_SLOT: f32 = 24.0;
pub const PREF_INSET_MIN: f32 = 18.0;
pub const PREF_INSET_VW: f32 = 5.0;
pub const PREF_INSET_MAX: f32 = 60.0;
pub const PREF_TOP: f32 = 36.0;
pub const PREF_GAP: f32 = 44.0;
pub const PREF_CRUMB: f32 = 10.0;
pub const PREF_CRUMB_X: f32 = 8.0;
pub const PREF_CONTENT: f32 = 800.0;
pub const PREF_SECTION: f32 = 48.0;
pub const PREF_LINE: f32 = 12.0;
pub const PREF_SECTION_FONT: f32 = 16.0;
pub const PREF_MENU: f32 = 250.0;
pub const PREF_NAME_W: f32 = 400.0;
pub const PREF_NAME_LEN: f32 = 65.0;
pub const PREF_FIELD_GAP: f32 = 24.0;
pub const PREF_ICON_BOX: f32 = 72.0;
pub const PREF_ICON_R: f32 = 6.0;
pub const PREF_ICON: f32 = 64.0;
pub const PREF_ACCOUNT: &str = "Account";
pub const PREF_WORKSPACE: &str = "Workspace";
pub const PREF_PREFERENCES: &str = "Preferences";
pub const PREF_DESC: &str = "Choose how you want Notion Phoenix to look and behave";
pub const PREF_GENERAL: &str = "General";
pub const PREF_GENERAL_DESC: &str = "Manage your workspace name, domains, and more";
pub const PREF_CONFIRM: &str = "Your changes have not been saved. Save changes?";
pub const PREF_YES: &str = "Yes";
pub const PREF_NO: &str = "No";
pub const PREF_SEARCH: &str = "Search settings";
pub const PREF_EMPTY: &str = "No settings found for “{query}”";
pub const PREF_APPEARANCE: &str = "Appearance";
pub const PREF_INPUT: &str = "Input options";
pub const PREF_DESKTOP: &str = "Desktop app";
pub const PREF_CONTINUE: &str = "Continue where I left off";
pub const PREF_START_DEFAULT: &str = "My default page";
pub const PREF_WORKSPACE_TITLE: &str = "Workspace settings";
pub const PREF_NAME_HINT: &str = "e.g. company name";
pub const PREF_SAVE: &str = "Save";
pub const PREF_THEME_ALIASES: [&str; 4] = ["Dark mode", "Light mode", "Color scheme", "Appearance"];
pub const PREF_THEME: &str = "Theme";
pub const PREF_THEME_DESC: &str = "Choose a theme for Notion Phoenix on this device";
pub const PREF_ENTER: &str = "Use Enter to add a new line";
pub const PREF_ENTER_DESC: &str =
    "Applies to chat, comments, and other input fields. Press Cmd/Ctrl + Enter to send.";
pub const PREF_NEW: &str = "New Tab Search";
pub const PREF_NEW_DESC: &str = "Open search when you open a new tab. When this is turned off, new tabs will follow your Default page setting.";
pub const PREF_START: &str = "On startup";
pub const PREF_START_DESC: &str = "Choose what page opens when you start Notion Phoenix";
pub const PREF_NAME: &str = "Workspace name";
pub const PREF_NAME_DESC: &str = "Your workspace name can be up to {maxLength} characters";
pub const PREF_ICON_TITLE: &str = "Icon";
pub const PREF_ICON_DESC: &str =
    "Upload an image or pick an emoji. This icon will appear in your sidebar and notifications.";
pub const PREF_SYSTEM: &str = "Use system setting";
pub const PREF_LIGHT: &str = "Light";
pub const PREF_DARK: &str = "Dark";
pub const PREF_DEFAULT: &str = "Default page";
pub const PREF_DEFAULT_DESC: &str = "Choose what page opens in new windows, and tab groups, when you switch workspaces, and when you launch the app without restoring tabs";
pub const PREF_LAST: &str = "Last visited page";
pub const PREF_FIRST: &str = "Top page in sidebar";
pub const LIGHT_TEXT: u32 = 0x2c2c2b;
pub const LIGHT_LABEL: u32 = 0x7d7a75;
pub const LIGHT_MUTED: u32 = 0xa19e99;
pub const LIGHT_CANVAS: u32 = 0xffffff;
pub const LIGHT_SIDE: u32 = 0xf9f8f7;
pub const LIGHT_HOVER: u32 = 0xf0efed;
pub const LIGHT_PRIMARY_BORDER: u32 = 0xe6e5e3;
pub const LIGHT_BORDER: u32 = 0xf0efed;
pub const LIGHT_SWITCH: u32 = 0xcecdca4c;
pub const LIGHT_TINT: u32 = 0xffffffe6;
pub const LIGHT_UNDERLAY: u32 = 0x0f0f0f99;
pub const LIGHT_DIVIDER: u32 = 0x1c13011c;
pub const LIGHT_INTERACTIVE: u32 = 0x211b170d;
pub const LIGHT_CODE: u32 = 0x42230308;
pub const LIGHT_AVATAR: u32 = 0x1c13011c;
pub const LIGHT_TINTS: &[(u32, u32)] = &[
    (0x8e8b86, 0xf0efed),
    (0xb68965, 0xf5ede9),
    (0xd5803b, 0xfbebde),
    (0xd8a32f, 0xf9f3dc),
    (0x46a171, 0xe8f1ec),
    (0x2783de, 0xe5f2fc),
    (0xb577d6, 0xf3ebf9),
    (0xdb6999, 0xfae9f1),
    (0xe56458, 0xfce9e7),
];
pub const LIGHT_BLOCK_TINTS: &[(u32, u32, u32, u32)] = &[
    (0x7d7a75, 0x1c13011c, 0xd4d3cf, 0x2a1c0012),
    (0x9f765a, 0x7f330028, 0xe0cdc0, 0x8b2e0016),
    (0xd27b2d, 0xc4580034, 0xeaccb2, 0xe0650121),
    (0xcb9434, 0xd19c0048, 0xe8d497, 0xd3a80023),
    (0x50946e, 0x00602628, 0xbed9c9, 0x00642d17),
    (0x387dc9, 0x0076d934, 0xb6d4f3, 0x007cd718),
    (0x9a6bb4, 0x5c00a324, 0xdbc8e8, 0x6600b214),
    (0xc14c8a, 0xb7004e27, 0xeac4d5, 0xc5005d16),
    (0xcf5148, 0xce18002a, 0xf0c5be, 0xdf160018),
];
pub const FIND_OFFSET: f32 = 16.0;
pub const FIND_OPEN_MS: f32 = 150.0;
pub const FIND_DEBOUNCE: f32 = 300.0;
pub const FIND_GAP: f32 = 10.0;
pub const FIND_X: f32 = 10.0;
pub const FIND_NAV_GAP: f32 = 2.0;
pub const FIND_ICON_PAD: f32 = 3.0;
pub const FIND_TIP_GAP: f32 = 18.0;
pub const FIND_EMPTY_FONT: f32 = 12.0;
pub const FIND_COUNT_REM: f32 = 0.8;
pub const FIND_COUNT_GAP: f32 = 4.0;
pub const FIND_RULE: f32 = 1.0;
pub const REPLACE_FONT: f32 = 13.0;
pub const REPLACE_RADIUS: f32 = 8.0;
pub const REPLACE_Y: f32 = 7.0;
pub const REPLACE_PAD: f32 = 10.0;
pub const REPLACE_GAP: f32 = 3.0;
pub const REPLACE_BTN_GAP: f32 = 4.0;
pub const FIND_UP: &str = "Previous match";
pub const FIND_DOWN: &str = "Next match";
pub const FIND_TOGGLE: &str = "Replace";
pub const FIND_LOCKED: &str = "Page is locked";
pub const FIND_OF: &str = "of";
pub const FIND_CLOSE: &str = "Close";
pub const FIND_REPLACE: &str = "Replace";
pub const FIND_ALL: &str = "Replace all";
pub const FIND_NONE: &str = "No matches replaced";
pub const FIND_UNDO: &str = "Undo";
pub const FIND_ONE: &str = "Replaced {numMatches} match";
pub const FIND_OTHER: &str = "Replaced {numMatches} matches";
pub const EQ_BLOCK_MIN: f32 = 60.0;
pub const EQ_BLOCK_HINT: &str = "|x| = \\begin{cases}             \n  x, &\\quad x \\geq 0 \\\\           \n -x, &\\quad x < 0             \n\\end{cases}";
pub const EQ_PAD_Y: f32 = 8.0;
pub const EQ_PAD_X: f32 = 10.0;
pub const EQ_WIDTH: f32 = 400.0;
pub const EQ_FONT: f32 = 14.0;
pub const EQ_GAP: f32 = 8.0;
pub const EQ_VH: f32 = 50.0;
pub const EQ_ORIGIN_GAP: f32 = 8.0;
pub const EQ_ERROR_FONT: f32 = 12.0;
pub const EQ_HINT: &str = "E = mc^2";
pub const EQ_HELP_URL: &str = "https://www.notion.com/help/math-equations";
pub const EQ_DONE: &str = "Done";
pub const EQ_INVALID: &str = "Invalid equation:";
pub const EQ_HELP: &str = "Learn more";
pub const SUGGEST_LABEL: &str = "Suggesting";
pub const SUGGEST_RADIUS: f32 = 256.0;
pub const SUGGEST_GAP: f32 = 6.0;
pub const SUGGEST_X: f32 = 10.0;
pub const SUGGEST_HEIGHT: f32 = 28.0;
pub const SUGGEST_SHIFT: f32 = 30.0;
pub const SUGGEST_MS: f32 = 100.0;
pub const SUGGEST_ACCEPT: &str = "Accept";
pub const SUGGEST_REJECT: &str = "Reject";
pub const SUGGEST_ADD: &str = "Add";
pub const SUGGEST_REMOVE: &str = "Delete";
pub const SUGGEST_REPLACE: &str = "Replace";
pub const SUGGEST_WITH: &str = "with";
pub const SUGGEST_PREVIEW_TOP: f32 = 2.0;
pub const SUGGEST_FONT: f32 = 14.0;
pub const SUGGEST_LINE: f32 = 18.0;
pub const SUGGEST_PREVIEW_GAP: f32 = 4.0;
pub const SUGGEST_LIGHT_FILLS: [u32; 3] = [0x2383e212, 0x2383e224, 0x2383e236];
pub const SUGGEST_DARK_FILLS: [u32; 3] = [0x2383e212, 0x2383e224, 0x2383e233];
pub const LINK_GAP: f32 = 8.0;
pub const LINK_PAD_Y: f32 = 4.0;
pub const LINK_PAD_X: f32 = 6.0;
pub const LINK_INSET: f32 = 12.0;
pub const LINK_RADIUS: f32 = 6.0;
pub const LINK_HEIGHT: f32 = 28.0;
pub const LINK_FONT: f32 = 14.0;
pub const LINK_LINE_PCT: f32 = 120.0;
pub const LINK_NEW_TOP: f32 = 6.0;
pub const LINK_TITLE_BOTTOM: f32 = 8.0;
pub const LINK_PREVIEW_ICON: f32 = 20.0;
pub const LINK_PREVIEW_GAP: f32 = 4.0;
pub const MENU_FIELD_PAD: f32 = 4.0;
pub const LINK_RESULTS: usize = 5;
pub const LINK_RECENTS: usize = 3;
pub const LINK_INVALID: &str = "Type a complete URL to link";
pub const LINK_WEB: &str = "Link to web page";
pub const LINK_BLOCK: &str = "Link to block";
pub const LINK_UNKNOWN: &str = "Unknown block";
pub const LINK_RECENT_LABEL: &str = "Recents";
pub const LINK_DESTINATION: &str = "Page or URL";
pub const LINK_TITLE: &str = "Link title";
pub const TOAST_RADIUS: f32 = 8.0;
pub const TOAST_BORDER: f32 = 1.0;
pub const TOAST_W: f32 = 280.0;
pub const TOAST_PAD: f32 = 8.0;
pub const TOAST_PB: f32 = 4.0;
pub const TOAST_H: f32 = 40.0;
pub const TOAST_CLOSE: f32 = 24.0;
pub const TOAST_CLOSE_PAD: f32 = 8.0;
pub const TOAST_CLOSE_RADIUS: f32 = 6.0;
pub const TOAST_MARGIN: f32 = 12.0;
pub const TOAST_GAP: f32 = 12.0;
pub const TOAST_OFFSET: f32 = 100.0;
pub const TOAST_SCALE: f32 = 0.96;
pub const TOAST_MS: f32 = 300.0;
pub const TOAST_TIMEOUT: f32 = 5000.0;
pub const TOAST_REPEAT_SCALE: f32 = 1.05;
pub const TOAST_REPEAT_MS: f32 = 150.0;
pub const TOAST_FONT: f32 = 12.0;
pub const TOAST_LINE: f32 = 16.0;
pub const TOAST_TEXT_PT: f32 = 4.0;
pub const TOAST_TEXT_END: f32 = 28.0;
pub const TOAST_TEXT_PB: f32 = 8.0;
pub const TOAST_TEXT_START: f32 = 4.0;
pub const TOAST_X: u32 = 0xffffffcf;
pub const SHARE_WIDTH: f32 = 456.0;
pub const SHARE_RADIUS: f32 = 12.0;
pub const SHARE_GAP: f32 = 8.0;
pub const SHARE_DELAY: f32 = 400.0;
pub const TOP_ACTION_SIZE: f32 = 28.0;
pub const SHARE_HEADER_MB: f32 = 16.0;
pub const SHARE_HELP_MR: f32 = 4.0;
pub const SHARE_HEADER_START: f32 = 12.0;
pub const SHARE_TAB_PT: f32 = 6.0;
pub const SHARE_TAB_PB: f32 = 6.0;
pub const SHARE_RULE: f32 = 2.0;
pub const SHARE_VH: f32 = 80.0;
pub const SHARE_ROW_GAP: f32 = 16.0;
pub const SHARE_PAD: f32 = 16.0;
pub const SHARE_PB: f32 = 8.0;
pub const SHARE_BUTTON_MIN: f32 = 70.0;
pub const SHARE_INVITE_MB: f32 = 16.0;
pub const SHARE_FIELD_H: f32 = 36.0;
pub const ACCESS_PT: f32 = 12.0;
pub const ACCESS_PX: f32 = 8.0;
pub const ACCESS_PB: f32 = 8.0;
pub const ACCESS_PAD: f32 = 6.0;
pub const ACCESS_GAP: f32 = 4.0;
pub const ACCESS_RADIUS: f32 = 10.0;
pub const ACCESS_LOCK: f32 = 18.0;
pub const SHARE_FOOTER_PAD: f32 = 12.0;
pub const SHARE_COPY_DELAY: f32 = 500.0;
pub const PUBLISH_PT: f32 = 12.0;
pub const PUBLISH_PB: f32 = 20.0;
pub const PUBLISH_PX: f32 = 20.0;
pub const PUBLISH_GAP: f32 = 10.0;
pub const PUBLISH_INSET: f32 = 26.0;
pub const SHARE_KEY: &str = "Ctrl+Shift+O";
pub const FAVORITE_KEY: &str = "Ctrl+Alt+Shift+F";
pub const TOP_STAR_DARK: u32 = 0xca984d;
pub const TOP_STAR_LIGHT: u32 = 0xF6C050;
pub const SHARE_BUTTON: &str = "Share";
pub const SHARE_TIP: &str = "Share or publish to the web";
pub const SHARE_COPY_TIP: &str = "Copy link";
pub const SHARE_ADD_STAR: &str = "Add to your favorites";
pub const SHARE_REMOVE_STAR: &str = "Remove from your favorites";
pub const SHARE_TAB: &str = "Share";
pub const SHARE_INVITE: &str = "Invite";
pub const SHARE_PROMPT: &str = "Add emails or people";
pub const SHARE_HINT: &str = "Email or group, separated by commas";
pub const SHARE_PUBLISH_TAB: &str = "Publish";
pub const SHARE_HELP: &str = "Learn about sharing";
pub const SHARE_RESTRICTED: &str = "Only people invited";
pub const SHARE_WEB: &str = "Anyone on the web with link";
pub const SHARE_WORKSPACE: &str = "Everyone at {workspaceName}";
pub const SHARE_GENERAL: &str = "General access";
pub const SHARE_COPY: &str = "Copy link";
pub const SHARE_COPY_PRIVATE: &str =
    "Only you can access this page, so the link will only work for you.";
pub const SHARE_PUBLISH: &str = "Publish";
pub const SHARE_PUBLISH_TITLE: &str = "Publish to web";
pub const SHARE_PUBLISH_HELP: &str = "Learn more about Notion sites";
pub const SHARE_PUBLISH_CAPTION: &str = "Create a website with Notion";
pub const APP_LABEL: &str = "App Menu";
pub const APP_ICON: f32 = 16.0;
pub const APP_BUTTON: f32 = 28.0;
pub const APP_X: f32 = 12.0;
pub const APP_BELOW: f32 = 3.0;
pub type AppItem = (&'static str, &'static str, &'static str);
pub const APP_MENU: [(&str, &[AppItem]); 6] = [
    (
        "File",
        &[
            ("newTab", "New Tab", "Ctrl+T"),
            ("newWindow", "New Window", "Ctrl+Shift+N"),
            (
                "reopenLastClosedTab",
                "Reopen Last Closed Tab",
                "Ctrl+Shift+T",
            ),
            ("", "", ""),
            ("closeTab", "Close Tab", "Ctrl+W"),
            ("", "", ""),
            ("print", "Print…", ""),
            ("", "", ""),
            ("checkForUpdate", "Check for Updates…", ""),
            ("", "", ""),
            (
                "quitWithoutSavingTabs",
                "Exit Without Saving Tabs",
                "Ctrl+Shift+Q",
            ),
            ("quit", "Exit", ""),
        ],
    ),
    (
        "Edit",
        &[
            ("undo", "Undo", "Ctrl+Z"),
            ("redo", "Redo", "Ctrl+Shift+Z"),
            ("", "", ""),
            ("cut", "Cut", "Ctrl+X"),
            ("copy", "Copy", "Ctrl+C"),
            (
                "copyLinkToCurrentPage",
                "Copy Link to Current Page",
                "Ctrl+L",
            ),
            (
                "copyLinkToCurrentPageBlockTitle",
                "Copy Name of Current Page",
                "Ctrl+Alt+L",
            ),
            ("paste", "Paste", "Ctrl+V"),
            ("", "", ""),
            ("selectAll", "Select All", "Ctrl+A"),
        ],
    ),
    (
        "View",
        &[
            ("reload", "Reload", "Ctrl+R"),
            ("forceReload", "Force Reload", "Ctrl+Shift+R"),
            ("toggleDevTools", "Toggle Developer Tools", "Ctrl+Shift+I"),
            ("", "", ""),
            ("showHideSidebar", "Show/Hide Sidebar", "Ctrl+\\"),
            ("", "", ""),
            ("zoomIn", "Zoom In", "Ctrl++"),
            ("zoomOut", "Zoom Out", "Ctrl+-"),
            ("actualSize", "Actual Size", "Ctrl+0"),
            ("togglefullscreen", "Toggle Full Screen", "F11"),
        ],
    ),
    (
        "History",
        &[
            ("historyBack", "Back", "Ctrl+["),
            ("historyForward", "Forward", "Ctrl+]"),
        ],
    ),
    (
        "Window",
        &[
            ("minimize", "Minimize", ""),
            ("showPreviousTab", "Show Previous Tab", "Ctrl+Shift+Tab"),
            ("showNextTab", "Show Next Tab", "Ctrl+Tab"),
            ("maximize", "Maximize", ""),
        ],
    ),
    (
        "Help",
        &[
            ("about", "About Notion Phoenix", ""),
            ("", "", ""),
            ("troubleshootingTitle", "Troubleshooting", ""),
            ("", "", ""),
            ("help", "Open Help & Documentation", ""),
            ("whatsNewWindowsTitle", "Notion Phoenix releases", ""),
        ],
    ),
];
pub const HELP_FEED_GAP: f32 = 2.0;
pub const HELP_FEED_H: f32 = 160.0;
pub const HELP_FEED_PAD: f32 = 6.0;
pub const HELP_FEED_TITLE: f32 = 6.0;
pub const HELP_FEED_BOTTOM: f32 = 8.0;
pub const HELP_HINT_FONT: f32 = 12.0;
pub const HELP_GAP: f32 = 2.0;
pub const HELP_MAX: f32 = 280.0;
pub const HELP_W: f32 = 260.0;
pub const HELP_MIN: f32 = 180.0;
pub const HELP_TIP: &str = "Help, contact, more…";
pub const HELP_GUIDE: &str = "Documentation";
pub const HELP_MORE: &str = "More";
pub const HELP_CACHE: &str = "Clear page cache";
pub const HELP_SOCIAL: &str = "GitHub repository";
pub const HELP_SHORTCUTS: &str = "Keyboard shortcuts";
pub const HELP_NEWS: &str = "What’s new?";
pub const HELP_TERMS: &str = "Storage and privacy";
pub const HELP_STATUS: &str = "Notion service status";
pub const HELP_GUIDE_URL: &str = "https://github.com/YashjitPal/notion-phoenix/blob/main/GUIDE.md";
pub const HELP_TERMS_URL: &str = "https://github.com/YashjitPal/notion-phoenix#storage-and-privacy";
pub const HELP_SOCIAL_URL: &str = "https://github.com/YashjitPal/notion-phoenix";
pub const HELP_STATUS_URL: &str = "https://www.notion-status.com";
pub const KEY_TITLE: &str = "Keyboard shortcuts";
pub const KEY_SEARCH: &str = "Search…";
pub const KEY_CLOSE: &str = "Close search";
pub const KEY_EMPTY: &str = "No results found";
pub const KEY_EMPTY_DESC: &str =
    "Try searching for a different keyword or browse the categories above.";
pub const KEY_MORE: &str = "more…";
pub const KEY_BINDING: &str = "ctrl+alt+/";
pub const KEY_SECTIONS: [(&str, &str, &[KeyEntry]); 7] = [
    (
        "Popular",
        "Popular",
        &[
            KeyEntry("", "Find in current page", "Find in current page", "ctrl+f"),
            KeyEntry(
                "",
                "Open search or jump to a recently viewed page",
                "Open search or jump to a recently viewed page",
                "ctrl+p",
            ),
            KeyEntry(
                "",
                "Add link to selected text",
                "Add link to selected text",
                "ctrl+k",
            ),
            KeyEntry("", "Copy page URL", "Copy page URL", "ctrl+l"),
            KeyEntry("", "Go back a page", "Go back a page", "ctrl+["),
            KeyEntry("", "Go forward a page", "Go forward a page", "ctrl+]"),
            KeyEntry(
                "",
                "Peek at content above",
                "Peek at content above",
                "alt+k",
            ),
            KeyEntry(
                "",
                "Peek at content below",
                "Peek at content below",
                "alt+j",
            ),
            KeyEntry("", "Toggle dark mode", "Toggle dark mode", "ctrl+shift+l"),
        ],
    ),
    (
        "Desktop",
        "Desktop",
        &[
            KeyEntry("", "Create a new page", "Create a new page", "ctrl+n"),
            KeyEntry("", "Create a new tab", "Create a new tab", "ctrl+t"),
            KeyEntry(
                "",
                "Open page as new window",
                "Open page as new window",
                "alt+shift+click",
            ),
            KeyEntry(
                "",
                "Open link as new tab",
                "Open link as new tab",
                "ctrl+click",
            ),
            KeyEntry("", "New window", "Open new window", "ctrl+shift+n"),
        ],
    ),
    (
        "Create & style",
        "Create & style",
        &[
            KeyEntry("", "Insert line of text", "Insert line of text", "enter"),
            KeyEntry(
                "",
                "Line break within text block",
                "Line break within text block",
                "shift+enter",
            ),
            KeyEntry("", "Create comment", "Create comment", "ctrl+shift+m"),
            KeyEntry("", "Bold selected text", "Bold selected text", "ctrl+b"),
            KeyEntry("", "Italic selected text", "Italic selected text", "ctrl+i"),
            KeyEntry(
                "",
                "Underline selected text",
                "Underline selected text",
                "ctrl+u",
            ),
            KeyEntry(
                "",
                "Strikethrough selected text",
                "Strikethrough selected text",
                "ctrl+shift+x",
            ),
            KeyEntry(
                "",
                "Add link to selected text",
                "Add link to selected text",
                "ctrl+k",
            ),
            KeyEntry("", "Create inline code", "Create inline code", "ctrl+e"),
            KeyEntry(
                "",
                "Clear selected text formatting",
                "Clear selected text formatting",
                "ctrl+alt+\\\\",
            ),
            KeyEntry("", "Indent content", "Indent content", "tab"),
            KeyEntry("", "Un-indent content", "Un-indent content", "shift+tab"),
            KeyEntry(
                "",
                "Turn block into different type",
                "Turn block into different type",
                "ctrl+shift+0",
            ),
            KeyEntry("", "Zoom in", "Zoom in", "ctrl+="),
            KeyEntry("", "Zoom out", "Zoom out", "ctrl+-"),
            KeyEntry("", "Go to parent page", "Go to parent page", "ctrl+shift+u"),
            KeyEntry(
                "",
                "Duplicate selected blocks",
                "Duplicate selected blocks",
                "ctrl+d",
            ),
        ],
    ),
    (
        "Edit & move",
        "Edit & move",
        &[
            KeyEntry("", "Select current block", "Select current block", "esc"),
            KeyEntry(
                "",
                "Select block with cursor",
                "Select block with cursor",
                "ctrl+a",
            ),
            KeyEntry(
                "",
                "Insert space character",
                "Insert space character",
                "space",
            ),
            KeyEntry(
                "",
                "Move cursor left or select different block",
                "Move cursor left or select different block",
                "left",
            ),
            KeyEntry(
                "",
                "Move cursor right or select different block",
                "Move cursor right or select different block",
                "right",
            ),
            KeyEntry(
                "",
                "Move cursor up or select different block",
                "Move cursor up or select different block",
                "up",
            ),
            KeyEntry(
                "",
                "Move cursor down or select different block",
                "Move cursor down or select different block",
                "down",
            ),
            KeyEntry(
                "",
                "Delete selected blocks",
                "Delete selected blocks",
                "backspace",
            ),
            KeyEntry(
                "",
                "Delete selected content",
                "Delete selected content",
                "delete",
            ),
            KeyEntry(
                "",
                "Duplicate selected blocks",
                "Duplicate selected blocks",
                "ctrl+d",
            ),
            KeyEntry("", "Insert line of text", "Insert line of text", "enter"),
            KeyEntry(
                "",
                "Edit/change selected blocks",
                "Edit/change selected blocks",
                "ctrl+/",
            ),
            KeyEntry(
                "",
                "Move selected block up",
                "Move selected block up",
                "ctrl+shift+up",
            ),
            KeyEntry(
                "",
                "Move selected block down",
                "Move selected block down",
                "ctrl+shift+down",
            ),
            KeyEntry(
                "",
                "Expand/close all toggles",
                "Expand/close all toggles",
                "ctrl+alt+t",
            ),
            KeyEntry(
                "",
                "Highlight selected text",
                "Highlight selected text",
                "ctrl+shift+h",
            ),
        ],
    ),
    (
        "Markdown",
        "Markdown style",
        &[
            KeyEntry(
                "",
                "Bold text (surround with **)",
                "Bold text (surround with **)",
                "**text**",
            ),
            KeyEntry(
                "",
                "Italic text (surround with *)",
                "Italic text (surround with *)",
                "*text*",
            ),
            KeyEntry(
                "",
                "Inline code (surround with `)",
                "Inline code (surround with `)",
                "`code`",
            ),
            KeyEntry(
                "",
                "Strikethrough (surround with ~)",
                "Strikethrough (surround with ~)",
                "~text~",
            ),
            KeyEntry("", "Create H1 heading", "Create H1 heading", "# + space"),
            KeyEntry("", "Create H2 heading", "Create H2 heading", "## + space"),
            KeyEntry("", "Create H3 heading", "Create H3 heading", "### + space"),
            KeyEntry(
                "",
                "Create bulleted list",
                "Create bulleted list",
                "- / * / + / • + space",
            ),
            KeyEntry(
                "",
                "Create numbered list",
                "Create numbered list",
                "1. + space",
            ),
            KeyEntry(
                "",
                "Create to-do checkbox",
                "Create to-do checkbox",
                "[] + space",
            ),
            KeyEntry("", "Create toggle list", "Create toggle list", "> + space"),
            KeyEntry("", "Create quote block", "Create quote block", "\" + space"),
        ],
    ),
    (
        "Commands",
        "Commands",
        &[
            KeyEntry(
                "At commands",
                "Mention a person",
                "Mention a person",
                "@person",
            ),
            KeyEntry("At commands", "Mention a page", "Mention a page", "@page"),
            KeyEntry("At commands", "Mention a date", "Mention a date", "@date"),
            KeyEntry("At commands", "Add a reminder", "Add a reminder", "@remind"),
            KeyEntry(
                "Create commands",
                "Create a sub-page",
                "Create a sub-page",
                "+sub-page name",
            ),
            KeyEntry(
                "Create commands",
                "Create new page elsewhere",
                "Create new page elsewhere",
                "+new page name",
            ),
            KeyEntry(
                "Create commands",
                "Link to a page",
                "Link to a page",
                "+page name",
            ),
            KeyEntry(
                "Bracket commands",
                "Link to a page",
                "Link to a page",
                "[[page name",
            ),
            KeyEntry(
                "Bracket commands",
                "Create a sub-page",
                "Create a sub-page",
                "[[sub-page name",
            ),
            KeyEntry(
                "Bracket commands",
                "Create new page elsewhere",
                "Create new page elsewhere",
                "[[new page name",
            ),
        ],
    ),
    (
        "Slash commands",
        "Slash commands",
        &[
            KeyEntry("Basic", "Create text block", "Create text block", "/text"),
            KeyEntry("Basic", "Create new page", "Create new page", "/page"),
            KeyEntry(
                "Basic",
                "Create bulleted list",
                "Create bulleted list",
                "/bullet",
            ),
            KeyEntry(
                "Basic",
                "Create numbered list",
                "Create numbered list",
                "/num",
            ),
            KeyEntry("Basic", "Create to-do list", "Create to-do list", "/todo"),
            KeyEntry(
                "Basic",
                "Create toggle list",
                "Create toggle list",
                "/toggle",
            ),
            KeyEntry("Basic", "Create divider", "Create divider", "/div"),
            KeyEntry(
                "Basic",
                "Create quote block",
                "Create quote block",
                "/quote",
            ),
            KeyEntry("Basic", "Create H1 heading", "Create H1 heading", "/h1"),
            KeyEntry("Basic", "Create H2 heading", "Create H2 heading", "/h2"),
            KeyEntry("Basic", "Create H3 heading", "Create H3 heading", "/h3"),
            KeyEntry(
                "Basic",
                "Create link to page",
                "Create link to page",
                "/link",
            ),
            KeyEntry(
                "Inline",
                "Mention person or page",
                "Mention person or page",
                "/mention",
            ),
            KeyEntry(
                "Inline",
                "Add date or reminder",
                "Add date or reminder",
                "/date",
            ),
            KeyEntry(
                "Inline",
                "Add TeX equation",
                "Add TeX equation",
                "/equation",
            ),
            KeyEntry("Inline", "Open emoji picker", "Open emoji picker", "/emoji"),
            KeyEntry(
                "Media",
                "Upload or embed image",
                "Upload or embed image",
                "/image",
            ),
            KeyEntry("Media", "Embed PDF", "Embed PDF", "/pdf"),
            KeyEntry(
                "Media",
                "Create web bookmark",
                "Create web bookmark",
                "/book",
            ),
            KeyEntry(
                "Media",
                "Upload or embed video",
                "Upload or embed video",
                "/video",
            ),
            KeyEntry(
                "Media",
                "Upload or embed audio",
                "Upload or embed audio",
                "/audio",
            ),
            KeyEntry("Media", "Create code block", "Create code block", "/code"),
            KeyEntry("Media", "Upload file", "Upload file", "/file"),
            KeyEntry("Media", "Add embed", "Add embed", "/embed"),
            KeyEntry(
                "Advanced",
                "Duplicate current block",
                "Duplicate current block",
                "/duplicate",
            ),
            KeyEntry(
                "Advanced",
                "Move block to different page",
                "Move block to different page",
                "/moveto",
            ),
            KeyEntry(
                "Advanced",
                "Delete current block",
                "Delete current block",
                "/delete",
            ),
            KeyEntry(
                "Advanced",
                "Create table of contents",
                "Create table of contents",
                "/toc",
            ),
            KeyEntry(
                "Advanced",
                "Create template button",
                "Create template button",
                "/button",
            ),
            KeyEntry(
                "Advanced",
                "Insert breadcrumb menu",
                "Insert breadcrumb menu",
                "/bread",
            ),
            KeyEntry(
                "Advanced",
                "Add math equation",
                "Add math equation",
                "/math",
            ),
        ],
    ),
];
#[derive(Debug)]
pub struct KeyEntry(
    pub &'static str,
    pub &'static str,
    pub &'static str,
    pub &'static str,
);
pub const KEY_WIDTH: f32 = 960.0;
pub const KEY_GUTTER: f32 = 100.0;
pub const KEY_RADIUS: f32 = 12.0;
pub const KEY_HEIGHT: f32 = 700.0;
pub const KEY_TOP: f32 = 24.0;
pub const KEY_INSET: f32 = 32.0;
pub const KEY_FONT: f32 = 13.0;
pub const KEY_H: f32 = 20.0;
pub const KEY_Y: f32 = 4.0;
pub const KEY_X: f32 = 8.0;
pub const KEY_R: f32 = 6.0;
pub const KEY_GAP: f32 = 4.0;
pub const KEY_ROW: f32 = 44.0;
pub const KEY_DESC: f32 = 14.0;
pub const KEY_END: f32 = 16.0;
pub const KEY_TITLE_GAP: f32 = 8.0;
pub const KEY_SECTION_GAP: f32 = 48.0;
pub const KEY_EMPTY_H: f32 = 300.0;
pub const KEY_EMPTY_FONT: f32 = 18.0;
pub const KEY_EMPTY_W: f32 = 400.0;
pub const KEY_NAV_H: f32 = 64.0;
pub const KEY_PILL_H: f32 = 32.0;
pub const KEY_PILL_R: f32 = 16.0;
pub const KEY_PILL_X: f32 = 12.0;
pub const KEY_PILL_S: f32 = 0.15;
pub const KEY_PILL_GAP: f32 = 6.0;
pub const KEY_PILL_FRACTION: f32 = 0.325;
pub const KEY_MEASURE_PAD: f32 = 16.0;
pub const KEY_CAP: f32 = 100.0;
pub const KEY_SEARCH_W: f32 = 160.0;
pub const KEY_SEARCH_MS: f32 = 200.0;
pub const KEY_MARK: u32 = 0xffcd38e6;
pub const KEY_TITLE_EM: f32 = 2.0;
pub const KEY_FADE_H: f32 = 16.0;
pub const KEY_NEAR: f32 = 100.0;
pub const INBOX_RESIZE_CLOSE: &str = "Close Click";
pub const INBOX_KEY: &str = "Ctrl+Alt+U";
pub const INBOX_WIDTH: f32 = 390.0;
pub const INBOX_MIN: f32 = 320.0;
pub const INBOX_MAX: f32 = 600.0;
pub const INBOX_MS: f32 = 200.0;
pub const INBOX_ALPHA: f32 = 0.7;
pub const INBOX_EDGE_MS: f32 = 300.0;
pub const INBOX_EDGE_ACTIVE: f32 = 2.0;
pub const INBOX_EDGE: f32 = 1.0;
pub const INBOX_BODY_PAD: f32 = 12.0;
pub const INBOX_TOP: f32 = 8.0;
pub const INBOX_LEFT: f32 = 12.0;
pub const INBOX_RIGHT: f32 = 10.0;
pub const INBOX_BOTTOM: f32 = 8.0;
pub const INBOX_FONT: f32 = 14.0;
pub const INBOX_TITLE_PAD: f32 = 6.0;
pub const INBOX_GAP: f32 = 4.0;
pub const INBOX_BUTTON: f32 = 28.0;
pub const INBOX_RADIUS: f32 = 6.0;
pub const INBOX_ICON: f32 = 20.0;
pub const INBOX_EMPTY_ICON: f32 = 32.0;
pub const INBOX_MENU_GAP: f32 = 2.0;
pub const INBOX_MENU_WIDTH: f32 = 250.0;
pub const INBOX_MENU_INSET: f32 = 12.0;
pub const INBOX_MENU_TOP: f32 = 8.0;
pub const INBOX_BODY_FONT: f32 = 14.0;
pub const INBOX_BODY_LINE: f32 = 20.0;
pub const INBOX_EMPTY_PAD: f32 = 20.0;
pub const INBOX_EMPTY_MIN: f32 = 220.0;
pub const INBOX_MSG_TOP: f32 = 2.0;
pub const INBOX_MSG_BOTTOM: f32 = 4.0;
pub const INBOX_COPY_MAX: f32 = 380.0;
pub const INBOX_ICON_PAD: f32 = 6.0;
pub const INBOX_PIN: &str = "Pin";
pub const INBOX_UNPIN: &str = "Unpin";
pub const INBOX_CLOSE: &str = "Close";
pub const INBOX_FILTER: &str = "Filter notifications";
pub const INBOX_FILTER_HEADER: &str = "Filter";
pub const INBOX_ACTIVITY: &str = "Any activity in the workspace will appear here";
pub const INBOX_VIEWS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "Inbox",
        "Unread & read",
        "You’re all caught up",
        "inbox",
        "notify-check",
    ),
    (
        "Unread",
        "Unread",
        "You’re all caught up",
        "notify-unread",
        "notify-read",
    ),
    (
        "Archived",
        "Archived",
        "Archived notifications go here",
        "notify-archive",
        "notify-archive",
    ),
    (
        "All workspace updates",
        "All workspace updates",
        "No activity in the workspace",
        "nav-recents",
        "inbox",
    ),
];
pub const SETUP_RADIUS: f32 = 12.0;
pub const SETUP_TRACK_H: f32 = 3.0;
pub const SETUP_TRACK_R: f32 = 6.0;
pub const SETUP_FILL_R: f32 = 4.0;
pub const SETUP_MARGIN: f32 = 8.0;
pub const SETUP_GAP: f32 = 4.0;
pub const SETUP_PAD: f32 = 8.0;
pub const SETUP_HEAD_GAP: f32 = 10.0;
pub const SETUP_TOP: f32 = 4.0;
pub const SETUP_INSET: f32 = 6.0;
pub const SETUP_BAR_TOP: f32 = 2.0;
pub const SETUP_BAR_BOTTOM: f32 = 4.0;
pub const SETUP_LIST_GAP: f32 = 2.0;
pub const SETUP_ICON_GAP: f32 = 6.0;
pub const SETUP_TASK_H: f32 = 28.0;
pub const SETUP_TASK_R: f32 = 6.0;
pub const SETUP_CTA_R: f32 = 6.0;
pub const PROVIDER_R: f32 = 8.0;
pub const SETUP_DISMISS: f32 = 20.0;
pub const SETUP_CTA_H: f32 = 32.0;
pub const PROVIDER_H: f32 = 36.0;
pub const SETUP_WIDTH: f32 = 900.0;
pub const SETUP_HEIGHT: f32 = 608.0;
pub const SETUP_GUTTER: f32 = 32.0;
pub const SETUP_MODAL_R: f32 = 12.0;
pub const SETUP_BOTTOM: f32 = 28.0;
pub const SETUP_BODY_X: f32 = 40.0;
pub const SETUP_BODY_GAP: f32 = 24.0;
pub const SETUP_FEATURE_GAP: f32 = 28.0;
pub const SETUP_DOT_TOP: f32 = 14.0;
pub const SETUP_CLOSE_PAD: f32 = 12.0;
pub const SETUP_BODY_TOP: f32 = 72.0;
pub const SETUP_PROGRESS_H: f32 = 28.0;
pub const SETUP_DOT: f32 = 6.0;
pub const SETUP_ACTIVE_DOT: f32 = 20.0;
pub const SETUP_DOT_MS: f32 = 280.0;
pub const SETUP_DOT_GAP: f32 = 4.0;
pub const FEATURE_GAP: f32 = 16.0;
pub const FEATURE_PAD: f32 = 12.0;
pub const FEATURE_LINE: f32 = 24.0;
pub const SETUP_TITLE_FONT: f32 = 22.0;
pub const SETUP_TITLE_LINE: f32 = 26.0;
pub const PROVIDER_W: f32 = 460.0;
pub const PROVIDER_Y: f32 = 24.0;
pub const PROVIDER_X: f32 = 20.0;
pub const PROVIDER_GAP: f32 = 24.0;
pub const PROVIDER_HEAD_GAP: f32 = 12.0;
pub const PROVIDER_HEAD_W: f32 = 375.0;
pub const PROVIDER_ICON_GAP: f32 = 8.0;
pub const PROVIDER_COPY_GAP: f32 = 4.0;
pub const CONNECT_HINT: &str = "See all your events and start meeting notes for them";
pub const PROVIDER_TITLE: &str = "Connect your calendar to Notion";
pub const PROVIDER_SUB: &str =
    "Start Notetaker for your upcoming events, schedule events via Notion AI, and more.";
pub const SAMPLE_DATABASES: &str = "Meeting databases";
pub const SETUP_TITLE: &str = "Set up your Notetaker";
pub const SETUP_HIDE: &str = "Hide setup checklist";
pub const SETUP_CLOSE: &str = "Close setup";
pub const SETUP_CALENDAR: &str = "Connect your calendar";
pub const SETUP_CONNECT: &str = "Connect calendar";
pub const SETUP_ACCESS: &str = "Allow Notion to transcribe";
pub const SETUP_ACCESS_DESC: &str = "Notion needs microphone and system audio access to transcribe meetings in Google Meet, Zoom, and Teams.";
pub const SETUP_ENABLE: &str = "Enable";
pub const SAMPLE_UPCOMING: &str = "Upcoming events";
pub const SETUP_TASKS: [&str; 4] = [
    "Get the desktop app",
    "Allow Notion to transcribe",
    "Connect your calendar",
    "Organize your meetings",
];
pub const SETUP_FEATURES: [&str; 3] = [
    "Prep for upcoming meetings",
    "Join and transcribe in one click",
    "Share notes with attendees",
];
pub const SETUP_PERMISSIONS: [&str; 2] = ["Let Notion hear you", "Let Notion hear others"];
pub const PROVIDER_LABELS: [&str; 3] = [
    "Continue with Google",
    "Continue with iCloud",
    "Continue with Outlook",
];
pub const SAMPLE_LEFT: f32 = 91.0;
pub const SAMPLE_TOP: f32 = 38.5;
pub const SAMPLE_WIDTH: f32 = 270.5;
pub const SAMPLE_BOTTOM: f32 = -16.0;
pub const SAMPLE_PAD_TOP: f32 = 14.0;
pub const SAMPLE_PAD_X: f32 = 12.0;
pub const SAMPLE_RADIUS: f32 = 12.0;
pub const SAMPLE_TAB_GAP: f32 = 2.0;
pub const SAMPLE_TAB_HEIGHT: f32 = 31.0;
pub const SAMPLE_TAB_TOP: f32 = 12.0;
pub const SAMPLE_TAB_BOTTOM: f32 = 9.0;
pub const SAMPLE_GAP: f32 = 8.0;
pub const SAMPLE_ROW: f32 = 30.0;
pub const SAMPLE_INSET: f32 = 4.0;
pub const SAMPLE_ICON: f32 = 20.0;
pub const SAMPLE_HEADER: f32 = 20.0;
pub const SAMPLE_HEADER_TOP: f32 = 15.0;
pub const SAMPLE_HEADER_BOTTOM: f32 = 4.0;
pub const SAMPLE_SQUARE: f32 = 9.0;
pub const SAMPLE_SQUARE_R: f32 = 2.0;
pub const SAMPLE_CUSTOMIZE_TOP: f32 = 10.0;
pub const SAMPLE_ROWS: [&str; 7] = [
    "Search or ask",
    "New meeting note",
    "View all",
    "My Notes",
    "Platform Team",
    "Eng Leadership",
    "Customize sidebar",
];
pub const SAMPLE_EVENTS: [(&str, &str, bool); 4] = [
    ("Platform Standup", "9:30 – 9:45 AM", true),
    ("Sprint Planning", "10 – 11 AM", true),
    ("Interview: Backend Engineer", "1 – 2 PM", false),
    ("Eng Managers Sync", "4 – 4:30 PM", true),
];
pub const CALENDAR_LOGOS: [&str; 5] = [
    r##"<svg class="lucide lucide-calendar-days" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#4386e9" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M8 2v3" /> <path d="M16 2v3" /> <rect x="3" y="3" width="18" height="18" rx="2" /> <path d="M3 9h18" /> <path d="M8 13h.01" /> <path d="M12 13h.01" /> <path d="M16 13h.01" /> <path d="M8 17h.01" /> <path d="M12 17h.01" /> <path d="M16 17h.01" /> </svg>"##,
    r##"<svg class="lucide lucide-calendar-clock" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#41a481" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 2v3" /> <path d="M17 15.5v1.7l1 .625" /> <path d="M21 8.936V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3.935" /> <path d="M3 9h9.873" /> <path d="M8 2v3" /> <circle cx="17" cy="17" r="5" /> </svg>"##,
    r##"<svg class="lucide lucide-calendar-check" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ec725b" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M8 2v3" /> <path d="M16 2v3" /> <rect x="3" y="3" width="18" height="18" rx="2" /> <path d="M3 9h18" /> <path d="m9 15 2 2 4-4" /> </svg>"##,
    r##"<svg class="lucide lucide-calendar-range" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#8f72c6" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect x="3" y="3" width="18" height="18" rx="2" /> <path d="M16 2v3" /> <path d="M3 9h18" /> <path d="M8 2v3" /> <path d="M17 13h-6" /> <path d="M13 17H7" /> <path d="M7 13h.01" /> <path d="M17 17h.01" /> </svg>"##,
    r##"<svg class="lucide lucide-calendar-plus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#ce953e" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 18h6" /> <path d="M16 2v3" /> <path d="M19 15v6" /> <path d="M21 11.5V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8.3" /> <path d="M3 9h18" /> <path d="M8 2v3" /> </svg>"##,
];
pub const SETUP_BLUE: u32 = 0x2783de;
pub const SETUP_INK: u32 = 0xf3f9fd;
pub const SETUP_DISABLED: u32 = 0x494846;
pub const VOICE_X: f32 = 60.0;
pub const VOICE_Y: f32 = 132.0;
pub const VOICE_W: f32 = 400.0;
pub const VOICE_H: f32 = 952.0;
pub const VOICE_TOP: f32 = 32.0;
pub const VOICE_INSET: f32 = 22.0;
pub const VOICE_R: f32 = 12.0;
pub const VOICE_GAP: f32 = 18.0;
pub const VOICE_MARGIN: f32 = 26.0;
pub const VOICE_HEAD_GAP: f32 = 6.0;
pub const VOICE_HEAD_H: f32 = 24.0;
pub const VOICE_HEAD_X: f32 = 6.0;
pub const VOICE_AVATAR: f32 = 20.0;
pub const VOICE_LABEL: f32 = 90.0;
pub const VOICE_BAR: f32 = 12.0;
pub const VOICE_BAR_R: f32 = 4.0;
pub const VOICE_BODY_X: f32 = 32.0;
pub const VOICE_BODY_H: f32 = 17.0;
pub const VOICE_SPINE_Y: f32 = 28.0;
pub const VOICE_SPINE_B: f32 = 6.0;
pub const VOICE_SPINE_X: f32 = 15.0;
pub const VOICE_SPINE_W: f32 = 2.0;
pub const VOICE_SPINE_R: f32 = 1.0;
pub const VOICE_SPINE_ALPHA: f32 = 0.6;
pub const VOICE_LEVELS: [f32; 3] = [1.0, 0.8, 0.4];
pub const DIALOG_DESCRIPTION_PAD: f32 = 6.0;
pub const DIALOG_SECTION: &str = "Deleting this tab will delete # section.";
pub const DIALOG_SECTIONS: &str = "Deleting this tab will delete # sections.";
pub const DIALOG_MARGIN: f32 = 48.0;
pub const DIALOG_WIDTH: f32 = 324.0;
pub const DIALOG_PAD: f32 = 20.0;
pub const DIALOG_RADIUS: f32 = 12.0;
pub const DIALOG_FONT: f32 = 16.0;
pub const DIALOG_BUTTON_TOP: f32 = 8.0;
pub const DIALOG_BUTTON_RADIUS: f32 = 6.0;
pub const DIALOG_BUTTON_GAP: f32 = 1.0;
pub const DIALOG_SCALE: f32 = 0.97;
pub const DIALOG_UNDERLAY: u32 = 0x0f0f0fcc;
pub const DIALOG_RED_FILL: u32 = 0xe56458;
pub const DIALOG_RED_INK: u32 = 0xfdf6f6;
pub const DIALOG_RED: u32 = 0xe56458;
pub const DIALOG_RED_BORDER: u32 = 0xff685c3d;
pub const DIALOG_RED_HOVER: u32 = 0xff69601d;
pub const TRASH_VH: f32 = 50.0;
pub const TRASH_WIDTH: f32 = 414.0;
pub const TRASH_LIMIT: f32 = 20.0;
pub const TRASH_MORE: f32 = 200.0;
pub const TRASH_HEADER: f32 = 10.0;
pub const TRASH_FILTER_Y: f32 = 10.0;
pub const TRASH_FILTER_X: f32 = 12.0;
pub const TRASH_FILTER_GAP: f32 = 6.0;
pub const TRASH_ACTION_GAP: f32 = 4.0;
pub const TRASH_ACTION_ICON: f32 = 16.0;
pub const MENU_FIELD_HEIGHT: f32 = 28.0;
pub const MENU_FIELD_Y: f32 = 3.0;
pub const MENU_FIELD_X: f32 = 6.0;
pub const TRASH_EMPTY_WIDTH: f32 = 300.0;
pub const TRASH_EMPTY_GAP: f32 = 8.0;
pub const TRASH_ICON_GAP: f32 = 16.0;
pub const TRASH_RESULT_ICON: f32 = 20.0;
pub const TRASH_FOOT_END: f32 = 8.0;
pub const TRASH_FOOT_START: f32 = 10.0;
pub const TRASH_LINK_HEIGHT: f32 = 25.0;
pub const TRASH_INTRO: &str = "Some results may be in your deleted pages.";
pub const TRASH_LINK: &str = "Search deleted pages";
pub const TRASH_TITLE: &str = "Trash";
pub const TRASH_HINT: &str = "Search pages in Trash";
pub const TRASH_AUTHOR: &str = "Last edited by";
pub const TRASH_TEAM_HINT: &str = "Search teamspaces";
pub const TRASH_TEAMS: &str = "Teamspaces";
pub const TRASH_RESTORE: &str = "Restore";
pub const TRASH_CLEAR: &str = "Permanently delete";
pub const TRASH_NONE: &str = "No results";
pub const TRASH_MISS: &str = "No matches";
pub const TRASH_CHECK: &str = "Try checking for typos";
pub const DIALOG_CANCEL: &str = "Cancel";
pub const TRASH_BACK: &str = "Back";
pub const TRASH_CONFIRM: &str = "Are you sure you want to permanently delete this page?";
pub const TRASH_IN: &str = "In Trash";
pub const TRASH_DELETED: &str = "Deleted";
pub const SEARCH_SETTINGS: &str = "Search settings";
pub const SEARCH_KEEP: &str = "Persist filters across sessions";
pub const SEARCH_NEW: &str = "Open in new tab";
pub const SEARCH_COPY: &str = "Copy link";
pub const PILL_TITLE: &str = "Title only";
pub const PILL_PERSON: &str = "Created by";
pub const PILL_PAGE: &str = "In";
pub const PILL_ADD: &str = "Filter";
pub const PILL_DATE: &str = "Date";
pub const RESULT_COUNT: &str = "Search results ({count})";
pub const RESULT_LIMIT: &str = "Search results ({count}+)";
pub const RESULT_PAGES: &str = "Pages";
pub const RESULT_NONE: &str = "No results";
pub const RESULT_TRY: &str = "Try different search terms";
pub const RESULT_FILTERED: &str = "Try different search terms or filters";
pub const DATE_CLEAR: &str = "Clear";
pub const DATE_REMOVE: &str = "Remove";
pub const TOKEN_NONE: &str = "No results found";
pub const TOKEN_PAGES: &str = "Search pages";
pub const TOKEN_PEOPLE: &str = "Search people";
pub const SORT_OPTIONS: [&str; 5] = [
    "Best matches",
    "Last edited: Newest first",
    "Last edited: Oldest first",
    "Created: Newest first",
    "Created: Oldest first",
];
pub const DATE_QUICK: [&str; 3] = ["Today", "Last 7 days", "Last 30 days"];
pub const DATE_FIELDS: [&str; 2] = ["Created", "Last edited"];
pub const SEARCH_GLASS_START: f32 = 4.0;
pub const SEARCH_GLASS_END: f32 = 4.0;
pub const NEW_TAB_HINT: &str = "Open in new tab…";
pub const SEARCH_BLUR: f32 = 40.0;
pub const SEARCH_TINT: u32 = 0x202020e6;
pub const SEARCH_Y1: f32 = 24.0;
pub const SEARCH_BLUR1: f32 = 48.0;
pub const SEARCH_ALPHA1: f32 = 0.639;
pub const SEARCH_Y2: f32 = 4.0;
pub const SEARCH_BLUR2: f32 = 12.0;
pub const SEARCH_ALPHA2: f32 = 0.56;
pub const DRAG_ALPHA: f32 = 0.4;
pub const TIP_BG: u32 = 0x2c2c2b;
pub const DIVIDER_TIP_GAP: f32 = 10.0;
pub const ACTIONS_TIP_GAP: f32 = 10.0;
pub const ACTIONS_TIP_DELAY: f32 = 400.0;
pub const TIP_GAP: f32 = 6.0;
pub const ACTIONS_TIP: &str = "Page settings & actions";
pub const TIP_RADIUS: f32 = 6.0;
pub const TIP_Y: f32 = 5.0;
pub const TIP_X: f32 = 8.0;
pub const TIP_FONT: f32 = 12.0;
pub const TIP_LINE: f32 = 1.4;
pub const TIP_DELAY: f32 = 150.0;
pub const EMOJI_VECTOR_MIN: f32 = 32.0;
pub const PAGE_INSET: f32 = 96.0;
pub const HEADER_TOP: f32 = 80.0;
pub const HEADER_BOTTOM: f32 = 4.0;
pub const PAGE_COVER_VH: f32 = 30.0;
pub const COVER_COLORS: [u32; 4] = [0xeb5757, 0xf9bf52, 0x1c9ace, 0xffefe3];
pub const HEADER_AFTER_ICON: f32 = 8.0;
pub const HEADER_AFTER_COVER: f32 = 16.0;
pub const HEADER_ACTION_H: f32 = 28.0;
pub const HEADER_FADE: f32 = 100.0;
pub const PAGE_EMOJI: f32 = 78.0;
pub const PAGE_ICON_START: f32 = 8.0;
pub const PAGE_ICON_OVERLAP: f32 = 42.0;
pub const PAGE_PICK_GAP: f32 = 4.0;
pub const PAGE_PICK_W: f32 = 408.0;
pub const EMOJI_NAV_TOP: f32 = 8.0;
pub const EMOJI_NAV_BOTTOM: f32 = 10.0;
pub const EMOJI_NAV_X: f32 = 12.0;
pub const PAGE_UPLOAD: &str = "Upload";
pub const ADD_ICON: &str = "Add icon";
pub const ADD_COVER: &str = "Add cover";
pub const ADD_COMMENT: &str = "Add comment";
pub const PAGE_EMOJI_TAB: &str = "Emoji";
pub const PAGE_CUSTOM_TAB: &str = "Upload";
pub const PAGE_ICONS_TAB: &str = "Icons";
pub const PAGE_RANDOM: &str = "Random";
pub const PAGE_REMOVE: &str = "Remove";
pub const MEDIA_HEIGHT: f32 = 390.0;
pub const MEDIA_FILTER_MT: f32 = 4.0;
pub const MEDIA_FILTER_MB: f32 = 10.0;
pub const MEDIA_ACTION_GAP: f32 = 6.0;
pub const MEDIA_CELL_R: f32 = 4.0;
pub const MEDIA_CELL: f32 = 32.0;
pub const MEDIA_EMOJI: f32 = 24.0;
pub const MEDIA_HAND_FONT: f32 = 20.0;
pub const MEDIA_ACTION: f32 = 28.0;
pub const MEDIA_HAND_PAD: f32 = 4.0;
pub const MEDIA_VIEW_MAX: f32 = 305.0;
pub const MEDIA_VIEW_PB: f32 = 6.0;
pub const MEDIA_NAV_ICON: f32 = 22.0;
pub const MEDIA_HANDS: &[&str] = &["✋", "✋🏻", "✋🏼", "✋🏽", "✋🏾", "✋🏿"];
pub const MEDIA_HAND: &str = "Select skin tone";
pub const MEDIA_COLOR: &str = "Select icon color";
pub const MEDIA_ASK: &str = "Ask every time";
pub const MEDIA_COLOR_COLS: f32 = 5.0;
pub const MEDIA_SWATCH: f32 = 22.0;
pub const MEDIA_COLOR_PAD: f32 = 4.0;
pub const MEDIA_COLOR_GAP: f32 = 4.0;
pub const MEDIA_VARIANT_PAD: f32 = 2.0;
pub const MEDIA_VARIANT_GAP: f32 = 1.0;
pub const MEDIA_PALETTE: &[(&str, &str, u32, u32)] = &[
    ("gray", "Default", 0xD3D3D3, 0x55534E),
    ("lightgray", "Light Gray", 0x7F7F7F, 0xA6A299),
    ("brown", "Brown", 0xAA755F, 0x9F6B53),
    ("yellow", "Yellow", 0xCA8E1B, 0xCB912F),
    ("orange", "Orange", 0xD87620, 0xd9730d),
    ("green", "Green", 0x2D9964, 0x448361),
    ("blue", "Blue", 0x2E7CD1, 0x337ea9),
    ("purple", "Purple", 0x8D5BC1, 0x9065B0),
    ("pink", "Pink", 0xC94079, 0xC14C8A),
    ("red", "Red", 0xCD4945, 0xD44C47),
];
pub const EMOJI_HALF_LIFE_MS: u64 = 604800000;
pub const EMOJI_FREQUENCY: i64 = 100;
pub const FLY_LIBRARY: &str = "Open in Library";
pub const FLY_LIBRARY_H: f32 = 28.0;
pub const FLY_LIBRARY_X: f32 = 12.0;
pub const FLY_LIBRARY_TOP: f32 = 8.0;
pub const FLY_LIBRARY_BOTTOM: f32 = 12.0;
pub const FLY_FADE: f32 = 34.0;
pub const FLY_FADE_RAMP: f32 = 20.0;
pub const FLY_QUERY_PAD: f32 = 4.0;
pub const FLY_CLOSE_MS: f32 = 250.0;
pub const FLY_OPEN_MS: f32 = 250.0;
pub const FLY_GAP: f32 = 16.0;
pub const FLY_BUTTON: f32 = 30.0;
pub const FLY_LIST_H: f32 = 178.0;
pub const FLY_FOOT: f32 = 8.0;
pub const FLY_INSET: f32 = 4.0;
pub const FLY_GAP_Y: f32 = 4.0;
pub const FLY_QUERY_MS: f32 = 200.0;
pub const FLY_TOP: f32 = 8.0;
pub const FLY_WIDTH: f32 = 300.0;
pub const FLY_EMPTY_TOP: f32 = 12.0;
pub const FLY_EMPTY_END: f32 = 8.0;
pub const FLY_EMPTY_H: f32 = 80.0;
pub const FLY_EMPTY_GAP: f32 = 4.0;
pub const FLY_CHUNK: usize = 25;
pub const FLY_MAX_RESULTS: usize = 100;
pub const SECTION_WIDTH: f32 = 220.0;
pub const SECTION_GAP: f32 = 2.0;
pub const SECTION_LIMITS: &[usize] = &[5, 10, 15, 20, 50, 100];
pub const FLY_VIEW: &str = "View all";
pub const FLY_SEARCH: &str = "Search…";
pub const FLY_NONE: &str = "No search results";
pub const SEC_MANUAL: &str = "Manual";
pub const SEC_EDITED: &str = "Last edited";
pub const SEC_SORT: &str = "Sort";
pub const SEC_SHOW: &str = "Show";
pub const SEC_ITEMS: &str = "{limit} items";
pub const SEC_UP: &str = "Move up";
pub const SEC_DOWN: &str = "Move down";
pub const SEC_MOVE: &str = "Move to tab";
pub const SEC_NEW: &str = "New tab";
pub const SEC_REMOVE: &str = "Remove section";
pub const PICK_GAP: f32 = 3.0;
pub const PICK_H: f32 = 356.0;
pub const PICK_W: f32 = 408.0;
pub const PICK_INSETS: f32 = 24.0;
pub const PICK_CELL: f32 = 32.0;
pub const PICK_COLS: f32 = 12.0;
pub const PICK_ICON: f32 = 24.0;
pub const PICK_BOTTOM: f32 = 2.0;
pub const PICK_START: f32 = 2.0;
pub const PICK_TITLE: f32 = 20.0;
pub const PICK_LABEL: &str = "Icon";
pub const PICK_FILTER: &str = "Filter…";
pub const PICK_EMPTY: &str = "No results";
pub const PICK_RECENT: &str = "Recent";
pub const SIDE_NAME_WIDTH: f32 = 280.0;
pub const SIDE_NAME_PAD: f32 = 8.0;
pub const SIDE_DRAG_ALPHA: f32 = 0.7;
pub const SIDE_NAME_GAP: f32 = 8.0;
pub const SIDE_NAME_H: f32 = 28.0;
pub const SIDE_PRESET_WIDTH: f32 = 280.0;
pub const SIDE_MAX_TABS: usize = 6;
pub const SIDE_NAME_MAX: usize = 150;
pub const SIDE_PAGE_LIMIT: usize = 10;
pub const NAV_HOME: &str = "Home";
pub const NAV_CHAT: &str = "Chat";
pub const NAV_MEETINGS: &str = "Meetings";
pub const NAV_RECENTS: &str = "Recents";
pub const NAV_FAVORITES: &str = "Favorites";
pub const NAV_PRIVATE: &str = "Private";
pub const NAV_UPCOMING: &str = "Upcoming events";
pub const NAV_NOTES: &str = "Meeting Notes";
pub const NAV_CHATS: &str = "Chats";
pub const NAV_RENAME: &str = "Rename";
pub const NAV_SHOW_NAMES: &str = "Show tab names";
pub const NAV_HIDE_NAMES: &str = "Hide tab names";
pub const NAV_CUSTOMIZE: &str = "Customize sidebar";
pub const NAV_BLANK: &str = "Blank tab";
pub const NAV_SEARCH_TABS: &str = "Search presets…";
pub const NAV_PRESETS: &str = "Notion presets";
pub const NAV_CREATE: &str = "Create";
pub const NAV_DELETE: &str = "Delete tab";
pub const NAV_CONFIRM: &str = "Delete “{tabName}” tab?";
pub const NAV_ADD: &str = "Add tab";
pub const NAV_NEW: &str = "New tab";
pub const NAV_NAME: &str = "Tab name";
pub const NAV_DONE: &str = "Done";
pub const NAV_ADD_SECTION: &str = "Add section";
pub const NAV_SEARCH_SECTIONS: &str = "Search sections…";
pub const NAV_PAGES: &str = "Pages";
pub const DIVIDER_MS: f32 = 300.0;
pub const APPEARANCE_WIDTH: f32 = 300.0;
pub const MORE_WIDTH: f32 = 280.0;
pub const FONT_DEFAULT: f32 = 24.0;
pub const FONT_SERIF: f32 = 25.0;
pub const FONT_MONO: f32 = 26.0;
pub const SIDE_ROW_MS: f32 = 150.0;
pub const SIDE_ROW_RADIUS: f32 = 6.0;
pub const SIDE_ROW_PAD: f32 = 8.0;
pub const SIDE_TOP: f32 = 40.0;
pub const SIDE_TOP_END: f32 = 8.0;
pub const SIDE_SEARCH_Y: f32 = 6.0;
pub const SIDE_SEARCH_X: f32 = 12.0;
pub const SIDE_SEARCH_RADIUS: f32 = 8.0;
pub const SIDE_SEARCH_START: f32 = 8.0;
pub const SIDE_SEARCH_END: f32 = 6.0;
pub const SIDE_TAB_Y: f32 = 6.0;
pub const SIDE_TAB_START: f32 = 8.0;
pub const SIDE_TAB_END: f32 = 12.0;
pub const SIDE_TAB_GAP: f32 = 2.0;
pub const SIDE_TAB_ICON: f32 = 22.0;
pub const SIDE_TAB_DIM: f32 = 0.5;
pub const SIDE_TAB_HEIGHT: f32 = 32.0;
pub const SIDE_TAB_RADIUS: f32 = 8.0;
pub const SIDE_TAB_MS: f32 = 200.0;
pub const WORKSPACE_GAP: f32 = 2.0;
pub const WORKSPACE_HEIGHT: f32 = 44.0;
pub const WORKSPACE_PAD: f32 = 8.0;
pub const ACTIONS_WIDTH: f32 = 256.0;
pub const ACTIONS_HEIGHT: f32 = 80.0;
pub const TREE_FONT: f32 = 14.0;
pub const TREE_HEIGHT: f32 = 30.0;
pub const TREE_SLOT: f32 = 22.0;
pub const TREE_ICON_HEIGHT: f32 = 18.0;
pub const TREE_GAP: f32 = 8.0;
pub const CODE_PAD_Y: f32 = 24.0;
pub const CODE_RADIUS: f32 = 10.0;
pub const CODE_PAD_X: f32 = 22.0;
pub const CODE_PERCENT: f32 = 85.0;
pub const CODE_TAB: f32 = 2.0;
pub const CODE_BAR_TOP: f32 = 4.0;
pub const CODE_BAR_RIGHT: f32 = 4.0;
pub const LANG_WIDTH: f32 = 240.0;
pub const LANG_VH: f32 = 50.0;
pub const FADE_MS: f32 = 200.0;
pub const POPUP_SCALE: f32 = 0.96;
pub const POPUP_GUTTER: f32 = 24.0;
pub const POPUP_VH: f32 = 70.0;
pub const POPUP_RADIUS: f32 = 10.0;
pub const MENU_PAD: f32 = 4.0;
pub const MENU_GAP: f32 = 1.0;
pub const CAPTION_TOP: f32 = 6.0;
pub const CAPTION_BOTTOM: f32 = 8.0;
pub const CAPTION_FONT: f32 = 12.0;
pub const CAPTION_WEIGHT: f32 = 500.0;
pub const MENU_LINE_PCT: f32 = 120.0;
pub const MENU_FONT: f32 = 14.0;
pub const MENU_ROW: f32 = 28.0;
pub const MENU_CAPTION_ROW: f32 = 45.0;
pub const MENU_INSET: f32 = 8.0;
pub const MENU_ICON_GAP: f32 = 8.0;
pub const MENU_RADIUS: f32 = 6.0;
pub const POPUP_SHADOWS: [(f32, f32, f32, f32, u32); 3] = [
    (0., 0., 0., 1., 0x383836ff),
    (0., 14., 28., -6., 0x19191933),
    (0., 2., 4., -1., 0x1919191e),
];
pub const CARD_BAR_SHADOWS: [(f32, f32, f32, f32, u32); 2] =
    [(0., 0., 0., 1., 0x383836ff), (0., 4., 12., -2., 0x19191914)];
pub const INBOX_SHADOWS: [(f32, f32, f32, f32, u32); 2] = [
    (0., 14., 28., -6., 0x19191933),
    (0., 2., 4., -1., 0x1919191e),
];
pub const LIGHT_INBOX_SHADOWS: [(f32, f32, f32, f32, u32); 2] =
    [(0., 20., 24., 0., 0x1919190d), (0., 5., 8., 0., 0x19191907)];
pub const LIGHT_CARD_BAR_SHADOWS: [(f32, f32, f32, f32, u32); 3] = [
    (0., 8., 12., 0., 0x19191907),
    (0., 2., 6., 0., 0x19191907),
    (0., 0., 0., 1., 0x2a1c0012),
];
pub const LIGHT_POPUP_SHADOWS: [(f32, f32, f32, f32, u32); 3] = [
    (0., 20., 24., 0., 0x1919190d),
    (0., 5., 8., 0., 0x19191907),
    (0., 0., 0., 1., 0x2a1c0012),
];
pub const LIGHT_DIALOG_SHADOWS: [(f32, f32, f32, f32, u32); 3] = [
    (0., 24., 48., 0., 0x1919193d),
    (0., 4., 12., 0., 0x19191924),
    (0., 0., 0., 1., 0x2a1c0012),
];
pub const LANG_HINT: &str = "Search for a language…";
pub const DEFAULT_LANGUAGE: &str = "JavaScript";
pub const MEDIA_SECTION: &str = "Media";
pub const CODE_BG: u32 = 0xfcfcfc08;
pub const SYNTAX_COMMENT: u32 = 0x998066;
pub const LIGHT_SYNTAX_COMMENT: u32 = 0x708090;
pub const SYNTAX_NUMBER: u32 = 0xd1949e;
pub const LIGHT_SYNTAX_NUMBER: u32 = 0x990055;
pub const SYNTAX_STRING: u32 = 0xbde052;
pub const LIGHT_SYNTAX_STRING: u32 = 0x669900;
pub const SYNTAX_OPERATOR: u32 = 0xf5b83d;
pub const LIGHT_SYNTAX_OPERATOR: u32 = 0xee9900;
pub const SYNTAX_KEYWORD: u32 = 0x66a2cc;
pub const LIGHT_SYNTAX_KEYWORD: u32 = 0x0077aa;
pub const LANGUAGES: &[&str] = &[
    "ABAP",
    "ABC",
    "Agda",
    "Arduino",
    "ASCII Art",
    "Assembly",
    "Bash",
    "BASIC",
    "BNF",
    "C",
    "C#",
    "C++",
    "Clojure",
    "CoffeeScript",
    "Rocq",
    "CSS",
    "Dart",
    "Dhall",
    "Diff",
    "Docker",
    "EBNF",
    "Elixir",
    "Elm",
    "Erlang",
    "F#",
    "Flow",
    "Fortran",
    "Gherkin",
    "GLSL",
    "Go",
    "GraphQL",
    "Groovy",
    "Haskell",
    "HCL",
    "HTML",
    "Idris",
    "Java",
    "JavaScript",
    "JSON",
    "Julia",
    "Kotlin",
    "LaTeX",
    "Less",
    "Lisp",
    "LiveScript",
    "LLVM IR",
    "Lua",
    "Makefile",
    "Markdown",
    "Markup",
    "MATLAB",
    "Mathematica",
    "Mermaid",
    "Nix",
    "Notion Formula",
    "Objective-C",
    "OCaml",
    "Pascal",
    "Perl",
    "PHP",
    "Plain Text",
    "PowerShell",
    "Prolog",
    "Protobuf",
    "PureScript",
    "Python",
    "R",
    "Racket",
    "Reason",
    "Ruby",
    "Rust",
    "Sass",
    "Scala",
    "Scheme",
    "SCSS",
    "Shell",
    "Smalltalk",
    "Solidity",
    "SQL",
    "Swift",
    "TOML",
    "TypeScript",
    "VB.Net",
    "Verilog",
    "VHDL",
    "Visual Basic",
    "WebAssembly",
    "XML",
    "YAML",
];
pub const CODE_FENCES: &[&str] = &["```", "´´´", "｀｀｀"];
pub const PAGE_LINK_WIDTH: f32 = 460.0;
pub const PAGE_LINK_VH: f32 = 40.0;
pub const PAGE_LINK_HINT: &str = "Search for a page…";
pub const ANCESTORS_WIDTH: f32 = 240.0;
pub const RENAME_WIDTH: f32 = 380.0;
pub const RENAME_Y: f32 = 4.0;
pub const RENAME_X: f32 = 8.0;
pub const RENAME_FONT: f32 = 14.0;
pub const RENAME_LINE: f32 = 20.0;
pub const RENAME_INPUT_Y: f32 = 4.0;
pub const RENAME_INPUT_X: f32 = 10.0;
pub const RENAME_RADIUS: f32 = 4.0;
pub const TREE_TOP: f32 = 5.0;
pub const TREE_START: f32 = 8.0;
pub const TREE_INDENT: f32 = 8.0;
pub const TREE_PLACEHOLDER_PAD: f32 = 16.0;
pub const TREE_TOGGLE: f32 = 20.0;
pub const TREE_ARROW: f32 = 12.0;
pub const TREE_ADD_TIP: &str = "Add a page inside";
pub const TREE_MORE_TIP: &str = "Delete, duplicate, and more…";
pub const TREE_FAVORITE_TIP: &str = "Remove, rename, and more…";
pub const TREE_NOTES_TIP: &str = "Copy, move, and more…";
pub const TREE_ACTION_GAP: f32 = 2.0;
pub const TREE_ACTION_PAD: f32 = 3.0;
pub const TREE_ACTION_SIZE: f32 = 20.0;
pub const TREE_ACTION_RADIUS: f32 = 4.0;
pub const TREE_ACTION_MARGIN: f32 = 4.0;
pub const CRUMB_LIMIT: f32 = 2.0;
pub const CRUMB_PARENT_MAX: f32 = 160.0;
pub const CRUMB_MAX: f32 = 240.0;
pub const CRUMB_PAD_Y: f32 = 2.0;
pub const CRUMB_START: f32 = 3.0;
pub const CRUMB_END: f32 = 5.0;
pub const NO_SUBPAGES: &str = "No pages inside";
pub const PRIVATE_ROOT: &str = "Private";
pub const TREE_ACTIONS: &[(&str, &str, &str, &str)] = &[
    ("organization", "addtoFavorites", "Add to Favorites", "star"),
    (
        "organization",
        "removefromFavorites",
        "Remove from Favorites",
        "star",
    ),
    (
        "organization",
        "removeFromRecents",
        "Remove from Recents",
        "nav-hide",
    ),
    ("primary", "copyLinkNavigableType", "Copy link", "link"),
    ("primary", "duplicate", "Duplicate", "duplicate"),
    ("primary", "rename", "Rename", "rename"),
    ("primary", "moveTo", "Move to", "sec-move"),
    ("primary", "moveToTrash", "Move to Trash", "trash"),
    ("navigation", "openInNewTab", "Open in new tab", "new-tab"),
    (
        "navigation",
        "openInNewWindow",
        "Open in new window",
        "new-window",
    ),
];
pub const DISCUSSION_BREAKPOINT: f32 = 1150.0;
pub const BLOCK_LINK_KEY: &str = "alt+shift+l";
pub const BLOCK_LINK_HINT: &str = "Alt+Shift+L";
pub const BLOCK_LINK: &str = "Copy link to block";
pub const COLOR_TEXT: &str = "Text color";
pub const COLOR_BACK: &str = "Background color";
pub const COLOR_LAST: &str = "Last used";
pub const COLOR_REPEAT: &str = "Highlight";
pub const BLOCK_HALO_MS: f32 = 750.0;
pub const BLOCK_EXTENSION_WIDTH: f32 = 220.0;
pub const COLOR_SIZE: f32 = 26.0;
pub const COLOR_FONT: f32 = 16.0;
pub const COLOR_RADIUS: f32 = 6.0;
pub const COLOR_ACTIVE_BORDER: f32 = 2.0;
pub const COLOR_BORDER: f32 = 1.0;
pub const COLOR_RECENT_LIMIT: f32 = 5.0;
pub fn colorable(kind: crate::workspace::Kind) -> bool {
    use crate::workspace::Kind::*;
    matches!(
        kind,
        Text | Todo(_)
            | Bullet
            | Numbered
            | Toggle(_)
            | Quote
            | Page
            | Heading
            | Subheading
            | Heading3
            | Heading4
            | Callout
            | Contents
    )
}
pub const CALLOUT_DEFAULT_ICON: &str = "💡";
pub const CALLOUT_DEFAULT_COLOR: usize = 11;
pub const CALLOUT_HINT: &str = "Type something…";
pub const CALLOUT_EDIT: &str = "Edit icon";
pub const CALLOUT_ADD: &str = "Add icon";
pub const CALLOUT_MENU_WIDTH: f32 = 408.0;
pub const CALLOUT_MENU_HEIGHT: f32 = 356.0;
pub const DEFAULT_HIGHLIGHT: usize = 14;
pub const COLOR_NAMES: [&str; 20] = [
    "Default text",
    "Gray text",
    "Brown text",
    "Orange text",
    "Yellow text",
    "Green text",
    "Blue text",
    "Purple text",
    "Pink text",
    "Red text",
    "Default background",
    "Gray background",
    "Brown background",
    "Orange background",
    "Yellow background",
    "Green background",
    "Blue background",
    "Purple background",
    "Pink background",
    "Red background",
];
pub const BLOCK_TINTS: &[(u32, u32, u32)] = &[
    (0x7d7a75, 0xffffeb1a, 0x5f5e59),
    (0x9f765a, 0xffb18131, 0x6d5340),
    (0xd27b2d, 0xff934b47, 0x88522f),
    (0xcb9434, 0xffcd4b3d, 0x836426),
    (0x50946e, 0x6cffac28, 0x37674c),
    (0x387dc9, 0x439bff3d, 0x355f8b),
    (0x9a6bb4, 0xc87dff33, 0x674d7b),
    (0xc14c8a, 0xff67b13b, 0x7b4760),
    (0xcf5148, 0xff685c3d, 0x924943),
];
pub const BLOCK_MANAGE: [&str; 4] = [BLOCK_LINK, TABLE_DUP, BLOCK_MOVE, TABLE_DELETE];
pub const COMMENT_PADDING: f32 = 6.0;
pub const COMMENT_GAP: f32 = 4.0;
pub const DISCUSSION_RAIL: f32 = 372.0;
pub const THREAD_WIDTH: f32 = 308.0;
pub const THREAD_RADIUS: f32 = 10.0;
pub const THREAD_PAD: f32 = 12.0;
pub const THREAD_GAP: f32 = 6.0;
pub const THREAD_MS: f32 = 200.0;
pub const THREAD_OPEN_SHIFT: f32 = 20.0;
pub const THREAD_HOVER_SHIFT: f32 = 5.0;
pub const THREAD_OFFSET: f32 = 4.0;
pub const DRAFT_WIDTH: f32 = 470.0;
pub const DRAFT_TOP: f32 = 9.0;
pub const THREAD_POPUP: f32 = 420.0;
pub const THREAD_MIN: f32 = 100.0;
pub const THREAD_MAX_VH: f32 = 50.0;
pub const THREAD_FILL: [u32; 4] = [0xffcb001f, 0xffcb003d, 0xffcb005c, 0xffcb007a];
pub const THREAD_LINE: [u32; 4] = [0xffcb0059, 0xffcb00ff, 0xffcb00ff, 0xffcb00ff];
pub const THREAD_HOVERED: u32 = 0x202020;
pub const THREAD_SELECTED: u32 = 0x252525;
pub const THREAD_REPLY: &str = "Reply";
pub const THREAD_RESOLVE: &str = "Resolve";
pub const THREAD_REOPEN: &str = "Reopen";
pub const THREAD_EDIT: &str = "Edit";
pub const THREAD_DELETE: &str = "Delete";
pub const THREAD_CONFIRM: &str = "Delete this comment?";
pub const THREAD_DISCARD: &str = "Discard";
pub const THREAD_EDIT_PROMPT: &str = "Do you want to discard this edit?";
pub const THREAD_REPLY_PROMPT: &str = "Do you want to discard this reply?";
pub const THREAD_DRAFT_PROMPT: &str = "Do you want to discard the comment?";
pub const THREAD_RETURN: &str = "Return to draft";
pub const THREAD_COMMENT: &str = "Comment";
pub const THREAD_ACTIONS: &str = "Comment actions";
pub const THREAD_TITLE: &str = "Discussion";
pub const THREAD_CLOSE: &str = "Close";
pub const THREAD_ORPHAN: &str = "Original content deleted";
pub const ACTIONS_GAP: f32 = 12.0;
pub const EXTENSION_OPEN_MS: f32 = 120.0;
pub const EXTENSION_CLOSE_MS: f32 = 100.0;
pub const EXTENSION_AIM_MS: f32 = 150.0;
pub const FONT_LABEL_GAP: f32 = 4.0;
pub const FONT_SAMPLE_H: f32 = 25.0;
pub const FONT_SAMPLE_PAD: f32 = 6.0;
pub const FONT_TIP_MS: f32 = 80.0;
pub const FONT_ROW_PAD: f32 = 8.0;
pub const FONT_DEFAULT_TOP: f32 = -2.0;
pub const FONT_SERIF_LINE: f32 = 21.0;
pub const FONT_MONO_TOP: f32 = -3.0;
pub const FONT_MONO_TRACK: f32 = -1.0;
pub const INLINE_WIDTH: f32 = 240.0;
pub const SWITCH_PAD: f32 = 2.0;
pub const SWITCH_HEIGHT: f32 = 18.0;
pub const SWITCH_WIDTH: f32 = 30.0;
pub const SWITCH_SHIFT: f32 = 16.0;
pub const SWITCH_BG_MS: f32 = 200.0;
pub const SWITCH_KNOB_MS: f32 = 200.0;
pub const MENU_INPUT_PAD: f32 = 8.0;
pub const PILL_TINT: u32 = 0x439bff3d;
pub const TRASH_FOOT_TINT: u32 = 0x298bfd10;
pub const SUGGEST_LIGHT_LABEL: u32 = 0x83abe1;
pub const SUGGEST_LIGHT_CLOSE: u32 = 0x83abe1;
pub const SUGGEST_DARK_LABEL: u32 = 0x355f8b;
pub const SUGGEST_DARK_CLOSE: u32 = 0x387dc9;
pub const TODO_LIGHT_ON: u32 = 0x2783de;
pub const SWITCH_ON: u32 = 0x2783de;
pub const FONT_SELECTED: u32 = 0x2783de;
pub const MENU_SELECTED_ICON: u32 = 0x2783de;
pub const SWITCH_OFF: u32 = 0xcaccce4c;
pub const MATCH_MIN: i64 = 25;
pub const MATCH_EXACT: i64 = 1000000;
pub const MATCH_PREFIX: i64 = 100000;
pub const MATCH_WORD: i64 = 10000;
pub const MATCH_PART: i64 = 1000;
pub const MATCH_SIMPLE: i64 = 950;
pub const MATCH_SEQUENCE: i64 = 900;
pub const ACTION_LOCKED: &str = "This page must be unlocked first";
pub const ACTION_UNAVAILABLE: &str = "Unavailable while offline";
pub const ACTION_EMPTY: &str = "No results";
pub const ACTION_METADATA: &str = "Last edited";
pub const ACTION_FONTS: &str = "Font style";
pub const ACTION_APPEARANCE: &str = "Appearance";
pub const ACTION_PRESENT_HINT: &str = "Present this page as a slide deck.";
pub const ACTION_PRESENT_TIP: &str = "Use dividers to separate slides.";
pub const FONT_TOOLTIPS: [&str; 3] = [
    "The default sans-serif workhorse",
    "Good for publishing",
    "Good for drafting and notes",
];
pub const THREAD_SHORTCUT: &str = "Ctrl+Shift+M";
pub const HIGHLIGHT_HINT: &str = "Ctrl+Shift+H";
pub const FORMAT_TURN: &str = "Turn into";
pub const FORMAT_LINK: &str = "Add link";
pub const FORMAT_COLOR: &str = "Text color";
pub const FORMAT_REACT: &str = "React to selected text";
pub const FORMAT_EQUATION: &str = "Mark as equation";
pub const FORMAT_BOLD: &str = "Bold";
pub const FORMAT_ITALIC: &str = "Italicize";
pub const FORMAT_UNDERLINE: &str = "Underline";
pub const FORMAT_STRIKE: &str = "Strike-through";
pub const FORMAT_CODE: &str = "Mark as code";
pub const FORMAT_BOLD_KEY: &str = "Ctrl+B";
pub const FORMAT_ITALIC_KEY: &str = "Ctrl+I";
pub const FORMAT_UNDERLINE_KEY: &str = "Ctrl+U";
pub const FORMAT_STRIKE_KEY: &str = "Ctrl+Shift+X";
pub const FORMAT_CODE_KEY: &str = "Ctrl+E";
pub const FORMAT_LINK_KEY: &str = "Ctrl+K";
pub const FORMAT_EQUATION_KEY: &str = "Ctrl+Shift+E";
pub const FORMAT_SUGGEST_KEY: &str = "Ctrl+Shift+Alt+X";
pub const FORMAT_SUGGEST_ON: &str = "Suggest edits";
pub const FORMAT_SUGGEST_OFF: &str = "Turn off suggesting";
pub const PAGE_ACTIONS: &[crate::page_menu::Spec] = &[
    (
        crate::page_menu::Command::Link,
        "primary",
        "Copy link",
        "link",
        "Ctrl+L",
        "Copy link",
    ),
    (
        crate::page_menu::Command::Contents,
        "primary",
        "Copy page contents",
        "page-clipboard",
        "",
        "Copy page contents",
    ),
    (
        crate::page_menu::Command::Duplicate,
        "primary",
        "Duplicate",
        "duplicate",
        "Ctrl+D",
        "Duplicate",
    ),
    (
        crate::page_menu::Command::Move,
        "primary",
        "Move to",
        "sec-move",
        "Ctrl+Shift+P",
        "Move to",
    ),
    (
        crate::page_menu::Command::History,
        "primary",
        "Version history",
        "page-stack",
        "",
        "Version history edits updates",
    ),
    (
        crate::page_menu::Command::Updates,
        "primary",
        "Updates & analytics",
        "nav-recents",
        "",
        "Updates & analytics edits",
    ),
    (
        crate::page_menu::Command::Layout,
        "appearance",
        "Appearance & layout",
        "page-format",
        "",
        "Appearance & layout",
    ),
    (
        crate::page_menu::Command::Notify,
        "collaboration",
        "Notify me",
        "page-bell",
        "",
        "Notify me",
    ),
    (
        crate::page_menu::Command::Offline,
        "collaboration",
        "Available offline",
        "page-local",
        "",
        "Available offline",
    ),
    (
        crate::page_menu::Command::Lock,
        "lock and trash",
        "Lock page",
        "page-lock",
        "",
        "Lock page",
    ),
    (
        crate::page_menu::Command::Trash,
        "lock and trash",
        "Move to Trash",
        "trash",
        "",
        "Move to Trash",
    ),
    (
        crate::page_menu::Command::More,
        "overflow",
        "More",
        "fly-more",
        "",
        "More",
    ),
    (
        crate::page_menu::Command::Present,
        "more",
        "Present",
        "page-play",
        "Ctrl+Alt+P",
        "Present",
    ),
    (
        crate::page_menu::Command::Undo,
        "more",
        "Undo",
        "page-undo",
        "Ctrl+Z",
        "Undo",
    ),
    (
        crate::page_menu::Command::Import,
        "more",
        "Import",
        "page-import",
        "",
        "Import",
    ),
    (
        crate::page_menu::Command::Export,
        "more",
        "Export",
        "page-export",
        "",
        "Export",
    ),
    (
        crate::page_menu::Command::DefaultFont,
        "fonts",
        "Default",
        "page-default",
        "",
        "Font Default",
    ),
    (
        crate::page_menu::Command::Serif,
        "fonts",
        "Serif",
        "page-serif",
        "",
        "Font Serif",
    ),
    (
        crate::page_menu::Command::Mono,
        "fonts",
        "Mono",
        "page-mono",
        "",
        "Font Mono",
    ),
    (
        crate::page_menu::Command::Small,
        "toggles",
        "Small text",
        "page-small",
        "",
        "Font Small Text",
    ),
    (
        crate::page_menu::Command::Wide,
        "toggles",
        "Full width",
        "page-wide",
        "",
        "Full width",
    ),
    (
        crate::page_menu::Command::ContentsList,
        "toggles",
        "Table of contents",
        "page-contents",
        "",
        "Table of contents",
    ),
    (
        crate::page_menu::Command::Discussions,
        "toggles",
        "Page discussions",
        "page-discussions",
        "",
        "Page discussions",
    ),
    (
        crate::page_menu::Command::Inline,
        "toggles",
        "Inline comments",
        "page-discussions",
        "",
        "Inline comments",
    ),
    (
        crate::page_menu::Command::Default,
        "inline",
        "Default",
        "",
        "",
        "Default",
    ),
    (
        crate::page_menu::Command::Minimal,
        "inline",
        "Minimal",
        "",
        "",
        "Minimal",
    ),
];
pub const TURN_INTO: &[(&str, &str)] = &[
    ("ctrl+shift+0", "text"),
    ("ctrl+shift+1", "header"),
    ("ctrl+shift+2", "sub_header"),
    ("ctrl+shift+3", "sub_sub_header"),
    ("ctrl+shift+4", "to_do"),
    ("ctrl+shift+5", "bulleted_list"),
    ("ctrl+shift+6", "numbered_list"),
    ("ctrl+shift+7", "toggle"),
    ("ctrl+shift+8", "code"),
    ("ctrl+shift+9", "page"),
];
pub const SLASH_TRIGGERS: &[&str] = &["/", "／"];
pub const SLASH_EXCLUDED: &[&str] = &["http:", "http:/", "https:", "https:/"];
pub const SLASH_SHIFT: f32 = 11.0;
pub const SLASH_MISSES: usize = 3;
pub const SLASH_ROW: f32 = 32.0;
pub const SLASH_RULE: f32 = 2.0;
pub const SLASH_KEY_FONT: f32 = 12.0;
pub const SLASH_KEY_PAD: f32 = 2.0;
pub const SLASH_HINT: &str = "Type to search";
pub const ADD_HINT: &str = "Type to filter…";
pub const SLASH_FILTERED: &str = "Filtered results";
pub const SLASH_WIDTH: f32 = 324.0;
pub const GRIP_MENU_GAP: f32 = 5.0;
pub const BLOCK_WIDTH: f32 = 265.0;
pub const ADD_MENU_GAP: f32 = 8.0;
pub const SLASH_GAP: f32 = 12.0;
pub const SLASH_MAX_HEIGHT: f32 = 448.0;
pub const SLASH_HEIGHT_PERCENT: f32 = 40.0;
pub const SLASH_CLOSE: &str = "Close menu";
pub const SLASH_BASIC: &str = "Basic blocks";
pub const SLASH_SUGGESTED: &str = "Suggested";
pub const H1_EM: f32 = 1.875;
pub const H2_EM: f32 = 1.5;
pub const H3_EM: f32 = 1.25;
pub const H4_EM: f32 = 1.125;
pub const HEADING_LINE: f32 = 1.3;
pub const H1_TOP: f32 = 30.0;
pub const H2_TOP: f32 = 26.0;
pub const H3_TOP: f32 = 22.0;
pub const H4_TOP: f32 = 18.0;
pub const CALLOUT_RADIUS: f32 = 10.0;
pub const CALLOUT_BORDER: f32 = 1.0;
pub const CALLOUT_PADDING: f32 = 12.0;
pub const CALLOUT_ICON: f32 = 24.0;
pub const CALLOUT_MIN: f32 = 32.0;
pub const CALLOUT_H1_SMALL: f32 = 15.0;
pub const CALLOUT_H1: f32 = 17.0;
pub const CALLOUT_H2_SMALL: f32 = 11.5;
pub const CALLOUT_H2: f32 = 13.0;
pub const CALLOUT_H3_SMALL: f32 = 9.5;
pub const CALLOUT_H3: f32 = 10.5;
pub const CALLOUT_Y_SMALL: f32 = 6.5;
pub const CALLOUT_Y: f32 = 7.5;
pub const DROP_ONTO_INSET: f32 = 7.0;
pub const DROP_SHORT: f32 = 50.0;
pub const DROP_EDGE: f32 = 25.0;
pub const DROP_LEFT: f32 = 30.0;
pub const DROP_LINE: f32 = 4.0;
pub const DROP_COLOR: u32 = 0x2383e26e;
pub const DROP_ONTO: u32 = 0x2383e224;
pub const LIST_FORMAT: &str = "List format";
pub const QUOTE_SIZE: &str = "Quote size";
pub const CODE_COPY: &str = "Copy code";
pub const CODE_WRAP: &str = "Wrap code";
pub const CODE_LANGUAGE: &str = "Language";
pub const BLOCK_MOVE: &str = "Move to";
pub const BLOCK_TURN: &str = "Turn into";
pub const QUOTE_SIZES: &[&str] = &["Default", "Large"];
pub const NUMBER_FORMATS: &[&str] = &["Default", "Numbers", "Letters", "Roman numerals"];
pub const BULLET_FORMATS: &[&str] = &["Default", "Disc", "Circle", "Square"];
pub const TODO_HINT: &str = "To-do";
pub const TODO_SIZE: f32 = 16.0;
pub const TODO_STROKE: f32 = 1.5;
pub const TODO_RADIUS: f32 = 1.5;
pub const TODO_OPACITY: f32 = 0.7;
pub const TODO_TICK: f32 = 14.0;
pub const QUOTE_HINT: &str = "Empty quote";
pub const QUOTE_LARGE_EM: f32 = 1.2;
pub const BULLET_MARKERS: [&str; 3] = ["•", "◦", "▪"];
pub const NUMBER_WIDTH: f32 = 24.0;
pub const NUMBER_WIDTH_3: f32 = 32.0;
pub const NUMBER_WIDTH_4: f32 = 42.0;
pub const ROMAN_VALUES: &[(&str, u32)] = &[
    ("m̄", 1000000),
    ("d̄", 500000),
    ("c̄", 100000),
    ("l̄", 50000),
    ("x̄", 10000),
    ("v̄", 5000),
    ("m", 1000),
    ("cm", 900),
    ("d", 500),
    ("cd", 400),
    ("c", 100),
    ("xc", 90),
    ("l", 50),
    ("xl", 40),
    ("x", 10),
    ("ix", 9),
    ("v", 5),
    ("iv", 4),
    ("i", 1),
];
pub const ROMAN_WIDTHS: &[(&str, f32)] = &[
    ("i", 3.64),
    ("v", 8.36),
    ("x", 8.08),
    ("l", 3.73),
    ("c", 8.64),
    ("d", 9.52),
    ("m", 13.61),
    ("m̄", 13.61),
    ("d̄", 9.52),
    ("c̄", 8.64),
    ("l̄", 3.73),
    ("x̄", 8.08),
    ("v̄", 8.36),
];
pub const ROMAN_PERIOD: f32 = 4.44;
pub const ROMAN_GAP: f32 = 14.0;
pub const TABLE_SIZE: (usize, usize) = (3, 3);
pub const CELL_WIDTH: f32 = 120.0;
pub const CELL_MIN_H: f32 = 32.0;
pub const CELL_PAD_Y: f32 = 7.0;
pub const CELL_PAD_X: f32 = 9.0;
pub const CELL_LINE: f32 = 20.0;
pub const CELL_SERIF: f32 = 15.0;
pub const CELL_MONO: f32 = 13.0;
pub const CELL_SERIF_SMALL: f32 = 13.0;
pub const CELL_MONO_SMALL: f32 = 12.0;
pub const CELL_SMALL: f32 = 12.0;
pub const CELL_FONT: f32 = 14.0;
pub const CELL_HEADER_OPACITY: f32 = 0.03;
pub const CELL_MIN_W: f32 = 35.0;
pub const TABLE_OVERHANG: f32 = 3.0;
pub const TABLE_GRIP: f32 = 18.0;
pub const TABLE_THICKNESS: f32 = 6.0;
pub const TABLE_GAP: f32 = 8.0;
pub const TABLE_EDGE: f32 = 24.0;
pub const TABLE_FADE_MS: f32 = 150.0;
pub const TABLE_DELAY_MS: f32 = 50.0;
pub const TABLE_ADD: f32 = 16.0;
pub const TABLE_RESIZE: f32 = 3.0;
pub const TABLE_FIT: &str = "Fit to width";
pub const TABLE_HEADER_COL: &str = "Header column";
pub const TABLE_HEADER_ROW: &str = "Header row";
pub const TABLE_LEFT: &str = "Insert left";
pub const TABLE_RIGHT: &str = "Insert right";
pub const TABLE_ABOVE: &str = "Insert above";
pub const TABLE_BELOW: &str = "Insert below";
pub const TABLE_MERGE: &str = "Merge cells";
pub const TABLE_UNMERGE: &str = "Unmerge cells";
pub const TABLE_CLEAR: &str = "Clear contents";
pub const TABLE_DUP: &str = "Duplicate";
pub const TABLE_DELETE: &str = "Delete";
pub const TABLE_COLOR: &str = "Color";
pub const TABLE_CROSS_ROW: &str = "Cannot merge cells across the header row.";
pub const TABLE_CROSS_COL: &str = "Cannot merge cells across the header column.";
pub const TABLE_UNMERGE_ROW: &str = "Unmerge cells that span the header row before enabling it.";
pub const TABLE_UNMERGE_COL: &str = "Unmerge cells that span the header column before enabling it.";
pub const TABLE_UNMERGE_DUP: &str = "Unmerge cells before duplicating.";
pub const TABLE_UNMERGE_MOVE: &str = "Unmerge cells before reordering.";
pub const TABLE_MOVE_ROW: &str = "Move row";
pub const TABLE_MOVE_COL: &str = "Move column";
pub const TABLE_DRAG_X: f32 = 30.0;
pub const TABLE_STEP_X: f32 = 120.0;
pub const TABLE_DRAG_Y: f32 = 8.0;
pub const TABLE_STEP_Y: f32 = 32.0;
pub const CELL_TICK_X: f32 = 4.0;
pub const CELL_TICK_W: f32 = 6.0;
pub const CELL_TICK_H: f32 = 12.0;
pub const CELL_TICK_RADIUS: f32 = 3.0;
pub const CELL_MENU_W: f32 = 10.0;
pub const CELL_MENU_H: f32 = 16.0;
pub const CELL_MENU_MS: f32 = 100.0;
pub const CELL_MENU_SCALE: f32 = 0.7;
pub const CELL_MENU_OFFSET: f32 = 6.0;
pub const BLOCK_KEYS: &[(&str, crate::workspace::Kind)] = &[
    ("[x] ", crate::workspace::Kind::Todo(true)),
    ("[X] ", crate::workspace::Kind::Todo(true)),
    ("「x」　", crate::workspace::Kind::Todo(true)),
    ("「X」　", crate::workspace::Kind::Todo(true)),
    ("[] ", crate::workspace::Kind::Todo(false)),
    ("[ ] ", crate::workspace::Kind::Todo(false)),
    ("「」　", crate::workspace::Kind::Todo(false)),
    ("#### ", crate::workspace::Kind::Heading4),
    ("＃＃＃＃", crate::workspace::Kind::Heading4),
    ("### ", crate::workspace::Kind::Heading3),
    ("＃＃＃", crate::workspace::Kind::Heading3),
    ("## ", crate::workspace::Kind::Subheading),
    ("＃＃", crate::workspace::Kind::Subheading),
    ("# ", crate::workspace::Kind::Heading),
    ("＃", crate::workspace::Kind::Heading),
    ("> ", crate::workspace::Kind::Toggle(true)),
    ("＞", crate::workspace::Kind::Toggle(true)),
    ("| ", crate::workspace::Kind::Quote),
    ("\" ", crate::workspace::Kind::Quote),
    ("“ ", crate::workspace::Kind::Quote),
    ("”", crate::workspace::Kind::Quote),
    ("* ", crate::workspace::Kind::Bullet),
    ("- ", crate::workspace::Kind::Bullet),
    ("+ ", crate::workspace::Kind::Bullet),
    ("• ", crate::workspace::Kind::Bullet),
    ("＊", crate::workspace::Kind::Bullet),
    ("ー", crate::workspace::Kind::Bullet),
    ("＋", crate::workspace::Kind::Bullet),
    ("・", crate::workspace::Kind::Bullet),
    ("—-", crate::workspace::Kind::Divider),
    ("---", crate::workspace::Kind::Divider),
];
pub const BASIC_BLOCKS: &[(&str, &str, crate::workspace::Kind, &str)] = &[
    ("Text", "textNormal", crate::workspace::Kind::Text, "Text"),
    (
        "Heading 1",
        "textH1",
        crate::workspace::Kind::Heading,
        "Heading 1 h1",
    ),
    (
        "Heading 2",
        "textH2",
        crate::workspace::Kind::Subheading,
        "sub heading 2 h2 two",
    ),
    (
        "Heading 3",
        "textH3",
        crate::workspace::Kind::Heading3,
        "subsub heading 3 h3 three",
    ),
    (
        "Heading 4",
        "textH4",
        crate::workspace::Kind::Heading4,
        "subsubsub heading 4 h4 four",
    ),
    (
        "Bulleted list",
        "listBullet",
        crate::workspace::Kind::Bullet,
        "Bulleted List",
    ),
    (
        "Numbered list",
        "listNumber",
        crate::workspace::Kind::Numbered,
        "Numbered List",
    ),
    (
        "To-do list",
        "checklist",
        crate::workspace::Kind::Todo(false),
        "Todo To-Do Checkbox List Do",
    ),
    (
        "Toggle list",
        "listToggle",
        crate::workspace::Kind::Toggle(true),
        "Toggle list expand collapse details",
    ),
    ("Page", "page", crate::workspace::Kind::Page, "Page"),
    (
        "Callout",
        "calloutBlock",
        crate::workspace::Kind::Callout,
        "Callout",
    ),
    ("Quote", "quote", crate::workspace::Kind::Quote, "Quote “”"),
    ("Table", "viewTable", crate::workspace::Kind::Table, "Table"),
    (
        "Divider",
        "dashLong",
        crate::workspace::Kind::Divider,
        "Horizontal Rule Divider line hr section separator —-",
    ),
    (
        "Link to page",
        "docSend",
        crate::workspace::Kind::PageLink,
        "Link to page ltp",
    ),
    ("Code", "code", crate::workspace::Kind::Code, "Code"),
];
pub const ADVANCED_BLOCKS: &[(&str, &str, crate::workspace::Kind, &str)] = &[
    (
        "Table of contents",
        "tableOfContents",
        crate::workspace::Kind::Contents,
        "TOC Table of Contents",
    ),
    (
        "Block equation",
        "sumSquare",
        crate::workspace::Kind::Equation,
        "LaTeX Math Block Equation $$ Formula",
    ),
    (
        "Breadcrumb",
        "docHashtag",
        crate::workspace::Kind::Breadcrumb,
        "Breadcrumb",
    ),
];
pub const INLINE_EMOJI_GAP: f32 = 4.0;
pub const INLINE_EMOJI_W: f32 = 408.0;
pub const INLINE_SECTION: &str = "Inline";
pub const BACKLINK_W: f32 = 500.0;
pub const BACKLINK_ONE: &str = "backlink";
pub const BACKLINK_MANY: &str = "backlinks";
pub const BACKLINK_TITLE: &str = "Linked to this page";
pub const BACKLINK_MORE: &str = "{count} more";
pub const BACKLINK_LEFT: f32 = 8.0;
pub const BACKLINK_RIGHT: f32 = 16.0;
pub const BACKLINK_ROW_BOTTOM: f32 = 2.0;
pub const BACKLINK_ROW_END: f32 = 4.0;
pub const BACKLINK_Y: f32 = 4.0;
pub const BACKLINK_X: f32 = 2.0;
pub const BACKLINK_PATH_MAX: f32 = 40.0;
pub const BACKLINK_PATH_TOP: f32 = 0.1;
pub const BACKLINK_PATH_PAD: f32 = 8.0;
pub const BACKLINK_LINE: f32 = 1.3;
pub const BACKLINK_ICON_PAD: f32 = 4.0;
pub const BACKLINK_ICON: f32 = 20.0;
pub const BACKLINK_PATH_LEN: f32 = 20.0;
pub const BACKLINK_BATCH: f32 = 10.0;
pub const BACKLINK_MORE_PAD: f32 = 14.0;
pub const BACKLINK_TOP: f32 = 12.0;
pub const BACKLINK_BOTTOM: f32 = 8.0;
pub const BACKLINK_START: f32 = 4.0;
pub const BACKLINK_INSET: f32 = 8.0;
pub const BACKLINK_END: f32 = 6.0;
pub const TAB_PREVIEWS: bool = true;
pub const TOKEN_INK_MS: f32 = 100.0;
pub const TOKEN_TINT: u32 = 0x94949426;
pub const TOKEN_RADIUS: f32 = 1.;
pub const TOKEN_SPREAD: f32 = 3.;
pub const TOKEN_OPEN_MS: f32 = 400.0;
pub const TOKEN_CLOSE_MS: f32 = 150.0;
pub const TOKEN_GAP: f32 = 6.0;
pub const TOKEN_BUTTON_END: f32 = 2.0;
pub const TOKEN_LINK_END: f32 = 6.0;
pub const TOKEN_DEST_MAX: f32 = 250.0;
pub const TOKEN_LINK_Y: f32 = 4.0;
pub const TOKEN_LINK_X: f32 = 6.0;
pub const TOKEN_ICON_EM: f32 = 0.5;
pub const TOKEN_COPY: &str = "Copy link";
pub const TOKEN_EDIT: &str = "Edit";
pub const TOKEN_OPACITY: f32 = 0.8;
pub const TOKEN_SCAN: f32 = 8.0;
pub const TOKEN_LIMIT: f32 = 6.0;
pub const TOKEN_CRUMB_PAD: f32 = 4.0;
pub const TOKEN_CRUMB_LIMIT: f32 = 2.0;
pub const TOKEN_CARD_W: f32 = 260.0;
pub const TOKEN_COVER: f32 = 36.0;
pub const TOKEN_PATH: f32 = 11.0;
pub const TOKEN_PATH_B: f32 = -2.0;
pub const TOKEN_TITLE: f32 = 13.0;
pub const TOKEN_TITLE_LINE: f32 = 1.15;
pub const TOKEN_ICON_X: f32 = 16.0;
pub const TOKEN_ICON_Y: f32 = -15.0;
pub const TOKEN_ICON_B: f32 = 8.0;
pub const TOKEN_BODY: f32 = 11.0;
pub const TOKEN_LINE: f32 = 1.5;
pub const TOKEN_PERCENT: f32 = 110.0;
pub const TOKEN_X: f32 = -13.0;
pub const TOKEN_Y: f32 = -2.0;
pub const TOKEN_SCALE: f32 = 0.91;
pub const TOKEN_FADE: f32 = 48.0;
pub const TOKEN_RENDERER: f32 = 9.0;
pub const TOKEN_CONTENT: f32 = 84.0;
pub const TOKEN_EMPTY: f32 = 24.0;
pub const TOKEN_ICON: f32 = 26.0;
pub const TOKEN_GUTTER: f32 = 4.0;
pub const TOKEN_INSET: f32 = 16.0;
pub const TOKEN_TITLE_GAP: f32 = 2.0;
pub const TOKEN_TITLE_ROWS: f32 = 2.0;
pub const WHEN_INPUT_PATTERNS: &[&str] = &[
    "%B %d %Y",
    "%Y %m %d",
    "%m %d %Y",
    "%b %d %Y",
    "%d %b %Y",
    "%m/%d/%Y",
    "%m-%d-%Y",
    "%m/%d/%y",
    "%m-%d-%y",
    "%d %b %y",
    "%d/%b/%y",
    "%d-%b-%y",
    "%d/%b/%Y",
    "%d-%b-%Y",
    "%Y/%m/%d",
    "%Y-%m-%d",
    "%B %d, %Y",
    "%d/%m/%Y",
    "%d-%m-%Y",
    "%Y年%m月%d日",
];
pub const WHEN_WEEKDAYS: &[&str] = &[
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];
pub const WHEN_WORD_TD: &str = "td";
pub const WHEN_WORD_TM: &str = "tm";
pub const WHEN_WORD_YD: &str = "yd";
pub const WHEN_WORD_NEXT: &str = "next";
pub const WHEN_WORD_LAST: &str = "last";
pub const WHEN_WORD_AT: &str = "at";
pub const WHEN_WORD_REMIND: &str = "remind";
pub const WHEN_WORD_ME: &str = "me";
pub const WHEN_RADIUS: f32 = 6.0;
pub const WHEN_HEIGHT: f32 = 28.0;
pub const WHEN_LINE: f32 = 1.2;
pub const WHEN_X: f32 = 8.0;
pub const WHEN_FONT: f32 = 14.0;
pub const WHEN_PAD: f32 = 8.0;
pub const WHEN_TODAY_MIN: f32 = 43.0;
pub const WHEN_TODAY_MAX: f32 = 80.0;
pub const WHEN_TODAY_H: f32 = 20.0;
pub const WHEN_TODAY_X: f32 = 8.0;
pub const WHEN_PRESET_W: f32 = 250.0;
pub const WHEN_ZONE_MAX: f32 = 595.0;
pub const WHEN_ZONE_W: f32 = 342.0;
pub const WHEN_END: &str = "End date";
pub const WHEN_DATE: &str = "Date format";
pub const WHEN_TIME: &str = "Include time";
pub const WHEN_CLOCK: &str = "Time format";
pub const WHEN_REMIND: &str = "Remind";
pub const WHEN_CLEAR: &str = "Clear";
pub const WHEN_HELP: &str = "Learn about reminders";
pub const WHEN_ZONE: &str = "Timezone";
pub const WHEN_FIND_ZONE: &str = "Search cities, timezones…";
pub const WHEN_TODAY: &str = "Today";
pub const WHEN_NOW: &str = "Now";
pub const WHEN_NONE: &str = "None";
pub const WHEN_AT: &str = "At time of event";
pub const WHEN_ON: &str = "On day of event {formattedTimeText}";
pub const WHEN_GUIDE: &str = "https://www.notion.com/help/reminders";
pub const WHEN_ZONES: &[&str] = &[
    "Africa/Abidjan",
    "Africa/Accra",
    "Africa/Addis_Ababa",
    "Africa/Algiers",
    "Africa/Asmara",
    "Africa/Asmera",
    "Africa/Bamako",
    "Africa/Bangui",
    "Africa/Banjul",
    "Africa/Bissau",
    "Africa/Blantyre",
    "Africa/Brazzaville",
    "Africa/Bujumbura",
    "Africa/Cairo",
    "Africa/Casablanca",
    "Africa/Ceuta",
    "Africa/Conakry",
    "Africa/Dakar",
    "Africa/Dar_es_Salaam",
    "Africa/Djibouti",
    "Africa/Douala",
    "Africa/El_Aaiun",
    "Africa/Freetown",
    "Africa/Gaborone",
    "Africa/Harare",
    "Africa/Johannesburg",
    "Africa/Juba",
    "Africa/Kampala",
    "Africa/Khartoum",
    "Africa/Kigali",
    "Africa/Kinshasa",
    "Africa/Lagos",
    "Africa/Libreville",
    "Africa/Lome",
    "Africa/Luanda",
    "Africa/Lubumbashi",
    "Africa/Lusaka",
    "Africa/Malabo",
    "Africa/Maputo",
    "Africa/Maseru",
    "Africa/Mbabane",
    "Africa/Mogadishu",
    "Africa/Monrovia",
    "Africa/Nairobi",
    "Africa/Ndjamena",
    "Africa/Niamey",
    "Africa/Nouakchott",
    "Africa/Ouagadougou",
    "Africa/Porto-Novo",
    "Africa/Sao_Tome",
    "Africa/Timbuktu",
    "Africa/Tripoli",
    "Africa/Tunis",
    "Africa/Windhoek",
    "America/Adak",
    "America/Anchorage",
    "America/Anguilla",
    "America/Antigua",
    "America/Araguaina",
    "America/Argentina/Buenos_Aires",
    "America/Argentina/Catamarca",
    "America/Argentina/ComodRivadavia",
    "America/Argentina/Cordoba",
    "America/Argentina/Jujuy",
    "America/Argentina/La_Rioja",
    "America/Argentina/Mendoza",
    "America/Argentina/Rio_Gallegos",
    "America/Argentina/Salta",
    "America/Argentina/San_Juan",
    "America/Argentina/San_Luis",
    "America/Argentina/Tucuman",
    "America/Argentina/Ushuaia",
    "America/Aruba",
    "America/Asuncion",
    "America/Atikokan",
    "America/Atka",
    "America/Bahia",
    "America/Bahia_Banderas",
    "America/Barbados",
    "America/Belem",
    "America/Belize",
    "America/Blanc-Sablon",
    "America/Boa_Vista",
    "America/Bogota",
    "America/Boise",
    "America/Buenos_Aires",
    "America/Cambridge_Bay",
    "America/Campo_Grande",
    "America/Cancun",
    "America/Caracas",
    "America/Catamarca",
    "America/Cayenne",
    "America/Cayman",
    "America/Chicago",
    "America/Chihuahua",
    "America/Ciudad_Juarez",
    "America/Coral_Harbour",
    "America/Cordoba",
    "America/Costa_Rica",
    "America/Creston",
    "America/Cuiaba",
    "America/Curacao",
    "America/Danmarkshavn",
    "America/Dawson",
    "America/Dawson_Creek",
    "America/Denver",
    "America/Detroit",
    "America/Dominica",
    "America/Edmonton",
    "America/Eirunepe",
    "America/El_Salvador",
    "America/Ensenada",
    "America/Fort_Nelson",
    "America/Fort_Wayne",
    "America/Fortaleza",
    "America/Glace_Bay",
    "America/Godthab",
    "America/Goose_Bay",
    "America/Grand_Turk",
    "America/Grenada",
    "America/Guadeloupe",
    "America/Guatemala",
    "America/Guayaquil",
    "America/Guyana",
    "America/Halifax",
    "America/Havana",
    "America/Hermosillo",
    "America/Indiana/Indianapolis",
    "America/Indiana/Knox",
    "America/Indiana/Marengo",
    "America/Indiana/Petersburg",
    "America/Indiana/Tell_City",
    "America/Indiana/Vevay",
    "America/Indiana/Vincennes",
    "America/Indiana/Winamac",
    "America/Indianapolis",
    "America/Inuvik",
    "America/Iqaluit",
    "America/Jamaica",
    "America/Jujuy",
    "America/Juneau",
    "America/Kentucky/Louisville",
    "America/Kentucky/Monticello",
    "America/Knox_IN",
    "America/Kralendijk",
    "America/La_Paz",
    "America/Lima",
    "America/Los_Angeles",
    "America/Louisville",
    "America/Lower_Princes",
    "America/Maceio",
    "America/Managua",
    "America/Manaus",
    "America/Marigot",
    "America/Martinique",
    "America/Matamoros",
    "America/Mazatlan",
    "America/Mendoza",
    "America/Menominee",
    "America/Merida",
    "America/Metlakatla",
    "America/Mexico_City",
    "America/Miquelon",
    "America/Moncton",
    "America/Monterrey",
    "America/Montevideo",
    "America/Montreal",
    "America/Montserrat",
    "America/Nassau",
    "America/New_York",
    "America/Nipigon",
    "America/Nome",
    "America/Noronha",
    "America/North_Dakota/Beulah",
    "America/North_Dakota/Center",
    "America/North_Dakota/New_Salem",
    "America/Nuuk",
    "America/Ojinaga",
    "America/Panama",
    "America/Pangnirtung",
    "America/Paramaribo",
    "America/Phoenix",
    "America/Port-au-Prince",
    "America/Port_of_Spain",
    "America/Porto_Acre",
    "America/Porto_Velho",
    "America/Puerto_Rico",
    "America/Punta_Arenas",
    "America/Rainy_River",
    "America/Rankin_Inlet",
    "America/Recife",
    "America/Regina",
    "America/Resolute",
    "America/Rio_Branco",
    "America/Rosario",
    "America/Santa_Isabel",
    "America/Santarem",
    "America/Santiago",
    "America/Santo_Domingo",
    "America/Sao_Paulo",
    "America/Scoresbysund",
    "America/Shiprock",
    "America/Sitka",
    "America/St_Barthelemy",
    "America/St_Johns",
    "America/St_Kitts",
    "America/St_Lucia",
    "America/St_Thomas",
    "America/St_Vincent",
    "America/Swift_Current",
    "America/Tegucigalpa",
    "America/Thule",
    "America/Thunder_Bay",
    "America/Tijuana",
    "America/Toronto",
    "America/Tortola",
    "America/Vancouver",
    "America/Virgin",
    "America/Whitehorse",
    "America/Winnipeg",
    "America/Yakutat",
    "America/Yellowknife",
    "Antarctica/Casey",
    "Antarctica/Davis",
    "Antarctica/DumontDUrville",
    "Antarctica/Macquarie",
    "Antarctica/Mawson",
    "Antarctica/McMurdo",
    "Antarctica/Palmer",
    "Antarctica/Rothera",
    "Antarctica/South_Pole",
    "Antarctica/Syowa",
    "Antarctica/Troll",
    "Antarctica/Vostok",
    "Arctic/Longyearbyen",
    "Asia/Aden",
    "Asia/Almaty",
    "Asia/Amman",
    "Asia/Anadyr",
    "Asia/Aqtau",
    "Asia/Aqtobe",
    "Asia/Ashgabat",
    "Asia/Ashkhabad",
    "Asia/Atyrau",
    "Asia/Baghdad",
    "Asia/Bahrain",
    "Asia/Baku",
    "Asia/Bangkok",
    "Asia/Barnaul",
    "Asia/Beirut",
    "Asia/Bishkek",
    "Asia/Brunei",
    "Asia/Calcutta",
    "Asia/Chita",
    "Asia/Choibalsan",
    "Asia/Chongqing",
    "Asia/Chungking",
    "Asia/Colombo",
    "Asia/Dacca",
    "Asia/Damascus",
    "Asia/Dhaka",
    "Asia/Dili",
    "Asia/Dubai",
    "Asia/Dushanbe",
    "Asia/Famagusta",
    "Asia/Gaza",
    "Asia/Harbin",
    "Asia/Hebron",
    "Asia/Ho_Chi_Minh",
    "Asia/Hong_Kong",
    "Asia/Hovd",
    "Asia/Irkutsk",
    "Asia/Istanbul",
    "Asia/Jakarta",
    "Asia/Jayapura",
    "Asia/Jerusalem",
    "Asia/Kabul",
    "Asia/Kamchatka",
    "Asia/Karachi",
    "Asia/Kashgar",
    "Asia/Kathmandu",
    "Asia/Katmandu",
    "Asia/Khandyga",
    "Asia/Kolkata",
    "Asia/Krasnoyarsk",
    "Asia/Kuala_Lumpur",
    "Asia/Kuching",
    "Asia/Kuwait",
    "Asia/Macao",
    "Asia/Macau",
    "Asia/Magadan",
    "Asia/Makassar",
    "Asia/Manila",
    "Asia/Muscat",
    "Asia/Nicosia",
    "Asia/Novokuznetsk",
    "Asia/Novosibirsk",
    "Asia/Omsk",
    "Asia/Oral",
    "Asia/Phnom_Penh",
    "Asia/Pontianak",
    "Asia/Pyongyang",
    "Asia/Qatar",
    "Asia/Qostanay",
    "Asia/Qyzylorda",
    "Asia/Rangoon",
    "Asia/Riyadh",
    "Asia/Saigon",
    "Asia/Sakhalin",
    "Asia/Samarkand",
    "Asia/Seoul",
    "Asia/Shanghai",
    "Asia/Singapore",
    "Asia/Srednekolymsk",
    "Asia/Taipei",
    "Asia/Tashkent",
    "Asia/Tbilisi",
    "Asia/Tehran",
    "Asia/Tel_Aviv",
    "Asia/Thimbu",
    "Asia/Thimphu",
    "Asia/Tokyo",
    "Asia/Tomsk",
    "Asia/Ujung_Pandang",
    "Asia/Ulaanbaatar",
    "Asia/Ulan_Bator",
    "Asia/Urumqi",
    "Asia/Ust-Nera",
    "Asia/Vientiane",
    "Asia/Vladivostok",
    "Asia/Yakutsk",
    "Asia/Yangon",
    "Asia/Yekaterinburg",
    "Asia/Yerevan",
    "Atlantic/Azores",
    "Atlantic/Bermuda",
    "Atlantic/Canary",
    "Atlantic/Cape_Verde",
    "Atlantic/Faeroe",
    "Atlantic/Faroe",
    "Atlantic/Jan_Mayen",
    "Atlantic/Madeira",
    "Atlantic/Reykjavik",
    "Atlantic/South_Georgia",
    "Atlantic/St_Helena",
    "Atlantic/Stanley",
    "Australia/ACT",
    "Australia/Adelaide",
    "Australia/Brisbane",
    "Australia/Broken_Hill",
    "Australia/Canberra",
    "Australia/Currie",
    "Australia/Darwin",
    "Australia/Eucla",
    "Australia/Hobart",
    "Australia/LHI",
    "Australia/Lindeman",
    "Australia/Lord_Howe",
    "Australia/Melbourne",
    "Australia/NSW",
    "Australia/North",
    "Australia/Perth",
    "Australia/Queensland",
    "Australia/South",
    "Australia/Sydney",
    "Australia/Tasmania",
    "Australia/Victoria",
    "Australia/West",
    "Australia/Yancowinna",
    "Brazil/Acre",
    "Brazil/DeNoronha",
    "Brazil/East",
    "Brazil/West",
    "CET",
    "Canada/Atlantic",
    "Canada/Central",
    "Canada/Eastern",
    "Canada/Mountain",
    "Canada/Newfoundland",
    "Canada/Pacific",
    "Canada/Saskatchewan",
    "Canada/Yukon",
    "Chile/Continental",
    "Chile/EasterIsland",
    "Cuba",
    "EET",
    "EST",
    "Egypt",
    "Eire",
    "Etc/GMT",
    "Etc/GMT+0",
    "Etc/GMT+1",
    "Etc/GMT+10",
    "Etc/GMT+11",
    "Etc/GMT+12",
    "Etc/GMT+2",
    "Etc/GMT+3",
    "Etc/GMT+4",
    "Etc/GMT+5",
    "Etc/GMT+6",
    "Etc/GMT+7",
    "Etc/GMT+8",
    "Etc/GMT+9",
    "Etc/GMT-0",
    "Etc/GMT-1",
    "Etc/GMT-10",
    "Etc/GMT-11",
    "Etc/GMT-12",
    "Etc/GMT-13",
    "Etc/GMT-14",
    "Etc/GMT-2",
    "Etc/GMT-3",
    "Etc/GMT-4",
    "Etc/GMT-5",
    "Etc/GMT-6",
    "Etc/GMT-7",
    "Etc/GMT-8",
    "Etc/GMT-9",
    "Etc/GMT0",
    "Etc/Greenwich",
    "Etc/UCT",
    "Etc/UTC",
    "Etc/Universal",
    "Etc/Zulu",
    "Europe/Amsterdam",
    "Europe/Andorra",
    "Europe/Astrakhan",
    "Europe/Athens",
    "Europe/Belfast",
    "Europe/Belgrade",
    "Europe/Berlin",
    "Europe/Bratislava",
    "Europe/Brussels",
    "Europe/Bucharest",
    "Europe/Budapest",
    "Europe/Busingen",
    "Europe/Chisinau",
    "Europe/Copenhagen",
    "Europe/Dublin",
    "Europe/Gibraltar",
    "Europe/Guernsey",
    "Europe/Helsinki",
    "Europe/Isle_of_Man",
    "Europe/Istanbul",
    "Europe/Jersey",
    "Europe/Kaliningrad",
    "Europe/Kiev",
    "Europe/Kirov",
    "Europe/Kyiv",
    "Europe/Lisbon",
    "Europe/Ljubljana",
    "Europe/London",
    "Europe/Luxembourg",
    "Europe/Madrid",
    "Europe/Malta",
    "Europe/Mariehamn",
    "Europe/Minsk",
    "Europe/Monaco",
    "Europe/Moscow",
    "Europe/Nicosia",
    "Europe/Oslo",
    "Europe/Paris",
    "Europe/Podgorica",
    "Europe/Prague",
    "Europe/Riga",
    "Europe/Rome",
    "Europe/Samara",
    "Europe/San_Marino",
    "Europe/Sarajevo",
    "Europe/Saratov",
    "Europe/Simferopol",
    "Europe/Skopje",
    "Europe/Sofia",
    "Europe/Stockholm",
    "Europe/Tallinn",
    "Europe/Tirane",
    "Europe/Tiraspol",
    "Europe/Ulyanovsk",
    "Europe/Uzhgorod",
    "Europe/Vaduz",
    "Europe/Vatican",
    "Europe/Vienna",
    "Europe/Vilnius",
    "Europe/Volgograd",
    "Europe/Warsaw",
    "Europe/Zagreb",
    "Europe/Zaporozhye",
    "Europe/Zurich",
    "GB",
    "GB-Eire",
    "GMT",
    "Greenwich",
    "HST",
    "Hongkong",
    "Iceland",
    "Indian/Antananarivo",
    "Indian/Chagos",
    "Indian/Christmas",
    "Indian/Cocos",
    "Indian/Comoro",
    "Indian/Kerguelen",
    "Indian/Mahe",
    "Indian/Maldives",
    "Indian/Mauritius",
    "Indian/Mayotte",
    "Indian/Reunion",
    "Iran",
    "Israel",
    "Jamaica",
    "Japan",
    "Kwajalein",
    "Libya",
    "MET",
    "MST",
    "Mexico/BajaNorte",
    "Mexico/BajaSur",
    "Mexico/General",
    "NZ",
    "NZ-CHAT",
    "Navajo",
    "PRC",
    "Pacific/Apia",
    "Pacific/Auckland",
    "Pacific/Bougainville",
    "Pacific/Chatham",
    "Pacific/Chuuk",
    "Pacific/Easter",
    "Pacific/Efate",
    "Pacific/Enderbury",
    "Pacific/Fakaofo",
    "Pacific/Fiji",
    "Pacific/Funafuti",
    "Pacific/Galapagos",
    "Pacific/Gambier",
    "Pacific/Guadalcanal",
    "Pacific/Guam",
    "Pacific/Honolulu",
    "Pacific/Johnston",
    "Pacific/Kanton",
    "Pacific/Kiritimati",
    "Pacific/Kosrae",
    "Pacific/Kwajalein",
    "Pacific/Majuro",
    "Pacific/Marquesas",
    "Pacific/Midway",
    "Pacific/Nauru",
    "Pacific/Niue",
    "Pacific/Norfolk",
    "Pacific/Noumea",
    "Pacific/Pago_Pago",
    "Pacific/Palau",
    "Pacific/Pitcairn",
    "Pacific/Pohnpei",
    "Pacific/Ponape",
    "Pacific/Port_Moresby",
    "Pacific/Rarotonga",
    "Pacific/Saipan",
    "Pacific/Samoa",
    "Pacific/Tahiti",
    "Pacific/Tarawa",
    "Pacific/Tongatapu",
    "Pacific/Truk",
    "Pacific/Wake",
    "Pacific/Wallis",
    "Pacific/Yap",
    "Poland",
    "Portugal",
    "ROC",
    "ROK",
    "Singapore",
    "Turkey",
    "UCT",
    "US/Alaska",
    "US/Aleutian",
    "US/Arizona",
    "US/Central",
    "US/East-Indiana",
    "US/Eastern",
    "US/Hawaii",
    "US/Indiana-Starke",
    "US/Michigan",
    "US/Mountain",
    "US/Pacific",
    "US/Samoa",
    "UTC",
    "Universal",
    "W-SU",
    "WET",
    "Zulu",
];
pub const WHEN_DATES: &[(&str, &str)] = &[
    ("ll", "Full date"),
    ("MMM d", "Short date"),
    ("MM/DD/YYYY", "Month/Day/Year"),
    ("DD/MM/YYYY", "Day/Month/Year"),
    ("YYYY/MM/DD", "Year/Month/Day"),
    ("relative", "Relative"),
];
pub const WHEN_CLOCKS: &[(&str, &str)] =
    &[("hidden", "Hidden"), ("12h", "12 hour"), ("24h", "24 hour")];
pub const WHEN_ALARM: &str = "09:00";
pub const WHEN_TIMED: &[(&str, i64, &str)] = &[
    ("none", 0, WHEN_NONE),
    ("minute", 0, WHEN_AT),
    ("minute", 5, "5 minutes before"),
    ("minute", 10, "10 minutes before"),
    ("minute", 15, "15 minutes before"),
    ("minute", 30, "30 minutes before"),
    ("hour", 1, "1 hour before"),
    ("hour", 2, "2 hours before"),
    ("day", 1, "1 day before"),
    ("day", 2, "2 days before"),
];
pub const WHEN_DAYS: &[(&str, i64, &str)] = &[
    ("none", 0, WHEN_NONE),
    ("day", 0, WHEN_ON),
    ("day", 1, "1 day before"),
    ("day", 2, "2 days before"),
    ("week", 1, "1 week before"),
];
pub const MENTION_WIDTH: f32 = 330.0;
pub const MENTION_VH: f32 = 40.0;
pub const MENTION_SHIFT: f32 = 22.0;
pub const MENTION_GAP: f32 = 12.0;
pub const MENTION_HEAD_LIMIT: f32 = 3.0;
pub const MENTION_LIMIT: f32 = 5.0;
pub const MENTION_FIRST_PAD: f32 = 4.0;
pub const MENTION_NOTICE_R: f32 = 4.0;
pub const MENTION_NOTICE_Y: f32 = 8.0;
pub const MENTION_NOTICE_X: f32 = 12.0;
pub const MENTION_NOTICE_M: f32 = 12.0;
pub const MENTION_NONE: &str = "No results";
pub const MENTION_ALL: &str = "Mention a person, page, or date…";
pub const MENTION_PERSON: &str = "Mention a person…";
pub const MENTION_PAGE: &str = "Type to link or add page…";
pub const MENTION_DATE: &str = "Mention a date…";
pub const MENTION_ADD: &str = "Type to add or link page…";
pub const MENTION_PEOPLE: &str = "People";
pub const MENTION_DATES: &str = "Date";
pub const MENTION_HEADINGS: &str = "Link to heading";
pub const MENTION_NEW: &str = "New page";
pub const MENTION_TODAY: &str = "Today";
pub const MENTION_TOMORROW: &str = "Tomorrow";
pub const MENTION_YESTERDAY: &str = "Yesterday";
pub const MENTION_NOW: &str = "Now";
pub const MENTION_REMINDER: &str = "Tomorrow 9am";
pub const MENTION_REMIND: &str = "Remind me";
pub const MENTION_MORE: &str = "{numberMore} more results";
pub const MENTION_OFFLINE: &str = "Offline: Connect to see all options";
pub const MENTION_IN: &str = "Add new page in…";
pub const MENTION_IN_NAMED: &str = "New “{filterText}” page in…";
pub const MENTION_CHILD: &str = "Add new sub-page";
pub const MENTION_CHILD_NAMED: &str = "New “{filterText}” sub-page";
pub const MENTION_EMPTY_ORDER: &[&str] =
    &["skill", "date", "user", "bot", "page", "group", "heading"];
pub const MENTION_SEARCH_ORDER: &[&str] =
    &["skill", "date", "page", "group", "heading", "user", "bot"];
pub const MENTION_USER_ORDER: &[&str] =
    &["skill", "user", "date", "bot", "page", "group", "heading"];
pub const INSERT_PERSON: &str = "Mention a person";
pub const INSERT_PAGE: &str = "Mention a page or data source";
pub const INSERT_DATE: &str = "Date or reminder";
pub const INSERT_EMOJI: &str = "Emoji";
pub const INSERT_MATH: &str = "Inline equation";
pub const INLINE_ACTIONS: &[(&str, &str, &str)] = &[
    (INSERT_PERSON, "mention-person", ""),
    (INSERT_PAGE, "mention-page", ""),
    (INSERT_DATE, "pick-recent", ""),
    (INSERT_EMOJI, "pick-people", ""),
    (INSERT_MATH, "inline-math", "LaTeX Math Inline Equation $"),
];
pub const SLASH_SHORTCUTS: &[(&str, &str)] = &[
    ("To-do list", "[]"),
    ("Heading 4", "####"),
    ("Toggle heading 4", "#### >"),
    ("Heading 3", "###"),
    ("Toggle heading 3", "### >"),
    ("Heading 2", "##"),
    ("Toggle heading 2", "## >"),
    ("Heading 1", "#"),
    ("Toggle heading 1", "# >"),
    ("Toggle list", ">"),
    ("Quote", "\""),
    ("Bulleted list", "-"),
    ("Divider", "---"),
    ("Numbered list", "1."),
    ("Code", "```"),
];
pub const ADVANCED_SECTION: &str = "Advanced blocks";
pub const INSERT_HEADINGS: usize = 3;
pub const TOGGLE_HEADINGS: &[(&str, &str, crate::workspace::Kind, &str)] = &[
    (
        "Toggle heading 1",
        "textH1Toggle",
        crate::workspace::Kind::Heading,
        "toggle heading expand 1 h1 th1",
    ),
    (
        "Toggle heading 2",
        "textH2Toggle",
        crate::workspace::Kind::Subheading,
        "toggle sub heading expand 2 h2 two th2",
    ),
    (
        "Toggle heading 3",
        "textH3Toggle",
        crate::workspace::Kind::Heading3,
        "toggle subsub heading expand 3 h3 three th3",
    ),
    (
        "Toggle heading 4",
        "textH4Toggle",
        crate::workspace::Kind::Heading4,
        "toggle subsubsub heading expand 4 h4 four th4",
    ),
];
pub const SLASH_TIP_MS: f32 = 0.0;
pub const SLASH_TIP_WIDTH: f32 = 140.0;
pub const COMMAND_TIPS: &[(&str, &str)] = &[
    ("Text", "Just start writing with plain text"),
    ("Heading 1", "Big section heading"),
    ("Heading 2", "Medium section heading"),
    ("Heading 3", "Small section heading"),
    ("Heading 4", "Smaller section heading"),
    ("Bulleted list", "Create a simple bulleted list"),
    ("Numbered list", "Create a list with numbering"),
    ("To-do list", "Track tasks with a to-do list"),
    ("Toggle list", "Toggles can hide and show content inside"),
    ("Page", "Embed a sub-page inside this page"),
    ("Callout", "Make writing stand out"),
    ("Quote", "Capture a quote"),
    ("Table", "Add simple tabular content to your page"),
    ("Divider", "Visually divide blocks"),
    ("Link to page", "Link to an existing page"),
    ("Code", "Capture a code snippet"),
    ("Table of contents", "Show an outline of your page"),
    ("Block equation", "Display a standalone math equation"),
    ("Breadcrumb", "Show the current page location"),
    (
        "Mention a person",
        "Ping someone so they get a notification",
    ),
    (
        "Mention a page or data source",
        "Mention a page or data source, and place in text",
    ),
    ("Date or reminder", "Insert a date or reminder in text"),
    ("Emoji", "Search for an emoji to place in text"),
    ("Inline equation", "Insert mathematical symbols in text"),
    ("Toggle heading 1", "Hide content inside a large heading"),
    ("Toggle heading 2", "Hide content inside a medium heading"),
    ("Toggle heading 3", "Hide content inside a small heading"),
    ("Toggle heading 4", "Hide content inside a smaller heading"),
];
pub const TURN_CHOICES: &[&str] = &[
    "Text",
    "Heading 1",
    "Heading 2",
    "Heading 3",
    "Heading 4",
    "Page",
    "Bulleted list",
    "Numbered list",
    "To-do list",
    "Toggle list",
    "Code",
    "Quote",
    "Callout",
    "Toggle heading 1",
    "Toggle heading 2",
    "Toggle heading 3",
    "Toggle heading 4",
];
pub const HEADING_TOGGLE_LEFT: f32 = 2.0;
pub const SLASH_WEIGHTS: &[(u64, u64)] = &[
    (4, 100),
    (12, 80),
    (24, 70),
    (72, 60),
    (168, 50),
    (336, 40),
    (672, 30),
];
pub const SLASH_FALLBACK: u64 = 20;
pub const SUGGESTIONS: usize = 4;
pub const GROUP_WIDTH: f32 = 250.0;
pub const GROUP_MAX_HEIGHT: f32 = 70.0;
pub const GROUP_FONT: f32 = 14.0;
pub const GROUP_ROW: f32 = 28.0;
pub const ACTIONS_HINT: &str = "Search actions…";
pub const SEARCH_HINT: &str = "Search {spaceName}…";
pub fn control_path(name: &str) -> Option<&'static str> {
    Some(match name {
        "pill-checkmarkCircleFill" => {
            r##"<svg class="lucide lucide-circle-check" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="12" cy="12" r="10" /> <path d="m16 9-5.5 5.5L8 12" /> </svg>"##
        }
        "pill-textFormat" | "page-format" | "page-default" | "page-serif" => {
            r##"<svg class="lucide lucide-type" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 4v16" /> <path d="M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2" /> <path d="M9 20h6" /> </svg>"##
        }
        "pill-person" | "mention-person" | "search-person" => {
            r##"<svg class="lucide lucide-user" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2" /> <circle cx="12" cy="7" r="4" /> </svg>"##
        }
        "pill-pageEmpty" | "page" | "file" | "mention-page" | "fly-empty" | "setup-blank" => {
            r##"<svg class="lucide lucide-file" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" /> <path d="M14 2v5a1 1 0 0 0 1 1h5" /> </svg>"##
        }
        "pill-linkSmall" | "link" | "top-link" | "setup-link" | "linkSmall" => {
            r##"<svg class="lucide lucide-link" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m11 6 1.5-1.5a5 5 0 0 1 8.415 3.51A5 5 0 0 1 19.5 11.5L18 13" /> <path d="m13 18-1.5 1.5a5 5 0 0 1-8.415-3.51A5 5 0 0 1 4.5 12.5L6 11" /> <path d="m9 15 6-6" /> </svg>"##
        }
        "pill-teamspace" | "space-people" | "setup-team" => {
            r##"<svg class="lucide lucide-users" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" /> <path d="M16 3.128a4 4 0 0 1 0 7.744" /> <path d="M22 21v-2a4 4 0 0 0-3-3.87" /> <circle cx="9" cy="7" r="4" /> </svg>"##
        }
        "pill-viewCalendar" | "search-calendar" | "nav-meetings" | "setup-calendar" => {
            r##"<svg class="lucide lucide-calendar" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M8 2v3" /> <path d="M16 2v3" /> <rect x="3" y="3" width="18" height="18" rx="2" /> <path d="M3 9h18" /> </svg>"##
        }
        "pill-arrowChevronSingleDownSmall"
        | "down"
        | "key-down"
        | "find-next"
        | "access-down"
        | "space-arrow" => {
            r##"<svg class="lucide lucide-chevron-down" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m6 9 6 6 6-6" /> </svg>"##
        }
        "pill-plusSmall" | "block-plus" | "space-add" | "nav-add" | "plus" => {
            r##"<svg class="lucide lucide-plus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M5 12h14" /> <path d="M12 5v14" /> </svg>"##
        }
        "textNormal" => {
            r##"<svg class="lucide lucide-text-align-start" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M21 5H3" /> <path d="M15 12H3" /> <path d="M17 19H3" /> </svg>"##
        }
        "checklist" => {
            r##"<svg class="lucide lucide-list-checks" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M13 5h8" /> <path d="M13 12h8" /> <path d="M13 19h8" /> <path d="m3 17 2 2 4-4" /> <path d="m3 7 2 2 4-4" /> </svg>"##
        }
        "textH1" | "textH1Toggle" => {
            r##"<svg class="lucide lucide-heading-1" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M4 12h8" /> <path d="M4 18V6" /> <path d="M12 18V6" /> <path d="m17 12 3-2v8" /> </svg>"##
        }
        "textH2" | "textH2Toggle" => {
            r##"<svg class="lucide lucide-heading-2" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M4 12h8" /> <path d="M4 18V6" /> <path d="M12 18V6" /> <path d="M21 18h-4c0-4 4-3 4-6 0-1.5-2-2.5-4-1" /> </svg>"##
        }
        "textH3" | "textH3Toggle" => {
            r##"<svg class="lucide lucide-heading-3" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M4 12h8" /> <path d="M4 18V6" /> <path d="M12 18V6" /> <path d="M17.5 10.5c1.7-1 3.5 0 3.5 1.5a2 2 0 0 1-2 2" /> <path d="M17 17.5c2 1.5 4 .3 4-1.5a2 2 0 0 0-2-2" /> </svg>"##
        }
        "textH4" | "textH4Toggle" => {
            r##"<svg class="lucide lucide-heading-4" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 18V6" /> <path d="M17 10v3a1 1 0 0 0 1 1h3" /> <path d="M21 10v8" /> <path d="M4 12h8" /> <path d="M4 18V6" /> </svg>"##
        }
        "listBullet" | "list-format" => {
            r##"<svg class="lucide lucide-list" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M3 5h.01" /> <path d="M3 12h.01" /> <path d="M3 19h.01" /> <path d="M8 5h13" /> <path d="M8 12h13" /> <path d="M8 19h13" /> </svg>"##
        }
        "listNumber" => {
            r##"<svg class="lucide lucide-list-ordered" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M11 5h10" /> <path d="M11 12h10" /> <path d="M11 19h10" /> <path d="M4 4h1v5" /> <path d="M4 9h2" /> <path d="M6.5 20H3.4c0-1 2.6-1.925 2.6-3.5a1.5 1.5 0 0 0-2.6-1.02" /> </svg>"##
        }
        "docSend" => {
            r##"<svg class="lucide lucide-file-output" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M14 2v5a1 1 0 0 0 1 1h5" /> <path d="M4 9.344V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2H6a2 2 0 0 1-1.821-1.172" /> <path d="m7 12-3 3" /> <path d="m7 18-3-3h8" /> </svg>"##
        }
        "listToggle" => {
            r##"<svg class="lucide lucide-list-collapse" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10 5h11" /> <path d="M10 12h11" /> <path d="M10 19h11" /> <path d="m3 10 3-3-3-3" /> <path d="m3 20 3-3-3-3" /> </svg>"##
        }
        "calloutBlock" | "format-suggest" => {
            r##"<svg class="lucide lucide-message-square-text" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z" /> <path d="M7 11h10" /> <path d="M7 15h6" /> <path d="M7 7h8" /> </svg>"##
        }
        "viewTable" => {
            r##"<svg class="lucide lucide-table" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 3v18" /> <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M3 9h18" /> <path d="M3 15h18" /> </svg>"##
        }
        "quote" => {
            r##"<svg class="lucide lucide-quote" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z" /> <path d="M5 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z" /> </svg>"##
        }
        "dashLong" => {
            r##"<svg class="lucide lucide-minus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M5 12h14" /> </svg>"##
        }
        "code" | "page-mono" | "code-mode" | "codeSmall" => {
            r##"<svg class="lucide lucide-code" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m16 18 6-6-6-6" /> <path d="m8 6-6 6 6 6" /> </svg>"##
        }
        "tableOfContents" | "page-contents" => {
            r##"<svg class="lucide lucide-list-tree" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M8 5h13" /> <path d="M13 12h8" /> <path d="M13 19h8" /> <path d="M3 10a2 2 0 0 0 2 2h3" /> <path d="M3 5v12a2 2 0 0 0 2 2h3" /> </svg>"##
        }
        "sumSquare" => {
            r##"<svg class="lucide lucide-square-sigma" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect x="3" y="3" width="18" height="18" rx="2" /> <path d="M15 9a1 1 0 0 0-.999-1H9.499a.5.5 0 0 0-.416.777l1.774 2.67a1 1 0 0 1 0 1.107l-1.774 2.67a.5.5 0 0 0 .416.776h4.602a.9.9 0 0 0 .9-.9" /> </svg>"##
        }
        "docHashtag" | "file-text" | "key-markdown" => {
            r##"<svg class="lucide lucide-file-text" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" /> <path d="M14 2v5a1 1 0 0 0 1 1h5" /> <path d="M10 9H8" /> <path d="M16 13H8" /> <path d="M16 17H8" /> </svg>"##
        }
        "tree-caret" | "find-toggle" | "toggle-arrow" | "right" => {
            r##"<svg class="lucide lucide-chevron-right" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m9 18 6-6-6-6" /> </svg>"##
        }
        "more" | "sec-more" | "fly-more" | "cell-options" => {
            r##"<svg class="lucide lucide-ellipsis" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="12" cy="12" r="1" /> <circle cx="19" cy="12" r="1" /> <circle cx="5" cy="12" r="1" /> </svg>"##
        }
        "star" | "key-popular" | "top-star" | "top-filled" => {
            r##"<svg class="lucide lucide-star" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z" /> </svg>"##
        }
        "rename" | "nav-rename" | "key-edit" => {
            r##"<svg class="lucide lucide-pencil" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z" /> <path d="m15 5 4 4" /> </svg>"##
        }
        "new-tab" => {
            r##"<svg class="lucide lucide-square-plus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M8 12h8" /> <path d="M12 8v8" /> </svg>"##
        }
        "search" | "lib-search" => {
            r##"<svg class="lucide lucide-search" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m21 21-4.34-4.34" /> <circle cx="11" cy="11" r="8" /> </svg>"##
        }
        "trash" | "trash-delete" => {
            r##"<svg class="lucide lucide-trash-2" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10 11v6" /> <path d="M14 11v6" /> <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" /> <path d="M3 6h18" /> <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" /> </svg>"##
        }
        "duplicate" | "copy-code" | "token-copy" => {
            r##"<svg class="lucide lucide-copy" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="14" height="14" x="8" y="8" rx="2" ry="2" /> <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" /> </svg>"##
        }
        "todo-check" | "check" | "sec-check" | "access-check" | "notify-check" => {
            r##"<svg class="lucide lucide-check" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M20 6 9 17l-5-5" /> </svg>"##
        }
        "wrap" | "code-wrap" => {
            r##"<svg class="lucide lucide-wrap-text" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m16 16-3 3 3 3" /> <path d="M3 12h14.5a1 1 0 0 1 0 7H13" /> <path d="M3 19h6" /> <path d="M3 5h18" /> </svg>"##
        }
        "backlink" => {
            r##"<svg class="lucide lucide-corner-up-left" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M20 20v-7a4 4 0 0 0-4-4H4" /> <path d="M9 14 4 9l5-5" /> </svg>"##
        }
        "token-globe" | "access-web" => {
            r##"<svg class="lucide lucide-globe" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="12" cy="12" r="10" /> <path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" /> <path d="M2 12h20" /> </svg>"##
        }
        "inline-math" | "tex-empty" | "format-equation" => {
            r##"<svg class="lucide lucide-sigma" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M18 7V5a1 1 0 0 0-1-1H6.5a.5.5 0 0 0-.4.8l4.5 6a2 2 0 0 1 0 2.4l-4.5 6a.5.5 0 0 0 .4.8H17a1 1 0 0 0 1-1v-2" /> </svg>"##
        }
        "trash-empty" => {
            r##"<svg class="lucide lucide-trash" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10 11v6" /> <path d="M14 11v6" /> <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" /> <path d="M3 6h18" /> <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" /> </svg>"##
        }
        "block-color" => {
            r##"<svg class="lucide lucide-palette" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.25a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8z" /> <circle cx="13.5" cy="6.5" r=".5" fill="black" /> <circle cx="17.5" cy="10.5" r=".5" fill="black" /> <circle cx="6.5" cy="12.5" r=".5" fill="black" /> <circle cx="8.5" cy="7.5" r=".5" fill="black" /> </svg>"##
        }
        "thread-count" | "nav-chat" => {
            r##"<svg class="lucide lucide-message-circle" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719" /> </svg>"##
        }
        "thread-send" => {
            r##"<svg class="lucide lucide-send" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10.03 15.76a3 3 0 0 0-1.8-1.8l-5.71-2.08a1 1 0 0 1 .1-1.8l17-7a1 1 0 0 1 1.3 1.3l-7 17a1 1 0 0 1-1.86-.04z" /> <path d="M20.7 3.3 9.34 14.66" /> </svg>"##
        }
        "search-settings" | "nav-custom" => {
            r##"<svg class="lucide lucide-sliders-horizontal" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10 5H3" /> <path d="M12 19H3" /> <path d="M14 3v4" /> <path d="M16 17v4" /> <path d="M21 12h-9" /> <path d="M21 19h-5" /> <path d="M21 5h-7" /> <path d="M8 10v4" /> <path d="M8 12H3" /> </svg>"##
        }
        "page-search" => {
            r##"<svg class="lucide lucide-file-search" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" /> <path d="M14 2v5a1 1 0 0 0 1 1h5" /> <circle cx="11.5" cy="14.5" r="2.5" /> <path d="M13.3 16.3 15 18" /> </svg>"##
        }
        "page-clipboard" => {
            r##"<svg class="lucide lucide-clipboard" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="8" height="4" x="8" y="2" rx="1" ry="1" /> <path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2" /> </svg>"##
        }
        "page-stack" => {
            r##"<svg class="lucide lucide-layers" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z" /> <path d="M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12" /> <path d="M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17" /> </svg>"##
        }
        "page-bell" => {
            r##"<svg class="lucide lucide-bell" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10.268 21a2 2 0 0 0 3.464 0" /> <path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326" /> </svg>"##
        }
        "page-local" | "page-import" => {
            r##"<svg class="lucide lucide-download" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 15V3" /> <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" /> <path d="m7 10 5 5 5-5" /> </svg>"##
        }
        "page-lock" | "nav-lock" => {
            r##"<svg class="lucide lucide-lock" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="11" x="3" y="11" rx="2" ry="2" /> <path d="M7 11V7a5 5 0 0 1 10 0v4" /> </svg>"##
        }
        "page-play" => {
            r##"<svg class="lucide lucide-play" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z" /> </svg>"##
        }
        "page-undo" => {
            r##"<svg class="lucide lucide-undo" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M3 7v6h6" /> <path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13" /> </svg>"##
        }
        "page-export" => {
            r##"<svg class="lucide lucide-upload" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 3v12" /> <path d="m17 8-5-5-5 5" /> <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" /> </svg>"##
        }
        "page-small" => {
            r##"<svg class="lucide lucide-case-sensitive" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m2 16 4.039-9.69a.5.5 0 0 1 .923 0L11 16" /> <path d="M22 9v7" /> <path d="M3.304 13h6.392" /> <circle cx="18.5" cy="12.5" r="3.5" /> </svg>"##
        }
        "page-wide" => {
            r##"<svg class="lucide lucide-move-horizontal" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m18 8 4 4-4 4" /> <path d="M2 12h20" /> <path d="m6 8-4 4 4 4" /> </svg>"##
        }
        "format-react" | "add-emoji" => {
            r##"<svg class="lucide lucide-smile-plus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M13.267 2.08a10 10 0 1 0 8.653 8.653" /> <path d="M15 10V9" /> <path d="M16 5h6" /> <path d="M16.472 15a6 6 0 0 1-8.943 0" /> <path d="M19 2v6" /> <path d="M9 10V9" /> </svg>"##
        }
        "page-discussions" => {
            r##"<svg class="lucide lucide-messages-square" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 10a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 14.286V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z" /> <path d="M20 9a2 2 0 0 1 2 2v10.286a.71.71 0 0 1-1.212.502l-2.202-2.202A2 2 0 0 0 17.172 19H10a2 2 0 0 1-2-2v-1" /> </svg>"##
        }
        "page-next" | "sec-move" | "table-right" => {
            r##"<svg class="lucide lucide-arrow-right" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M5 12h14" /> <path d="m12 5 7 7-7 7" /> </svg>"##
        }
        "grip" => {
            r##"<svg class="lucide lucide-grip-vertical" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="9" cy="12" r="1" /> <circle cx="9" cy="5" r="1" /> <circle cx="9" cy="19" r="1" /> <circle cx="15" cy="12" r="1" /> <circle cx="15" cy="5" r="1" /> <circle cx="15" cy="19" r="1" /> </svg>"##
        }
        "turn-block" => {
            r##"<svg class="lucide lucide-arrow-right-left" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m16 3 4 4-4 4" /> <path d="M20 7H4" /> <path d="m8 21-4-4 4-4" /> <path d="M4 17h16" /> </svg>"##
        }
        "quote-size" => {
            r##"<svg class="lucide lucide-move-vertical" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 2v20" /> <path d="m8 18 4 4 4-4" /> <path d="m8 6 4-4 4 4" /> </svg>"##
        }
        "preview-right" => {
            r##"<svg class="lucide lucide-panel-right" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M15 3v18" /> </svg>"##
        }
        "search-filter" | "lib-filter" | "notify-filter" => {
            r##"<svg class="lucide lucide-filter" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10 20a1 1 0 0 0 .553.895l2 1A1 1 0 0 0 14 21v-7a2 2 0 0 1 .517-1.341L21.74 4.67A1 1 0 0 0 21 3H3a1 1 0 0 0-.742 1.67l7.225 7.989A2 2 0 0 1 10 14z" /> </svg>"##
        }
        "open-sidebar" => {
            r##"<svg class="lucide lucide-panel-left-open" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M9 3v18" /> <path d="m14 9 3 3-3 3" /> </svg>"##
        }
        "add-cover" => {
            r##"<svg class="lucide lucide-image-plus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 5h6" /> <path d="M19 2v6" /> <path d="M21 11.5V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7.5" /> <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21" /> <circle cx="9" cy="9" r="2" /> </svg>"##
        }
        "add-comment" => {
            r##"<svg class="lucide lucide-message-square-plus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z" /> <path d="M12 8v6" /> <path d="M9 11h6" /> </svg>"##
        }
        "sec-up" => {
            r##"<svg class="lucide lucide-arrow-up" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m5 12 7-7 7 7" /> <path d="M12 19V5" /> </svg>"##
        }
        "sec-down" => {
            r##"<svg class="lucide lucide-arrow-down" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 5v14" /> <path d="m19 12-7 7-7-7" /> </svg>"##
        }
        "sec-sort" => {
            r##"<svg class="lucide lucide-arrow-up-down" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m21 16-4 4-4-4" /> <path d="M17 20V4" /> <path d="m3 8 4-4 4 4" /> <path d="M7 4v16" /> </svg>"##
        }
        "sec-show" | "nav-show" => {
            r##"<svg class="lucide lucide-eye" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" /> <circle cx="12" cy="12" r="3" /> </svg>"##
        }
        "sec-remove" | "find-close" | "toast-close" | "notify-close" | "beta-dismiss"
        | "tab-close" => {
            r##"<svg class="lucide lucide-x" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M18 6 6 18" /> <path d="m6 6 12 12" /> </svg>"##
        }
        "nav-home" => {
            r##"<svg class="lucide lucide-house" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8" /> <path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /> </svg>"##
        }
        "nav-hide" => {
            r##"<svg class="lucide lucide-eye-off" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.8 10.8 0 0 1-1.444 2.49" /> <path d="M14.084 14.158a3 3 0 0 1-4.242-4.242" /> <path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143" /> <path d="m2 2 20 20" /> </svg>"##
        }
        "help-control" => {
            r##"<svg class="lucide lucide-circle-help" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="12" cy="12" r="10" /> <path d="M9 9.5a3 2.5 0 0 1 6 0c0 2-2 2-3 3.5" /> <path d="M12 17h.01" /> </svg>"##
        }
        "help-docs" => {
            r##"<svg class="lucide lucide-book-open" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 5v16" /> <path d="M20.001 19A2 2 0 0 0 22 17V5a2 2 0 0 0-1.999-2L16 3.002A5 5 0 0 0 12 5a5 5 0 0 0-4-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 1.999 2H8a5 5 0 0 1 4 2 5 5 0 0 1 4-2z" /> </svg>"##
        }
        "key-desktop" => {
            r##"<svg class="lucide lucide-monitor" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="20" height="14" x="2" y="3" rx="2" /> <line x1="8" x2="16" y1="21" y2="21" /> <line x1="12" x2="12" y1="17" y2="21" /> </svg>"##
        }
        "key-create" => {
            r##"<svg class="lucide lucide-file-plus" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" /> <path d="M14 2v5a1 1 0 0 0 1 1h5" /> <path d="M9 15h6" /> <path d="M12 18v-6" /> </svg>"##
        }
        "key-commands" => {
            r##"<svg class="lucide lucide-command" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3" /> </svg>"##
        }
        "key-slash" => {
            r##"<svg class="lucide lucide-slash" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M22 2 2 22" /> </svg>"##
        }
        "pick-recent" => {
            r##"<svg class="lucide lucide-clock" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="12" cy="12" r="10" /> <path d="M12 6v6l4 2" /> </svg>"##
        }
        "pick-people" => {
            r##"<svg class="lucide lucide-smile" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M15 10V9" /> <path d="M16.472 15a6 6 0 0 1-8.943 0" /> <path d="M9 10V9" /> <circle cx="12" cy="12" r="10" /> </svg>"##
        }
        "pick-nature" => {
            r##"<svg class="lucide lucide-leaf" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M11 20a10 10 0 0 0 10-10 25.9 25.9 0 0 0-1.04-7.281 1 1 0 0 0-1.755-.325C15.833 5.5 13 5.5 9.8 6.1A7 7 0 0 0 11 20" /> <path d="M2 21a5 5 0 0 1 2.911-4.544C7.613 15.212 8.351 15.24 11 13" /> </svg>"##
        }
        "pick-food" => {
            r##"<svg class="lucide lucide-apple" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 6.528V3a1 1 0 0 1 1-1" /> <path d="M18.237 21A15 15 0 0 0 22 11a6 6 0 0 0-10-4.472A6 6 0 0 0 2 11a15.1 15.1 0 0 0 3.763 10 3 3 0 0 0 3.648.648 5.5 5.5 0 0 1 5.178 0A3 3 0 0 0 18.237 21" /> </svg>"##
        }
        "pick-ball" => {
            r##"<svg class="lucide lucide-volleyball" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M11 7a16 16 20 0 1 10.98 4.362" /> <path d="M12 12a13 13 0 0 1-8.66 5" /> <path d="M16.83 13.634a16 16 0 0 1-9.267 7.328" /> <path d="M20.66 17A13 13 0 0 0 12 12a13 13 0 0 1 0-10" /> <path d="M8.17 15.366a16 16 0 0 1-1.713-11.69" /> <circle cx="12" cy="12" r="10" /> </svg>"##
        }
        "pick-plane" => {
            r##"<svg class="lucide lucide-plane" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M17.8 19.2 16 11l3.5-3.5C21 6 21.5 4 21 3c-1-.5-3 0-4.5 1.5L13 8 4.8 6.2c-.5-.1-.9.1-1.1.5l-.3.5c-.2.5-.1 1 .3 1.3L9 12l-2 3H4l-1 1 3 2 2 3 1-1v-3l3-2 3.5 5.3c.3.4.8.5 1.3.3l.5-.2c.4-.3.6-.7.5-1.2" /> </svg>"##
        }
        "pick-bulb" => {
            r##"<svg class="lucide lucide-lightbulb" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5" /> <path d="M9 18h6" /> <path d="M10 22h4" /> </svg>"##
        }
        "pick-flag" => {
            r##"<svg class="lucide lucide-flag" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M4 22V4a1 1 0 0 1 .4-.8A6 6 0 0 1 8 2c3 0 5 2 7.333 2q2 0 3.067-.8A1 1 0 0 1 20 4v10a1 1 0 0 1-.4.8A6 6 0 0 1 16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.528" /> </svg>"##
        }
        "pick-shuffle" => {
            r##"<svg class="lucide lucide-shuffle" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m18 14 4 4-4 4" /> <path d="m18 2 4 4-4 4" /> <path d="M2 18h1.973a4 4 0 0 0 3.3-1.7l5.454-8.6a4 4 0 0 1 3.3-1.7H22" /> <path d="M2 6h1.972a4 4 0 0 1 3.6 2.2" /> <path d="M22 18h-6.041a4 4 0 0 1-3.3-1.8l-.359-.45" /> </svg>"##
        }
        "pick-pizza" => {
            r##"<svg class="lucide lucide-pizza" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m12 14-1 1" /> <path d="m13.75 18.25-1.25 1.42" /> <path d="M17.775 5.654a15.68 15.68 0 0 0-12.121 12.12" /> <path d="M18.8 9.3a1 1 0 0 0 2.1 7.7" /> <path d="M21.964 20.732a1 1 0 0 1-1.232 1.232l-18-5a1 1 0 0 1-.695-1.232A19.68 19.68 0 0 1 15.732 2.037a1 1 0 0 1 1.232.695z" /> </svg>"##
        }
        "pick-arrows" => {
            r##"<svg class="lucide lucide-move" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 2v20" /> <path d="m15 19-3 3-3-3" /> <path d="m19 9 3 3-3 3" /> <path d="M2 12h20" /> <path d="m5 9-3 3 3 3" /> <path d="m9 5 3-3 3 3" /> </svg>"##
        }
        "pick-cube" => {
            r##"<svg class="lucide lucide-box" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z" /> <path d="m3.3 7 8.7 5 8.7-5" /> <path d="M12 22V12" /> </svg>"##
        }
        "pick-circle" => {
            r##"<svg class="lucide lucide-circle" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="12" cy="12" r="10" /> </svg>"##
        }
        "pick-grid" | "footer-grid" => {
            r##"<svg class="lucide lucide-grid-2x2" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 3v18" /> <path d="M3 12h18" /> <rect x="3" y="3" width="18" height="18" rx="2" /> </svg>"##
        }
        "find-prev" => {
            r##"<svg class="lucide lucide-chevron-up" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m18 15-6-6-6 6" /> </svg>"##
        }
        "lib-settings" | "space-gear" => {
            r##"<svg class="lucide lucide-settings" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915" /> <circle cx="12" cy="12" r="3" /> </svg>"##
        }
        "library" => {
            r##"<svg class="lucide lucide-library" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m16 6 4 14" /> <path d="M12 6v14" /> <path d="M8 8v12" /> <path d="M4 4v16" /> </svg>"##
        }
        "templates" => {
            r##"<svg class="lucide lucide-layout-template" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="7" x="3" y="3" rx="1" /> <rect width="9" height="7" x="3" y="14" rx="1" /> <rect width="5" height="7" x="16" y="14" rx="1" /> </svg>"##
        }
        "setup-mic" => {
            r##"<svg class="lucide lucide-mic" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 19v3" /> <path d="M19 10v2a7 7 0 0 1-14 0v-2" /> <rect x="9" y="2" width="6" height="13" rx="3" /> </svg>"##
        }
        "setup-audio" => {
            r##"<svg class="lucide lucide-audio-lines" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M2 10v3" /> <path d="M6 6v11" /> <path d="M10 3v18" /> <path d="M14 8v7" /> <path d="M18 5v13" /> <path d="M22 10v3" /> </svg>"##
        }
        "setup-notes" => {
            r##"<svg class="lucide lucide-notebook-pen" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M13.4 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-7.4" /> <path d="M2 6h4" /> <path d="M2 10h4" /> <path d="M2 14h4" /> <path d="M2 18h4" /> <path d="M21.378 5.626a1 1 0 1 0-3.004-3.004l-5.01 5.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z" /> </svg>"##
        }
        "setup-share" => {
            r##"<svg class="lucide lucide-share-2" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="18" cy="5" r="3" /> <circle cx="6" cy="12" r="3" /> <circle cx="18" cy="19" r="3" /> <line x1="8.59" x2="15.42" y1="13.51" y2="17.49" /> <line x1="15.41" x2="8.59" y1="6.51" y2="10.49" /> </svg>"##
        }
        "setup-leads" => {
            r##"<svg class="lucide lucide-user-round" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <circle cx="12" cy="8" r="5" /> <path d="M20 21a8 8 0 0 0-16 0" /> </svg>"##
        }
        "notify-pin" => {
            r##"<svg class="lucide lucide-pin" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 17v5" /> <path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z" /> </svg>"##
        }
        "notify-unpin" => {
            r##"<svg class="lucide lucide-pin-off" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 17v5" /> <path d="M15 9.34V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H7.89" /> <path d="m2 2 20 20" /> <path d="M9 9v1.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h11" /> </svg>"##
        }
        "notify-unread" => {
            r##"<svg class="lucide lucide-mail" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m22 7-8.991 5.727a2 2 0 0 1-2.009 0L2 7" /> <rect x="2" y="4" width="20" height="16" rx="2" /> </svg>"##
        }
        "notify-archive" => {
            r##"<svg class="lucide lucide-archive" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="20" height="5" x="2" y="3" rx="1" /> <path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8" /> <path d="M10 12h4" /> </svg>"##
        }
        "notify-read" => {
            r##"<svg class="lucide lucide-mail-open" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M21.2 8.4c.5.38.8.97.8 1.6v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V10a2 2 0 0 1 .8-1.6l8-6a2 2 0 0 1 2.4 0z" /> <path d="m22 10-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 10" /> </svg>"##
        }
        "nav-recents" => {
            r##"<svg class="lucide lucide-history" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" /> <path d="M3 3v5h5" /> <path d="M12 7v5l4 2" /> </svg>"##
        }
        "new-window" => {
            r##"<svg class="lucide lucide-app-window" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect x="2" y="4" width="20" height="16" rx="2" /> <path d="M14 4v4" /> <path d="M18 4v4" /> <path d="M2 8h20" /> </svg>"##
        }
        "table-column" => {
            r##"<svg class="lucide lucide-columns-3" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M9 3v18" /> <path d="M15 3v18" /> </svg>"##
        }
        "table-row" => {
            r##"<svg class="lucide lucide-rows-3" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M21 9H3" /> <path d="M21 15H3" /> </svg>"##
        }
        "table-left" => {
            r##"<svg class="lucide lucide-arrow-left" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m12 19-7-7 7-7" /> <path d="M19 12H5" /> </svg>"##
        }
        "table-clear" | "table-clear-axis" => {
            r##"<svg class="lucide lucide-eraser" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M21 21H8a2 2 0 0 1-1.42-.587l-3.994-3.999a2 2 0 0 1 0-2.828l10-10a2 2 0 0 1 2.829 0l5.999 6a2 2 0 0 1 0 2.828L12.834 21" /> <path d="m5.082 11.09 8.828 8.828" /> </svg>"##
        }
        "table-merge" => {
            r##"<svg class="lucide lucide-merge" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m8 6 4-4 4 4" /> <path d="M12 2v10.3a4 4 0 0 1-1.172 2.872L4 22" /> <path d="m20 22-5-5" /> </svg>"##
        }
        "table-unmerge" => {
            r##"<svg class="lucide lucide-split" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 3h5v5" /> <path d="M8 3H3v5" /> <path d="M12 22v-8.3a4 4 0 0 0-1.172-2.872L3 3" /> <path d="m15 9 6-6" /> </svg>"##
        }
        "app-menu" => {
            r##"<svg class="lucide lucide-menu" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M4 5h16" /> <path d="M4 12h16" /> <path d="M4 19h16" /> </svg>"##
        }
        "left" => {
            r##"<svg class="lucide lucide-chevron-left" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="m15 18-6-6 6-6" /> </svg>"##
        }
        "panel" => {
            r##"<svg class="lucide lucide-panel-left" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M9 3v18" /> </svg>"##
        }
        "compose" => {
            r##"<svg class="lucide lucide-square-pen" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" /> <path d="M18.375 2.625a1 1 0 0 1 3 3l-9.013 9.014a2 2 0 0 1-.853.505l-2.873.84a.5.5 0 0 1-.62-.62l.84-2.873a2 2 0 0 1 .506-.852z" /> </svg>"##
        }
        "inbox" => {
            r##"<svg class="lucide lucide-inbox" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <polyline points="22 12 16 12 14 15 10 15 8 12 2 12" /> <path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11" /> </svg>"##
        }
        "tab-group" => {
            r##"<svg class="lucide lucide-panels-top-left" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <rect width="18" height="18" x="3" y="3" rx="2" /> <path d="M3 9h18" /> <path d="M9 21V9" /> </svg>"##
        }
        "textBoldSmall" => {
            r##"<svg class="lucide lucide-bold" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8" /> </svg>"##
        }
        "textItalicSmall" => {
            r##"<svg class="lucide lucide-italic" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <line x1="19" x2="10" y1="4" y2="4" /> <line x1="14" x2="5" y1="20" y2="20" /> <line x1="15" x2="9" y1="4" y2="20" /> </svg>"##
        }
        "textUnderlineSmall" => {
            r##"<svg class="lucide lucide-underline" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M6 4v6a6 6 0 0 0 12 0V4" /> <line x1="4" x2="20" y1="20" y2="20" /> </svg>"##
        }
        "textStrikethroughSmall" => {
            r##"<svg class="lucide lucide-strikethrough" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" > <path d="M16 4H9a3 3 0 0 0-2.83 4" /> <path d="M14 12a4 4 0 0 1 0 8H6" /> <line x1="4" x2="20" y1="12" y2="12" /> </svg>"##
        }
        _ => return None,
    })
}
#[cfg(test)]
pub const CONTROL_NAMES: &[&str] = &[
    "pill-checkmarkCircleFill",
    "pill-textFormat",
    "pill-person",
    "pill-pageEmpty",
    "pill-linkSmall",
    "pill-teamspace",
    "pill-viewCalendar",
    "pill-arrowChevronSingleDownSmall",
    "pill-plusSmall",
    "textNormal",
    "checklist",
    "textH1",
    "textH2",
    "textH3",
    "textH4",
    "listBullet",
    "listNumber",
    "page",
    "docSend",
    "listToggle",
    "calloutBlock",
    "viewTable",
    "quote",
    "dashLong",
    "code",
    "tableOfContents",
    "sumSquare",
    "docHashtag",
    "textH1Toggle",
    "textH2Toggle",
    "textH3Toggle",
    "textH4Toggle",
    "tree-caret",
    "more",
    "file-text",
    "file",
    "star",
    "rename",
    "link",
    "new-tab",
    "search",
    "trash",
    "duplicate",
    "todo-check",
    "check",
    "down",
    "wrap",
    "copy-code",
    "backlink",
    "token-globe",
    "token-copy",
    "mention-person",
    "mention-page",
    "inline-math",
    "tex-empty",
    "trash-delete",
    "trash-empty",
    "block-color",
    "thread-count",
    "thread-send",
    "search-settings",
    "search-person",
    "search-calendar",
    "page-search",
    "page-clipboard",
    "page-stack",
    "page-format",
    "page-bell",
    "page-local",
    "page-lock",
    "page-play",
    "page-undo",
    "page-import",
    "page-export",
    "page-default",
    "page-serif",
    "page-mono",
    "page-small",
    "page-wide",
    "format-react",
    "format-suggest",
    "format-equation",
    "page-contents",
    "page-discussions",
    "page-next",
    "grip",
    "block-plus",
    "turn-block",
    "quote-size",
    "list-format",
    "code-mode",
    "preview-right",
    "search-filter",
    "code-wrap",
    "open-sidebar",
    "add-emoji",
    "add-cover",
    "add-comment",
    "sec-more",
    "fly-more",
    "sec-up",
    "sec-down",
    "sec-sort",
    "sec-show",
    "sec-remove",
    "sec-move",
    "sec-check",
    "fly-empty",
    "nav-home",
    "nav-chat",
    "nav-meetings",
    "nav-show",
    "nav-hide",
    "nav-rename",
    "help-control",
    "help-docs",
    "key-popular",
    "key-desktop",
    "key-markdown",
    "key-edit",
    "key-create",
    "key-commands",
    "key-slash",
    "key-down",
    "pick-recent",
    "pick-people",
    "pick-nature",
    "pick-food",
    "pick-ball",
    "pick-plane",
    "pick-bulb",
    "pick-flag",
    "pick-shuffle",
    "pick-pizza",
    "pick-arrows",
    "pick-cube",
    "pick-circle",
    "pick-grid",
    "find-prev",
    "find-next",
    "find-toggle",
    "find-close",
    "toast-close",
    "access-web",
    "access-down",
    "access-check",
    "top-link",
    "top-star",
    "top-filled",
    "lib-settings",
    "lib-search",
    "lib-filter",
    "library",
    "templates",
    "space-arrow",
    "space-add",
    "space-gear",
    "space-people",
    "setup-blank",
    "setup-calendar",
    "setup-mic",
    "setup-audio",
    "setup-notes",
    "setup-share",
    "setup-team",
    "setup-leads",
    "setup-link",
    "notify-pin",
    "notify-unpin",
    "notify-close",
    "notify-filter",
    "notify-check",
    "notify-unread",
    "notify-archive",
    "notify-read",
    "nav-custom",
    "nav-recents",
    "nav-lock",
    "nav-add",
    "footer-grid",
    "new-window",
    "table-column",
    "table-row",
    "table-left",
    "table-right",
    "table-clear",
    "table-clear-axis",
    "table-merge",
    "table-unmerge",
    "beta-dismiss",
    "cell-options",
    "toggle-arrow",
    "app-menu",
    "left",
    "right",
    "panel",
    "compose",
    "inbox",
    "tab-group",
    "tab-close",
    "plus",
    "textBoldSmall",
    "textItalicSmall",
    "textUnderlineSmall",
    "textStrikethroughSmall",
    "codeSmall",
    "linkSmall",
];
pub const COPY_LINK: &str = "Copy Link";
pub const REFRESH_TAB: &str = "Refresh Tab";
pub const DUPLICATE_TAB: &str = "Duplicate Tab";
pub const UNPIN_TAB: &str = "Unpin Tab";
pub const PIN_TAB: &str = "Pin Tab";
pub const UNGROUP_TAB: &str = "Ungroup Tab";
pub const MOVE_TO: &str = "Move to";
pub const MOVE_TO_NEW_TAB_GROUP: &str = "New Tab Group";
pub const MOVE_TO_SUBMENU_NEW_WINDOW: &str = "New Window";
pub const ADD_TAB_TO_NEW_TAB_GROUP: &str = "Add Tab to New Group";
pub const MOVE_TO_NEW_WINDOW: &str = "Move Tab to New Window";
pub const REOPEN_CLOSED_TAB: &str = "Reopen Last Closed Tab";
pub const CLOSE_TAB: &str = "Close Tab";
pub const CLOSE_OTHER_TABS: &str = "Close Other Tabs";
pub const CLOSE_TABS_TO_RIGHT: &str = "Close Tabs to the Right";
pub const CLOSE_TABS_TO_LEFT: &str = "Close Tabs to the Left";
