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
    "icons/alert-circle.svg" => "alert-circle.svg",
    "icons/archive.svg" => "archive.svg",
    "icons/bell.svg" => "bell.svg",
    "icons/book.svg" => "book.svg",
    "icons/brand-google.svg" => "brand-google.svg",
    "icons/calendar.svg" => "calendar.svg",
    "icons/chart-pie.svg" => "chart-pie.svg",
    "icons/check.svg" => "check.svg",
    "icons/chevron-down.svg" => "chevron-down.svg",
    "icons/chevron-left.svg" => "chevron-left.svg",
    "icons/chevron-right.svg" => "chevron-right.svg",
    "icons/clock.svg" => "clock.svg",
    "icons/cloud.svg" => "cloud.svg",
    "icons/code.svg" => "code.svg",
    "icons/command.svg" => "command.svg",
    "icons/download.svg" => "download.svg",
    "icons/external-link.svg" => "external-link.svg",
    "icons/file-text.svg" => "file-text.svg",
    "icons/flag.svg" => "flag.svg",
    "icons/folder.svg" => "folder.svg",
    "icons/folder-open.svg" => "folder-open.svg",
    "icons/frown.svg" => "frown.svg",
    "icons/grip-vertical.svg" => "grip-vertical.svg",
    "icons/inbox.svg" => "inbox.svg",
    "icons/layout-kanban.svg" => "layout-kanban.svg",
    "icons/list.svg" => "list.svg",
    "icons/lock.svg" => "lock.svg",
    "icons/logo.svg" => "logo.svg",
    "icons/logout.svg" => "logout.svg",
    "icons/map-pin.svg" => "map-pin.svg",
    "icons/math.svg" => "math.svg",
    "icons/meh.svg" => "meh.svg",
    "icons/minus.svg" => "minus.svg",
    "icons/moon.svg" => "moon.svg",
    "icons/paperclip.svg" => "paperclip.svg",
    "icons/plus.svg" => "plus.svg",
    "icons/redo.svg" => "redo.svg",
    "icons/refresh.svg" => "refresh.svg",
    "icons/repeat.svg" => "repeat.svg",
    "icons/search.svg" => "search.svg",
    "icons/settings.svg" => "settings.svg",
    "icons/smile.svg" => "smile.svg",
    "icons/star.svg" => "star.svg",
    "icons/sun.svg" => "sun.svg",
    "icons/table.svg" => "table.svg",
    "icons/tag.svg" => "tag.svg",
    "icons/template.svg" => "template.svg",
    "icons/timeline.svg" => "timeline.svg",
    "icons/trash.svg" => "trash.svg",
    "icons/undo.svg" => "undo.svg",
    "icons/unlock.svg" => "unlock.svg",
    "icons/user-circle.svg" => "user-circle.svg",
    "icons/x.svg" => "x.svg",
    "icons/zap.svg" => "zap.svg",
);

#[cfg(test)]
pub(crate) fn registered_icon_paths() -> Vec<&'static str> {
    NOTO_ICONS.iter().map(|(path, _)| *path).collect()
}

#[derive(Clone, Copy, Default)]
pub(crate) struct NotoAssets;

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
