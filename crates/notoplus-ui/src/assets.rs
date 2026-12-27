use gpui::{AssetSource, Result, SharedString};
use gpui_kit_assets::Assets as KitAssets;
use std::borrow::Cow;

macro_rules! noto_icons {
    ($($path:literal => $file:literal),* $(,)?) => {
        const NOTO_ICONS: &[(&str, &[u8])] = &[
            $(($path, include_bytes!(concat!("../assets/icons/", $file))),)*
        ];
    };
}

noto_icons!(
    "icons/adjustments.svg" => "adjustments.svg",
    "icons/alarm.svg" => "alarm.svg",
    "icons/alert-circle.svg" => "alert-circle.svg",
    "icons/archive.svg" => "archive.svg",
    "icons/arrow-right.svg" => "arrow-right.svg",
    "icons/bell.svg" => "bell.svg",
    "icons/bell-ringing.svg" => "bell-ringing.svg",
    "icons/book.svg" => "book.svg",
    "icons/brand-google.svg" => "brand-google.svg",
    "icons/briefcase.svg" => "briefcase.svg",
    "icons/bug.svg" => "bug.svg",
    "icons/bulb.svg" => "bulb.svg",
    "icons/calendar.svg" => "calendar.svg",
    "icons/calendar-plus-7.svg" => "calendar-plus-7.svg",
    "icons/chart-pie.svg" => "chart-pie.svg",
    "icons/check.svg" => "check.svg",
    "icons/checks.svg" => "checks.svg",
    "icons/chevron-down.svg" => "chevron-down.svg",
    "icons/chevron-left.svg" => "chevron-left.svg",
    "icons/chevron-right.svg" => "chevron-right.svg",
    "icons/chevron-up.svg" => "chevron-up.svg",
    "icons/circle-minus.svg" => "circle-minus.svg",
    "icons/circle-x.svg" => "circle-x.svg",
    "icons/clock.svg" => "clock.svg",
    "icons/cloud.svg" => "cloud.svg",
    "icons/code.svg" => "code.svg",
    "icons/command.svg" => "command.svg",
    "icons/copy.svg" => "copy.svg",
    "icons/dots.svg" => "dots.svg",
    "icons/dots-vertical.svg" => "dots-vertical.svg",
    "icons/download.svg" => "download.svg",
    "icons/external-link.svg" => "external-link.svg",
    "icons/file-text.svg" => "file-text.svg",
    "icons/filter.svg" => "filter.svg",
    "icons/flag.svg" => "flag.svg",
    "icons/flame.svg" => "flame.svg",
    "icons/folder.svg" => "folder.svg",
    "icons/folder-open.svg" => "folder-open.svg",
    "icons/folder-symlink.svg" => "folder-symlink.svg",
    "icons/frown.svg" => "frown.svg",
    "icons/grip-vertical.svg" => "grip-vertical.svg",
    "icons/heart.svg" => "heart.svg",
    "icons/home.svg" => "home.svg",
    "icons/hourglass.svg" => "hourglass.svg",
    "icons/inbox.svg" => "inbox.svg",
    "icons/info-circle.svg" => "info-circle.svg",
    "icons/layout-grid.svg" => "layout-grid.svg",
    "icons/layout-kanban.svg" => "layout-kanban.svg",
    "icons/layout-sidebar-left-collapse.svg" => "layout-sidebar-left-collapse.svg",
    "icons/layout-sidebar-left-expand.svg" => "layout-sidebar-left-expand.svg",
    "icons/list.svg" => "list.svg",
    "icons/loader.svg" => "loader.svg",
    "icons/lock.svg" => "lock.svg",
    "icons/logo.svg" => "logo.svg",
    "icons/logout.svg" => "logout.svg",
    "icons/map-pin.svg" => "map-pin.svg",
    "icons/math.svg" => "math.svg",
    "icons/meh.svg" => "meh.svg",
    "icons/minus.svg" => "minus.svg",
    "icons/moon.svg" => "moon.svg",
    "icons/music.svg" => "music.svg",
    "icons/network.svg" => "network.svg",
    "icons/notoplus-logo.png" => "notoplus-logo.png",
    "icons/palette.svg" => "palette.svg",
    "icons/paperclip.svg" => "paperclip.svg",
    "icons/pencil.svg" => "pencil.svg",
    "icons/pin.svg" => "pin.svg",
    "icons/player-pause.svg" => "player-pause.svg",
    "icons/player-play.svg" => "player-play.svg",
    "icons/player-skip-forward.svg" => "player-skip-forward.svg",
    "icons/player-stop.svg" => "player-stop.svg",
    "icons/plus.svg" => "plus.svg",
    "icons/redo.svg" => "redo.svg",
    "icons/refresh.svg" => "refresh.svg",
    "icons/repeat.svg" => "repeat.svg",
    "icons/rocket.svg" => "rocket.svg",
    "icons/rotate-2.svg" => "rotate-2.svg",
    "icons/search.svg" => "search.svg",
    "icons/settings.svg" => "settings.svg",
    "icons/shopping-cart.svg" => "shopping-cart.svg",
    "icons/smile.svg" => "smile.svg",
    "icons/sort-ascending.svg" => "sort-ascending.svg",
    "icons/square-check.svg" => "square-check.svg",
    "icons/star.svg" => "star.svg",
    "icons/sun.svg" => "sun.svg",
    "icons/sunrise.svg" => "sunrise.svg",
    "icons/tab-flare-left.svg" => "tab-flare-left.svg",
    "icons/tab-flare-left-arc.svg" => "tab-flare-left-arc.svg",
    "icons/tab-flare-right.svg" => "tab-flare-right.svg",
    "icons/tab-flare-right-arc.svg" => "tab-flare-right-arc.svg",
    "icons/table.svg" => "table.svg",
    "icons/tag.svg" => "tag.svg",
    "icons/target.svg" => "target.svg",
    "icons/template.svg" => "template.svg",
    "icons/timeline.svg" => "timeline.svg",
    "icons/trash.svg" => "trash.svg",
    "icons/undo.svg" => "undo.svg",
    "icons/unlock.svg" => "unlock.svg",
    "icons/user-circle.svg" => "user-circle.svg",
    "icons/x.svg" => "x.svg",
    "icons/zap.svg" => "zap.svg",
);

#[must_use]
pub fn registered_icon_paths() -> Vec<&'static str> {
    NOTO_ICONS.iter().map(|(path, _)| *path).collect()
}

#[derive(Clone, Copy, Default)]
pub struct NotoAssets;

impl AssetSource for NotoAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = NOTO_ICONS.iter().find(|(p, _)| *p == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        KitAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items: Vec<SharedString> = NOTO_ICONS
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, _)| SharedString::from(*p))
            .collect();
        if let Ok(mut fallback) = KitAssets.list(path) {
            items.append(&mut fallback);
        }
        Ok(items)
    }
}
