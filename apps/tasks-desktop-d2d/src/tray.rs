//! System tray icon & menu matching GPUI `apps/tasks-desktop/src/shell/desktop_tray.rs` 1:1.

use crate::state::{WorkerEvent, WorkerQueue};
use muda::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use notoplus_d2d::backend::WindowHandle;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::LocaleMode;
use parking_lot::Mutex;
use std::sync::Arc;
use tray_icon::menu::MenuId;
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

const ID_SHOW_HIDE: &str = "noto.d2d.show_hide";
const ID_QUICK_ADD: &str = "noto.d2d.quick_add";
const ID_WIDGET_QUICK_ADD: &str = "noto.d2d.widget_quick_add";
const ID_SYNC_NOW: &str = "noto.d2d.sync_now";
const ID_STARTUP: &str = "noto.d2d.startup";
const ID_QUIT: &str = "noto.d2d.quit";

pub(crate) struct DesktopTrayController {
    _tray_icon: TrayIcon,
    show_hide_item: MenuItem,
    quick_add_item: MenuItem,
    widget_quick_add_item: MenuItem,
    sync_now_item: MenuItem,
    startup_item: CheckMenuItem,
    quit_item: MenuItem,
}

fn generate_desktop_tray_icon_rgba() -> Icon {
    const SIZE: u32 = 16;
    let mut rgba = vec![0_u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let idx = ((y * SIZE + x) * 4) as usize;
            let in_box = (1..=14).contains(&x) && (1..=14).contains(&y);
            let is_corner = (x == 1 || x == 14) && (y == 1 || y == 14);
            if in_box && !is_corner {
                let is_border = x == 1 || x == 14 || y == 1 || y == 14;
                let is_n_glyph = (x == 4 && (4..=11).contains(&y))
                    || (x == 11 && (4..=11).contains(&y))
                    || ((5..=10).contains(&x) && y == x);
                if is_n_glyph {
                    rgba[idx..idx + 4].copy_from_slice(&[250, 250, 250, 255]);
                } else if is_border {
                    rgba[idx..idx + 4].copy_from_slice(&[59, 130, 246, 255]);
                } else {
                    rgba[idx..idx + 4].copy_from_slice(&[18, 18, 22, 255]);
                }
            }
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).unwrap_or_else(|_| {
        let fallback: Vec<u8> = std::iter::repeat_n([18_u8, 18, 22, 255], 16)
            .flatten()
            .collect();
        #[expect(
            clippy::expect_used,
            reason = "Static 4x4 RGBA buffer length (64 bytes) is exact"
        )]
        Icon::from_rgba(fallback, 4, 4).expect("static 4x4 tray icon")
    })
}

fn push_tray_event(
    queue: &WorkerQueue,
    handle_slot: &Arc<Mutex<Option<WindowHandle>>>,
    ev: WorkerEvent,
) {
    queue.lock().push(ev);
    let h = handle_slot.lock().clone();
    if let Some(wh) = h {
        wh.wake();
    }
}

impl DesktopTrayController {
    pub(crate) fn new(
        locale: LocaleMode,
        startup_enabled: bool,
        queue: WorkerQueue,
        handle_slot: Arc<Mutex<Option<WindowHandle>>>,
    ) -> Option<Self> {
        let strings = desktop_strings_for(locale);
        let show_hide_item = MenuItem::with_id(ID_SHOW_HIDE, strings.tray_show_hide, true, None);
        let quick_add_item = MenuItem::with_id(ID_QUICK_ADD, strings.tray_quick_add, true, None);
        let widget_quick_add_item = MenuItem::with_id(
            ID_WIDGET_QUICK_ADD,
            strings.tray_widget_quick_add,
            true,
            None,
        );
        let sync_now_item = MenuItem::with_id(ID_SYNC_NOW, strings.tray_sync_now, true, None);
        let startup_item = CheckMenuItem::with_id(
            ID_STARTUP,
            strings.setting_run_on_startup,
            true,
            startup_enabled,
            None,
        );
        let quit_item = MenuItem::with_id(ID_QUIT, strings.tray_quit, true, None);

        let menu = Menu::new();
        let _ = menu.append(&show_hide_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quick_add_item);
        let _ = menu.append(&widget_quick_add_item);
        let _ = menu.append(&sync_now_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&startup_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(strings.tasks_app_title)
            .with_icon(generate_desktop_tray_icon_rgba())
            .build()
            .ok()?;

        let q_menu = Arc::clone(&queue);
        let h_menu = Arc::clone(&handle_slot);
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let ev = match event.id() {
                id if *id == MenuId::new(ID_SHOW_HIDE) => Some(WorkerEvent::TrayToggleShowHide),
                id if *id == MenuId::new(ID_QUICK_ADD) => Some(WorkerEvent::TrayQuickAddTask),
                id if *id == MenuId::new(ID_WIDGET_QUICK_ADD) => {
                    Some(WorkerEvent::TrayLaunchWidgetQuickAdd)
                }
                id if *id == MenuId::new(ID_SYNC_NOW) => Some(WorkerEvent::TraySync),
                id if *id == MenuId::new(ID_STARTUP) => Some(WorkerEvent::TrayToggleStartup),
                id if *id == MenuId::new(ID_QUIT) => Some(WorkerEvent::TrayQuit),
                _ => None,
            };
            if let Some(m) = ev {
                push_tray_event(&q_menu, &h_menu, m);
            }
        }));

        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::DoubleClick { .. } = event {
                push_tray_event(&queue, &handle_slot, WorkerEvent::TrayToggleShowHide);
            }
        }));

        Some(Self {
            _tray_icon: tray_icon,
            show_hide_item,
            quick_add_item,
            widget_quick_add_item,
            sync_now_item,
            startup_item,
            quit_item,
        })
    }

    pub(crate) fn sync_labels(&self, locale: LocaleMode, startup_enabled: bool) {
        let strings = desktop_strings_for(locale);
        self.show_hide_item.set_text(strings.tray_show_hide);
        self.quick_add_item.set_text(strings.tray_quick_add);
        self.widget_quick_add_item
            .set_text(strings.tray_widget_quick_add);
        self.sync_now_item.set_text(strings.tray_sync_now);
        self.startup_item.set_text(strings.setting_run_on_startup);
        self.startup_item.set_checked(startup_enabled);
        self.quit_item.set_text(strings.tray_quit);
    }
}
