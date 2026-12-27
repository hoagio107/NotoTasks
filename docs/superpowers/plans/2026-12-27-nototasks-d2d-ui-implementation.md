# NotoTasks Direct2D Frosted-Glass UI Implementation Plan

> **For agentic workers:** Implementing end-to-end across Phase 1 & Phase 2 (coexisting cleanly alongside GPUI `apps/tasks-desktop`), followed by full anti-vibe testing, visual Direct2D smoke rendering, and bug-fix verification loops.

**Goal:** Build a clean-room MIT Direct2D + DirectComposition + DirectWrite UI engine (`crates/notoplus-d2d`) and full-parity NotoTasks Desktop app (`apps/tasks-desktop-d2d`) matching Smooth's frosted-glass visual language (~5–8 MB release binary, 0% idle CPU, first-class Vietnamese IME) while reusing 100% of `notoplus-{domain,storage,auth,sync,platform}`.

**Architecture:** Isolate all Direct3D11/Direct2D/DirectWrite/DirectComposition/Win32/IMM32 calls inside `crates/notoplus-d2d/src/backend/` and `crates/notoplus-platform/`. Keep all geometry, wallpaper-accent color math, damped harmonic springs, Vietnamese IME `TextBuffer`, immediate-mode `Ui` + `DrawList` + `HitTree`, and standardized widgets pure & unit-testable in `crates/notoplus-d2d/src/`. Build `apps/tasks-desktop-d2d` purely on top of `notoplus-d2d` + shared crates with zero `windows::` imports.

**Tech Stack:** Rust Edition 2024, `windows = "0.62"` (D3D11, D2D1, DWrite, DXGI, DirectComposition/DWM, WIC, IMM32), `notoplus-{domain,storage,auth,sync,platform}`, `parking_lot`, `tokio`, `tray-icon`, `muda`.

**Spec:** `docs/superpowers/specs/2026-12-27-nototasks-d2d-ui-design.md`

## Global Constraints
- `04-rust-standards.md`: No `mod.rs`, no `#[path]`, no `std::sync::{Mutex,RwLock,Condvar}`, no `#[allow]` (only `#[expect(..., reason = "...")]`), single `unsafe` op per `unsafe { ... }` block with `// SAFETY:`, single `fn wide(` in `crates/notoplus-platform/src/win32.rs`, zero `println!`/`dbg!`/`todo!`/`unimplemented!`, clippy pedantic `-D warnings`, `too_many_lines` <= 120, `cognitive_complexity` <= 25.
- `windows::` / `windows_core::` imports allowed ONLY in `crates/notoplus-platform/` and `crates/notoplus-d2d/src/backend/` (enforced by `source_checks.rs`).
- Zero code/assets copied from `D:\smooth` (`GPL-3.0-only`); 100% clean-room MIT.
- 100% VI/EN copy parity; zero raw emojis as structural UI icons (`Segoe Fluent Icons` with `Segoe MDL2 Assets` fallback).
- Release binary `nototasks-d2d.exe` <= 10 MB, 0% idle CPU, WCAG AA contrast (`>= 7.0:1` primary text, `>= 4.5:1` secondary/dim/badges/on-accent across 360° hues).

## Review Focus (High-Risk Failure Modes Pinned by Tests)
1. **Vietnamese IME / multibyte UTF-8 editing**: Telex/VNI preedit composition replacement, backspace over multi-byte Vietnamese diacritics & emoji surrogate pairs, selection deletion, undo/redo, and caret byte-boundary safety (never panic on non-char boundary).
2. **Contrast & legibility across extreme wallpapers & accents**: Pure white, pure black, neon yellow, cyan, and magenta accents in both Dark and Light glass modes MUST still pass `>= 7.0:1` text and `>= 4.5:1` dim/on-accent contrast.
3. **Zero-leak / non-finite / extreme geometry & scroll bounds**: `NaN`/`Inf`/negative rect sizes, tiny (`320x240`) and ultrawide (`3440x1440`) viewports, and over-scrolled lists clamp cleanly without panicking or losing interactive hit targets.
4. **Coexistence & HLC prefs safety**: New `DesktopPrefs` fields (`glass_mode`, `glass_tint`, `accent_from_wallpaper`, `motion_mode`, `d2d_window_bounds`) round-trip losslessly with legacy JSON and converge deterministically under 3-way HLC merge without breaking GPUI `window_material`/`window_bounds`.
5. **Dual storage sync + independent Google Tasks + recurring/trash invariants**: `apps/tasks-desktop-d2d` actions preserve atomic persistence, undo/redo, recurring split/series scope, and `Google Drive | pCloud` + independent Google Tasks routing.

---

## Task Breakdown
- **Task 1 (Platform & Domain Config):** Add `GlassMode`, `MotionMode`, `glass_tint`, `accent_from_wallpaper`, `d2d_window_bounds` to `DesktopPrefs` + HLC merge in `notoplus-storage`; add `WallpaperSample`, `read_wallpaper_sample`, `system_transparency_enabled`, `system_animations_enabled`, `acquire_tasks_d2d_single_instance`, `is_gpui_tasks_app_running`, and dual-mutex `is_tasks_app_running` in `notoplus-platform`; update `source_checks.rs` whitelist for `crates/notoplus-d2d/src/backend/`.
- **Task 2 (`crates/notoplus-d2d` Pure Core):** Create `geom.rs`, `color.rs` (36-bin wallpaper accent + `GlassPalette` with guaranteed WCAG AA), `spring.rs` (analytical damped spring + `MotionMode`), `text_edit.rs` (UTF-8 + IME composition + undo/redo), `icons.rs` (`Segoe Fluent Icons` / `MDL2`), `draw.rs` (`DrawList` primitives), `ui.rs` (`Ui`, `HitTree`, focus/scroll/drag state), `widgets.rs` (all Smooth-style 14px glass bricks + Direct2D charts), plus exhaustive unit & property tests.
- **Task 3 (`crates/notoplus-d2d` Windows Backend):** Implement `backend/device.rs` (D3D11/D2D1/DWrite + offscreen WIC PNG renderer for `--render-smoke`!), `backend/backdrop.rs` (Windows 11 DWM Acrylic / DirectComposition + Wallpaper/Solid fallback + rounded corners + dark mode), `backend/painter.rs` (`DrawList` -> D2D1 + cached `IDWriteTextFormat` with OpenType `tnum` + font fallback), `backend/window.rs` (borderless `WM_NCCALCSIZE` Aero Snap HWND, per-monitor DPI + zoom, IMM32 Vietnamese IME candidate positioning + composition, zero-idle-CPU timer loop, `WM_APP_WAKE`).
- **Task 4 (`apps/tasks-desktop-d2d` Shell & Core Tasks):** App state, Tokio worker bridge, `WorkspaceWatcher`, HLC prefs sync, system tray, reminder coexistence guard, Smooth-style grouped Sidebar with gliding spring selection, Titlebar + `Ctrl+K` Search, Today/Inbox/Upcoming/Overdue/Smart Lists, Sort/Filter bar, NLP Quick Add + floating sub-popovers, Task Detail Drawer, right-click Context Menu, recurring edit scope & delete confirm dialogs.
- **Task 5 (`apps/tasks-desktop-d2d` Habits, Pomodoro & Smooth Settings):** Habits view (check-in, counter, skip, daily note, streaks, 20-week heatmap, editor modal), Pomodoro view (270° Direct2D arc, Countdown + Stopwatch, custom presets, task link, 3-way focus history), Smooth 2-column Settings (General + GitHub Updater, Appearance + Wallpaper Accent/Glass/Tint/Motion/Zoom, Dual Cloud Sync `Google Drive | pCloud` + independent Google Tasks + Local Folder, Notifications + DND).
- **Task 6 (`apps/tasks-desktop-d2d` Phase 2 Planning & Analytics):** Calendar (Month/Week + Lunar + hover Pomodoro popover), Projects (List | Kanban drag-and-drop columns + custom sections + Project modal), Eisenhower Matrix (4 quadrants + move), Gantt Timeline (multi-day bars + zoom/navigation), Recurring Series Overview, Tags Manager, Trash (restore/purge/empty), Statistics Dashboard (Direct2D Bar/Area/Ring charts).
- **Task 7 (Rigorous Verification, Visual Smoke Inspection & Bug-Fix Loop):** Run `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, headless Direct2D `--render-smoke` PNG renders across Dark/Light + 100%/150% DPI + multiple views inspected via `read_file`, release build size measurement (`<= 10 MB`), Android verification check (since `notoplus-domain`/`notoplus-storage` changed), and fix every defect until zero remain.
