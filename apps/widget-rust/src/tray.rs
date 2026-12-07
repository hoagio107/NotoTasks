use muda::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use notoplus_domain::i18n::strings_for;
use notoplus_domain::models::LocaleMode;
use std::sync::Arc;
use tray_icon::TrayIconEvent;
use tray_icon::menu::MenuId;
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const ID_TOGGLE_SHOW: &str = "noto.widget.toggle_show";
const ID_QUICK_ADD: &str = "noto.widget.quick_add";
const ID_OPEN_APP: &str = "noto.widget.open_app";
const ID_STARTUP: &str = "noto.widget.startup";
const ID_QUIT: &str = "noto.widget.quit";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrayAction {
    ToggleShow,
    QuickAdd,
    OpenDesktopApp,
    ToggleStartup,
    Quit,
}

pub(crate) struct WidgetTray {
    _tray_icon: TrayIcon,
    startup_item: CheckMenuItem,
    toggle_item: MenuItem,
    quick_add_item: MenuItem,
    open_app_item: MenuItem,
    quit_item: MenuItem,
}

fn generate_tray_icon_rgba() -> Icon {
    const SIZE: u32 = 16;
    let mut rgba = vec![0_u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let idx = ((y * SIZE + x) * 4) as usize;
            let in_box = (1..=14).contains(&x) && (1..=14).contains(&y);
            let is_corner = (x == 1 || x == 14) && (y == 1 || y == 14);
            if in_box && !is_corner {
                let is_border = x == 1 || x == 14 || y == 1 || y == 14;
                let is_check = (x == 4 && y == 8)
                    || (x == 5 && y == 9)
                    || (x == 6 && y == 10)
                    || (x == 7 && y == 9)
                    || (x == 8 && y == 8)
                    || (x == 9 && y == 7)
                    || (x == 10 && y == 6)
                    || (x == 11 && y == 5);
                if is_check {
                    rgba[idx..idx + 4].copy_from_slice(&[250, 250, 250, 255]);
                } else if is_border {
                    rgba[idx..idx + 4].copy_from_slice(&[64, 64, 64, 255]);
                } else {
                    rgba[idx..idx + 4].copy_from_slice(&[14, 14, 16, 255]);
                }
            }
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).unwrap_or_else(|_| {
        let fallback: Vec<u8> = std::iter::repeat_n([14_u8, 14, 16, 255], 16)
            .flatten()
            .collect();
        #[expect(
            clippy::expect_used,
            reason = "4x4 RGBA buffer length (64 bytes) is exact and static"
        )]
        Icon::from_rgba(fallback, 4, 4).expect("static 4x4 tray icon RGBA")
    })
}

impl WidgetTray {
    pub(crate) fn new(
        locale: LocaleMode,
        startup_enabled: bool,
        on_action: impl Fn(TrayAction) + Send + Sync + 'static,
    ) -> Option<Self> {
        let strings = strings_for(locale);
        let toggle_item = MenuItem::with_id(ID_TOGGLE_SHOW, "Show / Hide", true, None);
        let quick_add_item = MenuItem::with_id(ID_QUICK_ADD, strings.add_btn, true, None);
        let open_app_item = MenuItem::with_id(ID_OPEN_APP, strings.open_app, true, None);
        let startup_item = CheckMenuItem::with_id(
            ID_STARTUP,
            strings.startup_label,
            true,
            startup_enabled,
            None,
        );
        let quit_item = MenuItem::with_id(ID_QUIT, "Quit", true, None);

        let menu = Menu::new();
        let _ = menu.append(&toggle_item);
        let _ = menu.append(&quick_add_item);
        let _ = menu.append(&open_app_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&startup_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(strings.app_title)
            .with_icon(generate_tray_icon_rgba())
            .build()
            .ok()?;

        let cb_menu: Arc<dyn Fn(TrayAction) + Send + Sync> = Arc::new(on_action);
        let cb_click = Arc::clone(&cb_menu);

        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let action = match event.id() {
                id if *id == MenuId::new(ID_TOGGLE_SHOW) => Some(TrayAction::ToggleShow),
                id if *id == MenuId::new(ID_QUICK_ADD) => Some(TrayAction::QuickAdd),
                id if *id == MenuId::new(ID_OPEN_APP) => Some(TrayAction::OpenDesktopApp),
                id if *id == MenuId::new(ID_STARTUP) => Some(TrayAction::ToggleStartup),
                id if *id == MenuId::new(ID_QUIT) => Some(TrayAction::Quit),
                _ => None,
            };
            if let Some(act) = action {
                cb_menu(act);
            }
        }));

        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::DoubleClick { .. } = event {
                cb_click(TrayAction::ToggleShow);
            }
        }));

        let instance = Self {
            _tray_icon: tray_icon,
            startup_item,
            toggle_item,
            quick_add_item,
            open_app_item,
            quit_item,
        };
        instance.sync_labels(locale, startup_enabled);
        Some(instance)
    }

    pub(crate) fn sync_labels(&self, locale: LocaleMode, startup_enabled: bool) {
        let strings = strings_for(locale);
        self.startup_item.set_checked(startup_enabled);
        self.startup_item.set_text(strings.startup_label);
        self.open_app_item.set_text(strings.open_app);
        match locale {
            LocaleMode::Vi => {
                self.toggle_item.set_text("Hiện / Ẩn Widget");
                self.quick_add_item.set_text("Thêm nhanh công việc");
                self.quit_item.set_text("Thoát Widget");
            }
            LocaleMode::En => {
                self.toggle_item.set_text("Show / Hide Widget");
                self.quick_add_item.set_text("Quick Add Task");
                self.quit_item.set_text("Quit Widget");
            }
        }
    }
}
