use crate::actions::{ActiveOverlay, WidgetAction, WidgetInput};
use crate::app_state::{AppState, ReminderPreset};
use crate::handlers::{apply_action, sync_bufs_to_quick_add, sync_quick_add_to_bufs};
use crate::quick_add::QuickAddDraft;
use crate::tray::{TrayAction, WidgetTray};
use crate::views::render_widget_frame;
use chrono::{Local, NaiveDate};
use notoplus_d2d::backend::DWriteCache;
use notoplus_d2d::backend::window::{
    AppDelegate, WindowHandle, read_clipboard_text, write_clipboard_text,
};
use notoplus_d2d::color::{Color, GlassPalette, accent_for_preset, extract_wallpaper_accent};
use notoplus_d2d::draw::{ApproxTextMeasurer, DrawList, TextMeasurer};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::text_edit::TextBuffer;
use notoplus_d2d::ui::{
    CursorKind, Event, FrameOutput, Key, Modifiers, MouseButton, Ui, UiState, widget_id,
};
use notoplus_domain::models::{
    GLASS_TINT_MAX, GLASS_TINT_MIN, GlassMode, PersistedWindowBounds, Priority, RepeatUnit,
    TasksFileSnapshot, WidgetConfig,
};
use notoplus_platform::{
    self as platform, read_wallpaper_sample, system_animations_enabled, system_prefers_dark,
    system_transparency_enabled,
};
use notoplus_storage::{
    WatchSignal, WorkspaceWatcher, load_tasks_snapshot, recover_stale_workspace_tasks_path,
    resolve_nototasks_fallback_vault_dir, resolve_workspace_from_root, save_tasks_snapshot,
    save_widget_config,
};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};

pub(crate) enum PersistJob {
    SaveTasks {
        path: PathBuf,
        snapshot: Box<TasksFileSnapshot>,
    },
    SaveConfig {
        path: PathBuf,
        config: Box<WidgetConfig>,
    },
}

#[derive(Debug, Clone)]
pub(crate) enum WakeEvent {
    ExternalSnapshot(WatchSignal),
    Tray(TrayAction),
    SingleInstanceWake(bool),
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal OS flags (dark/animations/transparency), focus state, quick-add startup flag, and force-quit flag"
)]
pub(crate) struct WidgetApp {
    pub(crate) state: AppState,
    pub(crate) quick_add: QuickAddDraft,
    pub(crate) overlay: ActiveOverlay,
    pub(crate) ui_state: UiState,
    pub(crate) last_frame: FrameOutput<WidgetAction>,
    pub(crate) inputs: HashMap<WidgetInput, TextBuffer>,
    pub(crate) focused_input: Option<WidgetInput>,
    pub(crate) detail_priority: Priority,
    pub(crate) detail_project_id: Option<String>,
    pub(crate) detail_reminder: ReminderPreset,
    pub(crate) detail_repeat_unit: Option<RepeatUnit>,
    pub(crate) detail_repeat_interval: u32,
    pub(crate) detail_is_lunar: bool,
    pub(crate) system_dark: bool,
    pub(crate) system_animations: bool,
    pub(crate) system_transparency: bool,
    pub(crate) window_active: bool,
    pub(crate) wallpaper_accent: Option<Color>,
    pub(crate) persist_tx: Option<Sender<PersistJob>>,
    pub(crate) wake_queue: Arc<Mutex<Vec<WakeEvent>>>,
    pub(crate) handle_slot: Arc<Mutex<Option<WindowHandle>>>,
    pub(crate) watcher: Option<Arc<WorkspaceWatcher>>,
    pub(crate) tray: Option<WidgetTray>,
    pub(crate) open_quick_add_on_init: bool,
    pub(crate) force_quit: bool,
    pub(crate) active_slider: Option<u64>,
    pub(crate) dwrite_measurer: Option<DWriteCache>,
    pub(crate) last_known_today: NaiveDate,
    empty_buf: TextBuffer,
}

impl WidgetApp {
    pub(crate) fn new(state: AppState, open_quick_add_on_init: bool, headless: bool) -> Self {
        let mut inputs = HashMap::new();
        for k in [
            WidgetInput::QaTitle,
            WidgetInput::QaDesc,
            WidgetInput::QaSubtask,
            WidgetInput::QaDurationCustom,
            WidgetInput::QaTimeHh,
            WidgetInput::QaTimeMm,
            WidgetInput::QaTagSearch,
            WidgetInput::QaProjSearch,
            WidgetInput::DetailTitle,
            WidgetInput::DetailDesc,
            WidgetInput::DetailDate,
            WidgetInput::DetailTime,
            WidgetInput::DetailSubtask,
        ] {
            inputs.insert(k, TextBuffer::new(false));
        }

        let persist_tx = (!headless).then(spawn_persistence_worker);
        let mut app = Self {
            state,
            quick_add: QuickAddDraft::default(),
            overlay: ActiveOverlay::None,
            ui_state: UiState::default(),
            last_frame: FrameOutput::default(),
            inputs,
            focused_input: None,
            detail_priority: Priority::None,
            detail_project_id: None,
            detail_reminder: ReminderPreset::None,
            detail_repeat_unit: None,
            detail_repeat_interval: 1,
            detail_is_lunar: false,
            system_dark: system_prefers_dark(),
            system_animations: system_animations_enabled(),
            system_transparency: system_transparency_enabled(),
            window_active: true,
            wallpaper_accent: None,
            persist_tx,
            wake_queue: Arc::new(Mutex::new(Vec::new())),
            handle_slot: Arc::new(Mutex::new(None)),
            watcher: None,
            tray: None,
            open_quick_add_on_init,
            force_quit: false,
            active_slider: None,
            dwrite_measurer: if headless {
                None
            } else {
                DWriteCache::create_standalone().ok()
            },
            last_known_today: Local::now().date_naive(),
            empty_buf: TextBuffer::new(false),
        };
        if !headless {
            app.refresh_wallpaper_accent();
        }
        app
    }

    pub(crate) fn buf(&self, key: WidgetInput) -> &TextBuffer {
        self.inputs.get(&key).unwrap_or(&self.empty_buf)
    }

    pub(crate) fn buf_mut(&mut self, key: WidgetInput) -> &mut TextBuffer {
        self.inputs
            .entry(key)
            .or_insert_with(|| TextBuffer::new(false))
    }

    pub(crate) fn focus_input(&mut self, target: Option<WidgetInput>) {
        self.focused_input = target;
        self.ui_state.focused_id = target.map(|t| widget_id(("input", t)));
    }

    fn dismiss_empty_subtask_input(&mut self, clicked: Option<&WidgetAction>) {
        let keep = matches!(
            clicked,
            Some(
                WidgetAction::FocusInput(WidgetInput::QaSubtask)
                    | WidgetAction::QaAddSubtask
                    | WidgetAction::QaToggleSubtasksArea
                    | WidgetAction::QaToggleSubtask(_)
                    | WidgetAction::QaRemoveSubtask(_)
            )
        );
        if self.quick_add.show_subtasks_area
            && !keep
            && self.buf(WidgetInput::QaSubtask).text().trim().is_empty()
        {
            self.quick_add.show_subtasks_area = false;
        }
    }

    pub(crate) fn is_dark(&self) -> bool {
        self.state.effective_is_dark(self.system_dark)
    }

    pub(crate) fn effective_glass_mode(&self) -> GlassMode {
        if self.state.config.glass_mode == GlassMode::Live && !self.system_transparency {
            GlassMode::Wallpaper
        } else {
            self.state.config.glass_mode
        }
    }

    pub(crate) fn uses_wallpaper_backdrop(&self) -> bool {
        self.effective_glass_mode()
            .uses_wallpaper_backdrop(self.window_active)
    }

    pub(crate) fn palette(&self) -> GlassPalette {
        let seed = if self.state.config.accent_from_wallpaper {
            self.wallpaper_accent
                .unwrap_or_else(|| accent_for_preset(self.state.config.accent_color))
        } else {
            accent_for_preset(self.state.config.accent_color)
        };
        GlassPalette::build_with_mode(
            self.is_dark(),
            seed,
            self.state.config.normalized_glass_tint(),
            self.state.config.dark_shade,
            self.effective_glass_mode(),
            self.uses_wallpaper_backdrop(),
        )
    }

    pub(crate) fn refresh_wallpaper_accent(&mut self) {
        self.wallpaper_accent =
            read_wallpaper_sample(96).and_then(|s| extract_wallpaper_accent(&s.rgba));
    }

    pub(crate) fn queue_save_tasks(&self) {
        if self.state.corrupt_load_guard {
            return;
        }
        if let Some(watcher) = self.watcher.as_ref() {
            watcher.mark_self_write();
        }
        if let Some(tx) = &self.persist_tx {
            let _ = tx.send(PersistJob::SaveTasks {
                path: self.state.workspace.tasks_path.clone(),
                snapshot: Box::new(self.state.snapshot.clone()),
            });
        }
    }

    pub(crate) fn queue_save_config(&self) {
        if let Some(tx) = &self.persist_tx {
            let _ = tx.send(PersistJob::SaveConfig {
                path: self.state.workspace.config_path.clone(),
                config: Box::new(self.state.config.clone()),
            });
        }
    }

    fn start_watcher(&mut self) {
        let q = Arc::clone(&self.wake_queue);
        let hslot = Arc::clone(&self.handle_slot);
        match WorkspaceWatcher::start(
            &self.state.workspace.base_local_data_dir,
            &self.state.workspace.tasks_path,
            move |sig| {
                q.lock().push(WakeEvent::ExternalSnapshot(sig));
                let handle_opt = hslot.lock().clone();
                if let Some(h) = handle_opt {
                    h.wake();
                }
            },
        ) {
            Ok(w) => self.watcher = Some(Arc::new(w)),
            Err(err) => log::warn!("Widget failed starting workspace watcher: {err}"),
        }
    }

    pub(crate) fn reload_external(&mut self, signal: WatchSignal) {
        if signal == WatchSignal::ManifestChanged {
            let base = &self.state.workspace.base_local_data_dir;
            let raw_ws = resolve_workspace_from_root(base);
            let next_ws = if let Some(parent) = base.parent() {
                let fb = resolve_nototasks_fallback_vault_dir(&parent.join("NotoTasks"))
                    .join("task")
                    .join("tasks.json");
                recover_stale_workspace_tasks_path(raw_ws, &fb)
            } else {
                raw_ws
            };
            self.state.workspace = next_ws;
            if self.persist_tx.is_some() {
                self.start_watcher();
            }
        }
        match load_tasks_snapshot(&self.state.workspace.tasks_path) {
            Ok(snap) => self.state.apply_external_snapshot(snap),
            Err(err) => {
                log::warn!("Widget external snapshot reload error (fail-closed): {err}");
                self.state.corrupt_load_guard = true;
                self.state.snapshot = TasksFileSnapshot::default();
            }
        }
    }

    pub(crate) fn place_caret_at_point(&mut self, spot_id: u64, pos: Point, keep_selection: bool) {
        let Some(geom) = self.ui_state.text_input_boxes.get(&spot_id).copied() else {
            return;
        };
        let Some(target) = self.focused_input else {
            return;
        };
        let x_rel = (pos.x - geom.inner.x) + geom.scroll_x;
        let y_rel = pos.y - geom.inner.y;
        let fallback = ApproxTextMeasurer;
        let measurer: &dyn TextMeasurer = self
            .dwrite_measurer
            .as_ref()
            .map_or(&fallback, |dw| dw as &dyn TextMeasurer);
        let byte = self.buf(target).hit_test_byte_offset(
            x_rel,
            y_rel,
            geom.font_size,
            geom.weight,
            measurer,
        );
        self.buf_mut(target).set_cursor(byte, keep_selection);
    }

    pub(crate) fn select_word_at_point(&mut self, spot_id: u64, pos: Point) {
        let Some(geom) = self.ui_state.text_input_boxes.get(&spot_id).copied() else {
            return;
        };
        let Some(target) = self.focused_input else {
            return;
        };
        let x_rel = (pos.x - geom.inner.x) + geom.scroll_x;
        let y_rel = pos.y - geom.inner.y;
        let fallback = ApproxTextMeasurer;
        let measurer: &dyn TextMeasurer = self
            .dwrite_measurer
            .as_ref()
            .map_or(&fallback, |dw| dw as &dyn TextMeasurer);
        let byte = self.buf(target).hit_test_byte_offset(
            x_rel,
            y_rel,
            geom.font_size,
            geom.weight,
            measurer,
        );
        self.buf_mut(target).select_word_at(byte);
    }

    fn apply_slider_at(&mut self, slider_id: u64, pos: Point) -> bool {
        let Some(spot) = self
            .last_frame
            .spots
            .iter()
            .rev()
            .find(|s| s.id == slider_id)
        else {
            return false;
        };
        let track_x = spot.rect.x + 8.0;
        let track_w = (spot.rect.w - 16.0).max(12.0);
        let t = ((pos.x - track_x) / track_w).clamp(0.0, 1.0);
        if slider_id == widget_id("w-set-tint-slider") {
            let next = GLASS_TINT_MIN + t * (GLASS_TINT_MAX - GLASS_TINT_MIN);
            self.state.config.glass_tint = (next * 100.0).round() / 100.0;
            self.queue_save_config();
            return true;
        }
        if slider_id == widget_id("w-set-zoom-slider") {
            let next = 0.5 + t * 1.5;
            self.state.config.ui_zoom = (next * 20.0).round() / 20.0;
            self.queue_save_config();
            return true;
        }
        false
    }

    fn handle_key_down(&mut self, key: Key, mods: Modifiers, handle: &WindowHandle) -> bool {
        if key == Key::Escape {
            if self.quick_add.modal_open {
                if self.quick_add.active_sub == crate::quick_add::QaSubPopover::None {
                    apply_action(self, &WidgetAction::QaClose, handle);
                } else {
                    apply_action(self, &WidgetAction::QaCloseSub, handle);
                }
                return true;
            }
            if self.overlay != ActiveOverlay::None {
                apply_action(self, &WidgetAction::DismissOverlay, handle);
                return true;
            }
            return false;
        }

        let Some(target) = self.focused_input else {
            if mods.ctrl
                && matches!(key, Key::Char('v' | 'V'))
                && (self.quick_add.modal_open || self.overlay == ActiveOverlay::Detail)
            {
                apply_action(self, &WidgetAction::PasteClipboardAttachment, handle);
                return true;
            }
            return false;
        };

        if key == Key::Enter {
            self.handle_input_enter(target, handle);
            return true;
        }

        let buf = self.buf_mut(target);
        let handled = match key {
            Key::Backspace => {
                buf.backspace(mods.ctrl);
                true
            }
            Key::Delete => {
                buf.delete_forward(mods.ctrl);
                true
            }
            Key::Left => {
                buf.move_left(mods.ctrl, mods.shift);
                true
            }
            Key::Right => {
                buf.move_right(mods.ctrl, mods.shift);
                true
            }
            Key::Home => {
                buf.move_home(mods.shift);
                true
            }
            Key::End => {
                buf.move_end(mods.shift);
                true
            }
            Key::Char(ch) if mods.ctrl => match ch.to_ascii_lowercase() {
                'a' => {
                    buf.select_all();
                    true
                }
                'c' => {
                    let sel = buf.selected_text().to_string();
                    if !sel.is_empty() {
                        write_clipboard_text(&sel);
                    }
                    true
                }
                'x' => {
                    let sel = buf.selected_text().to_string();
                    if !sel.is_empty() {
                        write_clipboard_text(&sel);
                        buf.backspace(false);
                    }
                    true
                }
                'v' => {
                    if let Some(txt) = read_clipboard_text() {
                        buf.insert_str(&txt);
                        true
                    } else if self.quick_add.modal_open || self.overlay == ActiveOverlay::Detail {
                        apply_action(self, &WidgetAction::PasteClipboardAttachment, handle);
                        return true;
                    } else {
                        true
                    }
                }
                'z' if mods.shift => {
                    let _ = buf.redo();
                    true
                }
                'z' => {
                    let _ = buf.undo();
                    true
                }
                'y' => {
                    let _ = buf.redo();
                    true
                }
                _ => false,
            },
            _ => false,
        };
        if handled {
            sync_bufs_to_quick_add(self);
        }
        handled
    }

    fn handle_input_enter(&mut self, target: WidgetInput, handle: &WindowHandle) {
        let act = match target {
            WidgetInput::QaTitle | WidgetInput::QaDesc => WidgetAction::QaSubmit,
            WidgetInput::QaSubtask => WidgetAction::QaAddSubtask,
            WidgetInput::QaDurationCustom => WidgetAction::QaApplyCustomDuration,
            WidgetInput::QaTimeHh | WidgetInput::QaTimeMm => WidgetAction::QaTimeConfirm,
            WidgetInput::QaTagSearch => WidgetAction::QaCreateTag,
            WidgetInput::QaProjSearch => WidgetAction::QaCreateProject,
            WidgetInput::DetailSubtask => WidgetAction::DetailAddSubtask,
            WidgetInput::DetailTitle
            | WidgetInput::DetailDesc
            | WidgetInput::DetailDate
            | WidgetInput::DetailTime => WidgetAction::DetailSave,
        };
        apply_action(self, &act, handle);
    }

    fn handle_tray_action(&mut self, act: TrayAction, handle: &WindowHandle) {
        match act {
            TrayAction::ToggleShow => {
                if handle.is_visible() {
                    if let Some(hwnd) = handle.raw_hwnd() {
                        platform::hide_window(hwnd);
                    } else {
                        handle.hide();
                    }
                } else if let Some(hwnd) = handle.raw_hwnd() {
                    platform::show_and_focus_window(hwnd);
                } else {
                    handle.show_and_focus();
                }
            }
            TrayAction::QuickAdd => {
                if let Some(hwnd) = handle.raw_hwnd() {
                    platform::show_and_focus_window(hwnd);
                } else {
                    handle.show_and_focus();
                }
                self.overlay = ActiveOverlay::None;
                self.quick_add.open_for_context(
                    self.state.config.view_mode,
                    self.state.selected_date,
                    self.state.config.selected_project_id.as_deref(),
                );
                sync_quick_add_to_bufs(self);
                self.focus_input(Some(WidgetInput::QaTitle));
            }
            TrayAction::OpenDesktopApp => {
                apply_action(self, &WidgetAction::OpenDesktopApp, handle);
            }
            TrayAction::ToggleStartup => {
                apply_action(self, &WidgetAction::ToggleRunOnStartup, handle);
            }
            TrayAction::Quit => {
                if let Some(b) = handle.current_bounds() {
                    self.on_bounds_changed(b);
                }
                self.force_quit = true;
                handle.force_destroy();
            }
        }
    }

    fn handle_pointer_or_wheel(&mut self, event: &Event, handle: &WindowHandle) -> bool {
        match *event {
            Event::PointerMove(pos) => {
                self.ui_state.pointer = pos;
                if let Some(sid) = self.active_slider {
                    return self.apply_slider_at(sid, pos);
                }
                if let Some(sel_id) = self.ui_state.text_selecting_id {
                    self.place_caret_at_point(sel_id, pos, true);
                    return true;
                }
                let next_hover = self.last_frame.hit_test(pos).map(|s| s.id);
                if next_hover != self.ui_state.hovered_id {
                    self.ui_state.hovered_id = next_hover;
                    self.ui_state.hover_elapsed = 0.0;
                    return true;
                }
                false
            }
            Event::PointerLeave => {
                self.ui_state.hovered_id = None;
                self.ui_state.hover_elapsed = 0.0;
                true
            }
            Event::PointerDown {
                pos,
                button: MouseButton::Left,
                modifiers,
            } => {
                self.ui_state.pointer = pos;
                let hit_spot = self.last_frame.hit_test(pos).cloned();
                self.dismiss_empty_subtask_input(hit_spot.as_ref().and_then(|s| s.action.as_ref()));
                if let Some(spot) = hit_spot {
                    let sid = spot.id;
                    self.ui_state.pressed_id = Some(sid);
                    if spot.is_text_input {
                        self.ui_state.focused_id = Some(sid);
                        self.ui_state.text_selecting_id = Some(sid);
                        self.ui_state.caret_blink_visible = true;
                        self.ui_state.caret_blink_accum = 0.0;
                        if let Some(action) = spot.action {
                            apply_action(self, &action, handle);
                        }
                        self.place_caret_at_point(sid, pos, modifiers.shift);
                        return true;
                    }
                    self.focused_input = None;
                    self.ui_state.focused_id = None;
                    self.ui_state.text_selecting_id = None;
                    if sid == widget_id("w-set-tint-slider")
                        || sid == widget_id("w-set-zoom-slider")
                    {
                        self.active_slider = Some(sid);
                        return self.apply_slider_at(sid, pos);
                    }
                    return true;
                }
                self.focused_input = None;
                self.ui_state.focused_id = None;
                self.ui_state.text_selecting_id = None;
                false
            }
            Event::PointerUp {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                self.ui_state.pointer = pos;
                let was_slider = self.active_slider.take().is_some();
                let was_text_drag = self.ui_state.text_selecting_id.take().is_some();
                let pressed = self.ui_state.pressed_id.take();
                if was_slider || was_text_drag {
                    return true;
                }
                if let Some(spot) = self.last_frame.hit_test(pos).cloned()
                    && pressed == Some(spot.id)
                {
                    if let Some(action) = spot.action {
                        apply_action(self, &action, handle);
                    }
                    return true;
                }
                pressed.is_some()
            }
            Event::Wheel {
                pos,
                delta_y,
                modifiers,
            } => {
                let target_horiz = modifiers.shift;
                let region = self
                    .last_frame
                    .scroll_at_axis(pos, target_horiz)
                    .or_else(|| self.last_frame.scroll_at_axis(pos, !target_horiz))
                    .copied();
                if let Some(reg) = region {
                    let cur = self.ui_state.scroll_of(reg.id);
                    self.ui_state
                        .set_scroll(reg.id, cur - delta_y * 48.0, reg.max_scroll);
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}

impl AppDelegate for WidgetApp {
    fn on_init(&mut self, handle: WindowHandle) {
        *self.handle_slot.lock() = Some(handle.clone());
        let raw_hwnd = handle.raw_hwnd();
        self.refresh_wallpaper_accent();

        if let Some(hwnd) = raw_hwnd {
            let q = Arc::clone(&self.wake_queue);
            let h = handle.clone();
            platform::configure_widget_window(
                hwnd,
                self.state.config.always_on_top,
                self.is_dark(),
                move |is_quick_add| {
                    q.lock().push(WakeEvent::SingleInstanceWake(is_quick_add));
                    h.wake();
                },
            );
        }

        let q_tray = Arc::clone(&self.wake_queue);
        let h_tray = handle;
        self.tray = WidgetTray::new(
            self.state.config.locale,
            self.state.config.run_on_startup,
            move |act| {
                q_tray.lock().push(WakeEvent::Tray(act));
                h_tray.wake();
            },
        );
        self.start_watcher();

        if self.open_quick_add_on_init {
            self.quick_add.open_for_context(
                self.state.config.view_mode,
                self.state.selected_date,
                self.state.config.selected_project_id.as_deref(),
            );
            sync_quick_add_to_bufs(self);
            self.focus_input(Some(WidgetInput::QaTitle));
        }
    }

    fn on_event(&mut self, event: Event, handle: &WindowHandle) -> bool {
        match event {
            Event::PointerMove(_)
            | Event::PointerLeave
            | Event::PointerDown { .. }
            | Event::PointerUp { .. }
            | Event::Wheel { .. } => self.handle_pointer_or_wheel(&event, handle),
            Event::KeyDown { key, modifiers } => self.handle_key_down(key, modifiers, handle),
            Event::CharInput(s) => {
                if let Some(target) = self.focused_input {
                    self.buf_mut(target).insert_str(&s);
                    self.ui_state.caret_blink_visible = true;
                    self.ui_state.caret_blink_accum = 0.0;
                    sync_bufs_to_quick_add(self);
                    return true;
                }
                false
            }
            Event::ImeComposition { text, cursor_byte } => {
                if let Some(target) = self.focused_input {
                    self.buf_mut(target).set_composition(&text, cursor_byte);
                    self.ui_state.caret_blink_visible = true;
                    self.ui_state.caret_blink_accum = 0.0;
                    return true;
                }
                false
            }
            Event::ImeCommit(text) => {
                if let Some(target) = self.focused_input {
                    self.buf_mut(target).commit_composition(&text);
                    self.ui_state.caret_blink_visible = true;
                    self.ui_state.caret_blink_accum = 0.0;
                    sync_bufs_to_quick_add(self);
                    return true;
                }
                false
            }
            Event::ImeEnd => {
                if let Some(target) = self.focused_input {
                    self.buf_mut(target).cancel_composition();
                    return true;
                }
                false
            }
            Event::WindowActivated(active) => {
                let changed = self.window_active != active;
                self.window_active = active;
                changed
            }
            Event::FocusLost => {
                self.active_slider = None;
                self.ui_state.pressed_id = None;
                self.ui_state.text_selecting_id = None;
                true
            }
            Event::Resize { .. } | Event::DpiChanged(_) | Event::ImeStart => true,
            Event::DoubleClick {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(spot) = self.last_frame.hit_test(pos).cloned()
                    && spot.is_text_input
                {
                    self.ui_state.focused_id = Some(spot.id);
                    if let Some(action) = spot.action {
                        apply_action(self, &action, handle);
                    }
                    self.select_word_at_point(spot.id, pos);
                    return true;
                }
                false
            }
            Event::DoubleClick { .. } => false,
        }
    }

    fn on_wake(&mut self, handle: &WindowHandle) -> bool {
        let events: Vec<WakeEvent> = {
            let mut q = self.wake_queue.lock();
            std::mem::take(&mut *q)
        };
        if events.is_empty() {
            return false;
        }
        for ev in events {
            match ev {
                WakeEvent::ExternalSnapshot(sig) => self.reload_external(sig),
                WakeEvent::Tray(act) => self.handle_tray_action(act, handle),
                WakeEvent::SingleInstanceWake(is_qa) => {
                    if let Some(hwnd) = handle.raw_hwnd() {
                        platform::show_and_focus_window(hwnd);
                    } else {
                        handle.show_and_focus();
                    }
                    if is_qa {
                        self.overlay = ActiveOverlay::None;
                        self.quick_add.open_for_context(
                            self.state.config.view_mode,
                            self.state.selected_date,
                            self.state.config.selected_project_id.as_deref(),
                        );
                        sync_quick_add_to_bufs(self);
                        self.focus_input(Some(WidgetInput::QaTitle));
                    }
                }
            }
        }
        true
    }

    fn on_tick(&mut self, dt_secs: f32, _handle: &WindowHandle) -> bool {
        let prev_el = self.ui_state.hover_elapsed;
        let keep = self.ui_state.tick(
            dt_secs,
            self.state.config.motion_mode,
            self.system_animations,
        );
        let crossed = prev_el < 0.45 && self.ui_state.hover_elapsed >= 0.45;
        keep || crossed
    }

    fn on_caret_tick(&mut self, _handle: &WindowHandle) -> bool {
        self.window_active && self.ui_state.blink_caret()
    }

    fn on_second_tick(&mut self, _handle: &WindowHandle) -> bool {
        let today = Local::now().date_naive();
        if today != self.last_known_today {
            let was_on_today = self.state.selected_date == self.last_known_today;
            self.last_known_today = today;
            if was_on_today {
                self.state.selected_date = today;
            }
            return true;
        }
        false
    }

    fn on_system_setting_changed(&mut self, _handle: &WindowHandle) {
        self.system_dark = system_prefers_dark();
        self.system_animations = system_animations_enabled();
        self.system_transparency = system_transparency_enabled();
        if self.state.config.accent_from_wallpaper {
            self.refresh_wallpaper_accent();
        }
    }

    fn on_close_requested(&mut self, handle: &WindowHandle) -> bool {
        if self.force_quit {
            if let Some(b) = handle.current_bounds() {
                self.on_bounds_changed(b);
            }
            true
        } else {
            if let Some(hwnd) = handle.raw_hwnd() {
                platform::hide_window(hwnd);
            }
            false
        }
    }

    fn allows_resize(&self) -> bool {
        // When locked/pinned to desktop (`always_on_top == true`), freeze accidental drag/resize.
        !self.state.config.always_on_top
    }

    fn on_bounds_changed(&mut self, bounds: PersistedWindowBounds) {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Window coordinates and dimensions in pixels fit cleanly in i32"
        )]
        {
            self.state.config.window_x = Some(bounds.x.round() as i32);
            self.state.config.window_y = Some(bounds.y.round() as i32);
            self.state.config.window_width = (bounds.width.round() as i32).max(300);
            self.state.config.window_height = (bounds.height.round() as i32).max(360);
        }
        self.queue_save_config();
    }

    fn backdrop_config(&self) -> (bool, GlassMode, f32) {
        (
            self.is_dark(),
            self.effective_glass_mode(),
            self.state.config.normalized_glass_tint(),
        )
    }

    fn ui_zoom(&self) -> f32 {
        self.state.config.normalized_ui_zoom()
    }

    fn prefers_wallpaper_backdrop(&self) -> bool {
        self.uses_wallpaper_backdrop()
    }

    fn render(
        &mut self,
        viewport: Rect,
        measurer: &dyn TextMeasurer,
    ) -> (DrawList, GlassPalette, Option<Rect>, bool) {
        let palette = self.palette();
        let mut ui_state = std::mem::take(&mut self.ui_state);
        ui_state.begin_frame();
        let mut ui = Ui::<WidgetAction>::new(palette, viewport, &mut ui_state, measurer);
        render_widget_frame(&mut ui, self);
        let frame = ui.finish();
        self.ui_state = ui_state;
        let caret = frame.active_caret_rect;
        let draw = frame.draw.clone();
        self.last_frame = frame;
        let needs_anim = self.ui_state.needs_animation();
        (draw, palette, caret, needs_anim)
    }

    fn is_caption(&self, pos: Point) -> bool {
        self.last_frame.is_caption(pos)
    }

    fn cursor_at(&self, pos: Point) -> CursorKind {
        self.last_frame.cursor_at(pos)
    }
}

fn spawn_persistence_worker() -> Sender<PersistJob> {
    let (tx, rx) = mpsc::channel::<PersistJob>();
    if let Err(err) = platform::spawn_thread("notoplus-widget-persist", move || {
        while let Ok(job) = rx.recv() {
            match job {
                PersistJob::SaveTasks { path, snapshot } => {
                    if let Err(err) = save_tasks_snapshot(&path, &snapshot) {
                        log::error!("Failed saving widget tasks snapshot: {err}");
                    }
                }
                PersistJob::SaveConfig { path, config } => {
                    if let Err(err) = save_widget_config(&path, &config) {
                        log::error!("Failed saving widget config: {err}");
                    }
                }
            }
        }
    }) {
        log::error!("Failed spawning widget persistence worker: {err}");
    }
    tx
}
