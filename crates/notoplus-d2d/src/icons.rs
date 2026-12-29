//! Centralized Segoe Fluent Icons / Segoe MDL2 Assets shared Unicode glyph constants.
//! Every glyph below exists in both Windows 11 `Segoe Fluent Icons` and Windows 10 `Segoe MDL2 Assets`.

pub const CHECK: &str = "\u{E73E}";
pub const CHECK_BOX: &str = "\u{E73A}";
pub const CIRCLE_RING: &str = "\u{EA3A}";
pub const ADD: &str = "\u{E710}";
pub const CLOSE: &str = "\u{E711}";
pub const DELETE: &str = "\u{E74D}";
pub const EDIT: &str = "\u{E70F}";
pub const COPY: &str = "\u{E8C8}";
pub const CALENDAR: &str = "\u{E787}";
pub const CALENDAR_DAY: &str = "\u{E8BF}";
pub const CLOCK: &str = "\u{E823}";
pub const ALARM: &str = "\u{E916}";
pub const BELL: &str = "\u{EA8F}";
pub const REPEAT: &str = "\u{E8EE}";
pub const FLAG: &str = "\u{E7C1}";
pub const TAG: &str = "\u{E8EC}";
pub const FOLDER: &str = "\u{E8B7}";
pub const INBOX: &str = "\u{E896}";
pub const SUN: &str = "\u{E706}";
pub const MOON: &str = "\u{E708}";
pub const SPARKLE: &str = "\u{E734}";
pub const TIMER: &str = "\u{E916}";
pub const SEARCH: &str = "\u{E721}";
pub const SETTINGS: &str = "\u{E713}";
pub const CLOUD: &str = "\u{E753}";
pub const SYNC: &str = "\u{E895}";
pub const CHEVRON_LEFT: &str = "\u{E76B}";
pub const CHEVRON_RIGHT: &str = "\u{E76C}";
pub const CHEVRON_DOWN: &str = "\u{E70D}";
pub const CHEVRON_UP: &str = "\u{E70E}";
pub const MINIMIZE: &str = "\u{E921}";
pub const MAXIMIZE: &str = "\u{E922}";
pub const RESTORE: &str = "\u{E923}";
pub const MORE: &str = "\u{E712}";
pub const PLAY: &str = "\u{E768}";
pub const PAUSE: &str = "\u{E769}";
pub const STOP: &str = "\u{E71A}";
pub const RESET: &str = "\u{E72C}";
pub const FILTER: &str = "\u{E71C}";
pub const SORT: &str = "\u{E8CB}";
pub const CHART: &str = "\u{E9D9}";
pub const MATRIX: &str = "\u{F0E2}";
pub const KANBAN: &str = "\u{E8FD}";
pub const GANTT: &str = "\u{E8B1}";
pub const LIST: &str = "\u{EA37}";
pub const WARNING: &str = "\u{E7BA}";
pub const INFO: &str = "\u{E946}";
pub const UNDO: &str = "\u{E7A7}";
pub const REDO: &str = "\u{E7A6}";
pub const PIN: &str = "\u{E718}";
pub const DOWNLOAD: &str = "\u{E896}";
pub const REFRESH: &str = "\u{E72C}";
pub const MENU: &str = "\u{E700}";
pub const SIDEBAR: &str = "\u{E8A0}";
pub const PALETTE: &str = "\u{E790}";
pub const LINK: &str = "\u{E71B}";
pub const CHECK_ALL: &str = "\u{E8FB}";
pub const CANCEL_CIRCLE: &str = "\u{E711}";
pub const HOME: &str = "\u{E80F}";
pub const USER: &str = "\u{E77B}";
pub const EXTERNAL_LINK: &str = "\u{E8A7}";
pub const MINUS: &str = "\u{E738}";
pub const BOLT: &str = "\u{E945}";
pub const HEART: &str = "\u{EB51}";
pub const PIE_CHART: &str = "\u{EB05}";
pub const SIDEBAR_COLLAPSE: &str = "\u{E89F}";
pub const SIDEBAR_EXPAND: &str = "\u{E8A0}";
pub const HOURGLASS: &str = "\u{E917}";
pub const FOLDER_OPEN: &str = "\u{E838}";
pub const GLOBE: &str = "\u{E774}";
pub const SAVE: &str = "\u{E74E}";
pub const FLAME: &str = "\u{E945}";
pub const TARGET: &str = "\u{E81D}";
pub const SUNRISE: &str = "\u{E706}";
pub const MORE_VERTICAL: &str = "\u{E712}";
pub const ARCHIVE: &str = "\u{E7B8}";
pub const GRIP: &str = "\u{E700}";
pub const BOOK: &str = "\u{E736}";
pub const ROCKET: &str = "\u{E806}";
pub const STAR: &str = "\u{E734}";
pub const BULB: &str = "\u{EA80}";
pub const BRIEFCASE: &str = "\u{E821}";
pub const CODE: &str = "\u{E943}";
pub const MUSIC: &str = "\u{EC4F}";
pub const SHOPPING: &str = "\u{E7BF}";
pub const COFFEE: &str = "\u{EC32}";
pub const GRADUATION: &str = "\u{E7BE}";
pub const LAYER: &str = "\u{E81E}";
pub const SHIELD: &str = "\u{EA18}";
pub const CHECK_CIRCLE: &str = "\u{E73E}";
pub const LINE_CHART: &str = "\u{E9D2}";
pub const LOADER: &str = "\u{E895}";
pub const TRASH_RESTORE: &str = "\u{E777}";
pub const ARROW_RIGHT: &str = "\u{E72A}";
pub const ARROW_LEFT: &str = "\u{E72B}";
pub const BUG: &str = "\u{EBE8}";
pub const VOLUME: &str = "\u{E767}";
pub const SLIDERS: &str = "\u{E9E9}";
pub const KEYBOARD: &str = "\u{E765}";
pub const ATTACH: &str = "\u{E723}";
pub const CLOUD_DOWNLOAD: &str = "\u{EBD3}";

/// Maps GPUI project icon IDs (`"folder"`, `"briefcase"`, `"code"`, etc.) to Segoe Fluent glyphs.
#[must_use]
pub fn project_icon_glyph(icon: Option<&str>) -> &'static str {
    match icon.unwrap_or("folder") {
        "briefcase" | "work" => BRIEFCASE,
        "code" | "terminal" => CODE,
        "book" | "book-open" => BOOK,
        "rocket" => ROCKET,
        "star" => STAR,
        "heart" => HEART,
        "home" => HOME,
        "globe" => GLOBE,
        "music" => MUSIC,
        "shopping" | "cart" => SHOPPING,
        "coffee" => COFFEE,
        "graduation" | "school" => GRADUATION,
        "target" => TARGET,
        "flame" | "zap" => BOLT,
        "shield" => SHIELD,
        "layers" => LAYER,
        _ => FOLDER,
    }
}

/// Maps GPUI habit icon IDs (`"flame"`, `"heart"`, `"book"`, etc.) to Segoe Fluent glyphs.
#[must_use]
pub fn habit_icon_glyph(icon: &str) -> &'static str {
    match icon {
        "heart" => HEART,
        "book" => BOOK,
        "sun" => SUN,
        "moon" => MOON,
        "target" => TARGET,
        "rocket" => ROCKET,
        "star" => STAR,
        "zap" => BOLT,
        "bulb" | "lightbulb" => BULB,
        _ => FLAME,
    }
}
