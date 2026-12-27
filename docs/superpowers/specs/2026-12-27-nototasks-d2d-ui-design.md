# NotoTasks Desktop Direct2D Frosted-Glass UI — Design Specification

- **Date:** 2026-12-27
- **Status:** Approved (recommended decisions locked by user on 2026-12-27)
- **Workspace:** `E:\NotoTasks` (`MIT` license, Rust Edition 2024)
- **Target Crates / Binaries:** `crates/notoplus-platform` (extensions), `crates/notoplus-d2d` (new clean-room MIT engine), `apps/tasks-desktop-d2d` (new standalone binary coexisting with GPUI `apps/tasks-desktop` until full Phase 2 parity)

---

## 1. Intent & Why

NotoTasks Desktop (`apps/tasks-desktop`) currently runs on GPUI (`gpui-pre` + `gpui-component`), resulting in a **~41.5 MB** release binary with flat/solid Zinc/Arke surfaces that feel heavier and visually disconnected from Smooth's Windows 11 frosted-glass shell (**~4.9 MB**, live DirectComposition backdrop, wallpaper-tinted palette, 14px rounded cards, Segoe Fluent Icons, spring physics).

The user wants NotoTasks Desktop to:
1. Match Smooth's **lightweight native smoothness** (Direct2D + DirectComposition + DirectWrite, zero heavy browser/UI-framework bloat, target **5–8 MB** release binary and **0% idle CPU**).
2. Share a **cohesive Windows 11 frosted-glass visual design language** with Smooth (wallpaper-derived accent, tinted frosted glass, 14px translucent cards & pills, `Segoe Fluent Icons`, Smooth-style sidebar & Settings layout, compositor spring highlights).
3. Remain **100% clean-room MIT licensed** (zero code copied or linked from `GPL-3.0-only` `D:\smooth`) so NotoTasks Desktop remains clean for Microsoft Store / commercial distribution.
4. Reuse **100% of existing NotoTasks business logic & data** (`notoplus-domain`, `notoplus-storage`, `notoplus-auth`, `notoplus-sync`, `notoplus-platform`), reading/writing the exact same `%LOCALAPPDATA%\NotoTasks` vault, `tasks.json`, and HLC-locked `tasks_desktop_prefs.json`.

---

## 2. Approaches Considered & Selected

| Approach | Summary | Trade-offs | Decision |
| :--- | :--- | :--- | :--- |
| **1. Clean-room `crates/notoplus-d2d` + phased `apps/tasks-desktop-d2d` (MIT)** | Build a clean MIT Direct2D + DirectComposition + DirectWrite UI engine in `E:\NotoTasks`; ship Phase 1 (daily productivity core) alongside GPUI, then Phase 2 (Calendar/Kanban/Matrix/Gantt/Stats) before retiring GPUI. | Requires building Direct2D controls, scroll containers, Vietnamese IME, and drag-and-drop cleanly; achieves true `~5–8 MB` native performance, Smooth visual unity, and clean MIT licensing. | **Selected by user** |
| **2. Link `smooth-compose` directly from `D:\smooth`** | Reuse Smooth's compositor/painter crates directly in a new binary. | Forces NotoTasks Desktop under **`GPL-3.0-only`** copyleft, conflicting with Microsoft Store / MIT goals. | Rejected |
| **3. Restyle existing GPUI app** | Port wallpaper-accent & frosted glass styling onto GPUI. | Fast to ship, but keeps ~41.5 MB binary size and heavier GPUI runtime without native DirectComposition feel. | Rejected |

---

## 3. Goals, Non-Goals & Anti-Goals

### Goals
- **Visual Unity with Smooth:** Live frosted glass backdrop (`Live` Acrylic / `Wallpaper` blur / `Solid` fallback), automatic accent extraction from the Windows desktop wallpaper (plus manual accent override), 4-tier luminance hierarchy (`backdrop/tint -> card -> track/well -> raised/popover`), `14px` card geometry, crisp `1px` specular `rim` borders, `Segoe Fluent Icons` glyphs, OpenType `tnum` tabular figures, and gliding spring selection highlights.
- **Native Efficiency & Budgets:**
  - Release binary (`nototasks-d2d.exe`): **<= 10 MB** (target **5–8 MB**).
  - Cold start to first interactive paint: **< 150 ms**.
  - Idle CPU: **0.0%** (event-driven painting — zero polling frames when idle).
  - Idle working-set RAM: **< 40 MB**.
- **First-Class Vietnamese Input & Localization:** Full Win32 IME composition (`WM_IME_STARTCOMPOSITION`, `WM_IME_COMPOSITION`, `WM_IME_ENDCOMPOSITION`, `ImmSetCompositionWindow` candidate positioning) verified with Windows Telex/VNI and UniKey; 100% VI/EN copy from `notoplus-domain::i18n`.
- **Zero Data Duplication or Regression:** Same `%LOCALAPPDATA%\NotoTasks` storage, `WorkspaceWatcher`, locked HLC `tasks_desktop_prefs.json`, dual storage sync (**Google Drive `nototasks_data.json` | pCloud** + independent **Google Tasks** toggle), and GitHub Release self-updater.
- **Sidebar & Parity (Approved):** Single-column Smooth-style grouped Sidebar (*Primary*, collapsible *Smart Lists*, *Focus & Routines*, *Plan & Organize*, *Projects* with in-page `List | Kanban` toggle) preserving 100% GPUI feature parity (Sort/Filter toolbar, context menu, recurring edit scope dialog, Pomodoro Countdown + Stopwatch + custom presets, Local Folder vault switcher).
- **Accessibility (Approved):** Full keyboard navigation (`Tab`/`Shift+Tab`, `Escape`, `Enter`, `Space`, `Ctrl+K`, `Ctrl+Z`/`Ctrl+Y`, arrow keys) + verified WCAG AA contrast across all 360° accent hues; no COM UI Automation screen-reader tree.
- **Coexistence & OS Floor Safeguards:**
  - `notoplus_platform::is_tasks_app_running()` checks BOTH GPUI and D2D single-instance mutexes so `reminder-daemon` never duplicates alarms when D2D runs alone; D2D suppresses duplicate in-app toasts when GPUI (`is_gpui_tasks_app_running()`) is concurrently open.
  - Final cutover binary name stays `notoplus-tasks.exe` so `installer/nototasks.nsi`, startup registry entries, and GitHub Release self-updater stay 100% compatible; during coexistence, side-by-side binary is `nototasks-d2d.exe` and updater runs check/download-link safely without overwriting the wrong executable.
  - Primary target Windows 11 (`Segoe Fluent Icons` + DirectComposition Acrylic / DWM), with graceful Windows 10 runtime fallback (`Segoe MDL2 Assets` icon font fallback + `Wallpaper`/`Solid` backdrop fallback).
  - Separate `DesktopPrefs` fields (`glass_mode`, `glass_tint`, `accent_from_wallpaper`, `motion_mode`, `d2d_window_bounds`) registered in HLC 3-way merge without colliding with GPUI `window_material`/`window_bounds`.

### Non-Goals
- Cross-platform Linux/macOS support for `notoplus-d2d` (Windows 10/11 Direct2D/DirectComposition only; pure math/theme/layout/text modules remain cross-platform unit-testable).
- Replacing `apps/widget-rust` (Slint) or `apps/mobile-android` (Kotlin Compose).
- Copying any source code, shaders, or assets from `D:\smooth` (`GPL-3.0-only`).

### Anti-Goals (Failure Modes Even If It Compiles)
- Broken Vietnamese typing (duplicated characters, lost diacritics, IME popup stuck at screen corner `(0, 0)`).
- Blurry text on 125% / 150% / 175% / 200% DPI monitors or when moving the window between mixed-DPI monitors (`WM_DPICHANGED`).
- Illegible text on light/dark frosted glass (`contrast < 4.5:1` on any accent hue or wallpaper).
- Continuous GPU redraw loop draining laptop battery while idle.
- Violating `04-rust-standards.md` (`mod.rs`, `std::sync::Mutex`, `#[allow]`, multi-op `unsafe` blocks, `windows::` imports leaking into `apps/tasks-desktop-d2d`).

---

## 4. Workspace Architecture & Crate Boundaries

```text
apps/tasks-desktop-d2d  (ZERO `windows::` imports; pure UI views + state + workers)
       │
       ├──► crates/notoplus-d2d        (Clean-room MIT Direct2D + DirectComposition + DirectWrite UI kit)
       ├──► crates/notoplus-platform   (OS boundary: Win32 tray, toasts, dialogs, single-instance, wallpaper reader)
       ├──► crates/notoplus-domain     (Models, filters, recurrence, lunar, NLP, habits, analytics, i18n)
       ├──► crates/notoplus-storage    (Atomic tasks.json, HLC prefs lock, WorkspaceWatcher)
       ├──► crates/notoplus-auth       (Google PKCE + pCloud Token Flow + CredentialStore)
       └──► crates/notoplus-sync       (Google Drive `nototasks_data.json`, pCloud, Google Tasks, Updater)
```

### 4.1 Explicit Workspace Boundary Rule (`source_checks.rs`)
- Update `crates/notoplus-domain/src/unit_tests/source_checks.rs::windows_api_is_isolated_to_platform_crate` so `windows::` / `windows_core::` imports are allowed strictly inside:
  1. `crates/notoplus-platform/` (Win32 shell, tray, toast, credentials, dialogs, wallpaper reader)
  2. `crates/notoplus-d2d/src/backend/` (Direct3D11, Direct2D, DirectWrite, DirectComposition, Win32 HWND/IME loop)
- `apps/tasks-desktop-d2d/`, `crates/notoplus-d2d/src/*.rs` (pure modules), and all domain/storage/auth/sync crates MUST have **zero** `windows::` imports.
- Single `fn wide()` rule remains intact: `crates/notoplus-platform/src/win32.rs` stays the sole definition (or `notoplus-d2d` uses `windows_core::HSTRING` / calls a public `notoplus_platform::to_wide_null` helper — never defining a second `fn wide(`).

### 4.2 Extensions to `crates/notoplus-platform`
Add a clean platform facade (Windows impl in `win32_wallpaper.rs`, non-Windows stub returning `None`):
- `pub struct WallpaperSample { pub width: u32, pub height: u32, pub rgba: Vec<u8> }`
- `pub fn read_wallpaper_sample(max_dim: u32) -> Option<WallpaperSample>`: reads active desktop wallpaper path from `SPI_GETDESKWALLPAPER`, decodes & downscales via WIC (`Windows Imaging Component`, zero external image crate needed!) to `<= max_dim` (e.g. `128px` for fast accent extraction, or screen-scaled blur texture if `Wallpaper` glass mode is selected).
- `pub fn system_transparency_enabled() -> bool` & `pub fn system_animations_enabled() -> bool`: reads Windows `EnableTransparency` / `SPI_GETCLIENTAREAANIMATION` so `notoplus-d2d` degrades gracefully when Windows visual effects are off.
- `pub fn tasks_d2d_single_instance() -> SingleInstanceState`: distinct mutex name (`NotoTasksDesktopD2D_SingleInstance`) during coexistence so the user can open both the GPUI app and the D2D app side-by-side to compare, then merged with `acquire_tasks_single_instance` upon Phase 2 cutover.

---

## 5. `crates/notoplus-d2d` Engine Design (Clean-Room MIT)

All modules follow `04-rust-standards.md` (`foo.rs` + `foo/`, no `mod.rs`, `parking_lot`, `thiserror`, single-op `unsafe` with `// SAFETY:`, `#[expect(..., reason = "...")]`).

### 5.1 Pure Cross-Platform Core (`crates/notoplus-d2d/src/`)
1. **`geom.rs`**: `Rect`, `Point`, `Size`, `Edges`, layout carving (`cut_top`, `cut_bottom`, `cut_left`, `cut_right`, `inset`, `center`, `clamp_to`, `contains`).
2. **`color.rs`**:
   - `Color { r, g, b, a }` (sRGB floats), `from_hex`, `to_hex`, `mix`, `alpha`, `hsl` / `from_hsl`, `relative_luminance`, `contrast_ratio`.
   - `extract_wallpaper_accent(rgba: &[u8]) -> Option<Color>`: histogram quantization across 36 hue buckets weighted by chroma & mid-luminance, rejecting near-grey wallpapers; adjusts saturation/lightness into readable range.
   - `GlassPalette`: builds Dark & Light palettes from `(is_dark, accent, glass_strength)` guaranteeing:
     - `text` vs `solid` contrast `>= 7.0:1`
     - `dim` vs `solid` contrast `>= 4.5:1`
     - `on_accent` vs `accent` contrast `>= 4.5:1`
     - Distinct 4-tier surface tokens: `tint_top`/`tint_bottom` (window frosted base), `sidebar_tint` (subtle darker/lighter pane separation), `card` (`14px` elevated container), `track` (inactive controls/progress rails), `well` (input fields/segmented tracks), `raised` (active segments/popovers), `glow` (hover highlight), `line` (1px subtle divider), `rim` (1px top/edge specular border).
     - Semantic tokens matching `notoplus-ui-craft`: Priority ramp `Urgent = Red`, `High = Orange`, `Medium = Amber`, `Low = Blue`, `None = Slate`, plus `success`, `warning`, `destructive`, `info` tuned for `>= 4.5:1` in both Dark and Light modes.
3. **`spring.rs`**:
   - Analytical damped harmonic oscillator (`Spring { stiffness, damping }`, `Animated { value, velocity, target }`) with `step(dt)` and `settled(epsilon)` — pure Rust, zero OS dependency.
   - Presets: `MotionMode { Springy, Calm, Reduced }` driving gliding sidebar selection pill, toggle knob slide, popover scale/fade, and scroll momentum.
4. **`text_edit.rs`**:
   - `TextBuffer`: UTF-8 string + byte cursor + anchor selection + single-line/multi-line mode + clipboard ops + word navigation (`Ctrl+Left/Right`, `Ctrl+Backspace`, `Ctrl+A`) + bounded Undo/Redo stack.
   - **IME State:** `composition: Option<ImeComposition { start_byte: usize, text: String, cursor_in_comp: usize }>` updated by `set_composition(text, cursor)` and finalized by `commit_composition(text)` or cancelled by `cancel_composition()`. Ensures UniKey / Windows Telex / VNI never corrupt byte offsets or drop diacritics.
5. **`icons.rs`**:
   - Centralized `Segoe Fluent Icons` glyph map (`CHECK`, `ADD`, `DELETE`, `CALENDAR`, `CLOCK`, `ALARM`, `BELL`, `REPEAT`, `FLAG`, `TAG`, `FOLDER`, `INBOX`, `SUN`, `MOON`, `HABIT/SPARKLE`, `TIMER/FOCUS`, `SEARCH`, `SETTINGS`, `CLOUD`, `SYNC`, `CHEVRON_*`, `CLOSE`, `MINIMIZE`, `MAXIMIZE`, `RESTORE`, `MORE`, `PLAY`, `PAUSE`, `RESET`, `DRAG`, `CHART`, `MATRIX`, `KANBAN`, `GANTT`).
6. **`ui.rs` & `widgets.rs`** (Centralized Design System — Single Source of Truth):
   - Declarative immediate-layout pass producing:
     - `DrawList` (batched Direct2D primitives: rounded rect fill/stroke, linear gradient, ring/arc, line, text with DirectWrite style & ellipsis, icon glyph, clip push/pop, soft shadow).
     - `HitTree` (ordered interactive `Spot { id, rect, role, cursor, tooltip, action_id }` + scroll containers + active `TextInput` bounds for IME candidate window placement).
   - **Standardized UI Bricks** (used exclusively by feature views — zero ad-hoc styling):
     - `card_14` (14px radius, translucent `card` fill, 1px hairline border)
     - `pill_button` (Primary accent / Standard / Ghost / Danger, hover + active press scale/tint)
     - `icon_button` (32x32 / 28x28 rounded hover pill + tooltip)
     - `switch_control` (animated pill track + spring thumb)
     - `segmented_control` (Smooth-style `well` track + gliding `raised` active pill)
     - `text_input` (single-line & multi-line, placeholder, focus ring, selection highlight, IME underline, caret blink)
     - `slider_control` (for Tint Strength & UI Zoom 50–200%)
     - `sidebar_item` (icon + label + tabular count badge + gliding accent selection frame)
     - `section_header`, `badge_chip`, `ring_gauge` (Pomodoro 270° arc & habit progress), `popover_surface`, `modal_dialog`, `confirm_dialog`, `toast_banner`.

### 5.2 Windows Direct2D + DirectComposition Backend (`crates/notoplus-d2d/src/backend/`)
1. **`device.rs`**:
   - Initializes D3D11 device (`D3D11_CREATE_DEVICE_BGRA_SUPPORT`), DXGI device, Direct2D 1.1 factory + `ID2D1DeviceContext` (cleartype/grayscale AA calibrated for transparent glass: `D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE` over translucent surfaces to prevent ClearType fringing!), DirectWrite `IDWriteFactory`, and WinRT `Windows.UI.Composition::Compositor` (or `IDCompositionDesktopDevice`).
   - Handles `DXGI_ERROR_DEVICE_REMOVED` / `DXGI_ERROR_DEVICE_RESET` cleanly by recreating GPU surfaces and requesting a full repaint without crashing.
2. **`backdrop.rs`**:
   - **Window Visual Tree (DirectComposition)**:
     - Root `ContainerVisual` attached to HWND via `ICompositorDesktopInterop::CreateDesktopWindowTarget`.
     - Layer 0 — **Glass Backdrop**:
       - `GlassMode::Live`: `CreateHostBackdropBrush()` + saturation boost (`1.45` dark / `1.25` light) + vertical gradient `Palette::tint` overlay — exact same frosted glass aesthetic as Smooth!
       - `GlassMode::Wallpaper`: pre-blurred desktop wallpaper bitmap brush + `Palette::tint`.
       - `GlassMode::Solid` (or when Windows transparency is disabled): opaque `Palette::solid`.
     - Layer 1 — **Direct2D Content Surface** (`CompositionDrawingSurface` / DXGI SwapChain `DXGI_ALPHA_MODE_PREMULTIPLIED` bound to `SpriteVisual`): receives crisp per-DPI Direct2D rendering of the entire app UI, scaled by `monitor_dpi_scale * prefs.normalized_ui_zoom()`.
   - **Window Frame**: Borderless custom titlebar (`WS_OVERLAPPEDWINDOW` with `WM_NCCALCSIZE` returning `0` so native Windows 11 rounded corners, drop shadow, Aero Snap, Win+Arrow tiling, and resize borders work 100% natively without faking resize handles!).
3. **`painter.rs`**:
   - Executes `DrawList` onto `ID2D1DeviceContext`, caching `IDWriteTextFormat` by `(font_family, weight, size_bucket, tnum)` and `ID2D1SolidColorBrush` so repaints take `< 1–2 ms`.
   - Applies OpenType `tnum` (`DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES`) automatically for dates, times, badges, and Pomodoro countdowns.
4. **`window.rs`**:
   - Win32 message loop + `AppHandler` trait (`on_event`, `on_tick`, `render`, `on_wake`).
   - Background threads wake the UI thread instantaneously via `PostMessageW(hwnd, WM_APP_WAKE, ...)` (zero busy polling).
   - Animation timer (`SetTimer` / `WaitableTimer` at monitor refresh interval ~8–16ms) runs **ONLY** while a spring, caret blink, or Pomodoro 1s tick is active, and stops completely when idle (**0% idle CPU**).
   - **IME Integration**:
     - On `WM_IME_STARTCOMPOSITION`: call `ImmGetContext(hwnd)` + `ImmSetCompositionWindow` using the active `TextInput`'s screen caret rect (`CFS_POINT`) so the Vietnamese IME candidate window tracks the cursor accurately.
     - On `WM_IME_COMPOSITION`: read `GCS_COMPSTR` (preedit) and `GCS_RESULTSTR` (committed UTF-16 -> UTF-8) via `ImmGetCompositionStringW`, updating `TextBuffer` cleanly.
     - On `WM_CHAR`: ignore control chars (`< 0x20` except Enter/Tab), assemble UTF-16 surrogate pairs cleanly (for emojis/multibyte), and insert into `TextBuffer`.
     - On `WM_DPICHANGED`: update `dpi_scale`, resize to suggested `RECT`, rebuild Direct2D surface cleanly.

---

## 6. Application Design (`apps/tasks-desktop-d2d`)

### 6.1 Coexistence & Shared State
- Binary name: `nototasks-d2d` (`apps/tasks-desktop-d2d/Cargo.toml`).
- Reads & writes the **exact same data directory** as `apps/tasks-desktop`:
  - `%LOCALAPPDATA%\NotoTasks\vault\task\tasks.json` (guarded by `WorkspaceWatcher` + atomic writes).
  - `%LOCALAPPDATA%\NotoTasks\tasks_desktop_prefs.json` (via `notoplus_storage::update_desktop_prefs_locked` with HLC merge so Smooth, GPUI Desktop, and D2D Desktop stay 100% consistent if open simultaneously).
  - `%LOCALAPPDATA%\NotoTasks\pcloud_account.json` & Windows Credential Manager via `notoplus-auth` / `notoplus-platform`.
- Adds two optional preferences to `DesktopPrefs` (persisted in `tasks_desktop_prefs.json`, backward-compatible defaults):
  - `glass_mode: GlassMode` (`Live` default | `Wallpaper` | `Solid`)
  - `glass_tint: f32` (`0.68` default, clamped `0.35..=0.95`)
  - `accent_from_wallpaper: bool` (`true` default — when `false`, uses existing `prefs.accent_color` preset!).

### 6.2 Visual Layout (Smooth-Inspired 3-Region Shell)

```text
┌──────────────────────────────────────────────────────────────────────────────────┐
│ [● NotoTasks]  [Search Ctrl+K ...            ]        [Sync ↻] [🔔]   ─  □  ×   │  <- 40dp glass titlebar
├───────────────────┬──────────────────────────────────────────┬───────────────────┤
│  SIDEBAR (228dp)  │  MAIN CONTENT (readable max 900dp)       │ DETAIL DRAWER     │
│  ┌─────────────┐  │  Today  ·  Thứ 7, 26/12 (ÂL 18/11)       │ (360dp, toggles   │
│  │ ☀ Today   5 │  │  ┌────────────────────────────────────┐  │  when task        │
│  └─────────────┘  │  │ + Add task (NLP: "Họp 9h mai #work")│ │  selected)        │
│    📥 Inbox  3    │  └────────────────────────────────────┘  │                   │
│    📅 Upcoming    │  ┌────────────────────────────────────┐  │ [Title input]     │
│    ⚠ Overdue 1    │  │ Morning                            │  │ [Description...]  │
│  ───────────────  │  │  ○ Review design spec    09:00 ⚑   │  │                   │
│    ✦ Habits       │  │  ○ Sync Android build    10:30     │  │ Date · Time       │
│    ⏱ Pomodoro     │  │ ────────────────────────────────── │  │ Priority · Repeat │
│  ───────────────  │  │ Afternoon                          │  │ Reminders (Alarm) │
│  PROJECTS    [+]  │  │  ○ Test Smooth Mac bar   14:00     │  │ Project · Tags    │
│    ● Work    4    │  └────────────────────────────────────┘  │ Subtasks [+]      │
│    ● Personal 2   │                                          │ [Duplicate][Del]  │
│  ───────────────  │                                          │                   │
│  [⚙ Settings]     │                                          │                   │
└───────────────────┴──────────────────────────────────────────┴───────────────────┘
```

- **Settings Modal / View**: Mirrors Smooth's clean 2-column Settings layout (`216dp` left category nav with gliding accent pill + `14px` translucent setting cards on the right, instant-apply changes):
  - **General:** Language (VI/EN), Date format, Launch at startup, Close to tray, Auto-check GitHub Releases (`hoagio107/NotoTasks`).
  - **Appearance:** Theme (Auto/Dark/Light), Glass style (Live/Wallpaper/Solid), Glass tint slider, Accent color (`Follow wallpaper` toggle + preset swatches), UI Zoom slider (`50%–200%` + reset icon).
  - **Sync:** **Cloud Storage Mode** (`Google Drive` | `pCloud`, `nototasks_data.json`) + active provider card + independent **Google Tasks** toggle & list mappings + Local Folder.
  - **Notifications:** Desktop push, Alarm audio, Sound preset, Do Not Disturb time window, Sync alerts.

### 6.3 Phased Delivery Plan

#### Phase 1 — Foundation + Daily Productivity Core
1. **Milestone 1.1 — Platform & `notoplus-d2d` Engine Core:**
   - `notoplus-platform` wallpaper WIC sampler + transparency/animation queries + D2D single-instance mutex.
   - `crates/notoplus-d2d` pure modules (`geom`, `color`, `spring`, `text_edit` with Vietnamese IME, `icons`, `ui`, `widgets`) with comprehensive unit tests.
   - `crates/notoplus-d2d/src/backend/` (D3D11/D2D/DWrite/DirectComposition live frosted glass window, custom Aero Snap caption, DPI + zoom scaling, IME candidate positioning, zero-idle-CPU loop, headless `--render-smoke` verification).
   - Update `source_checks.rs` whitelist (`notoplus-platform` + `notoplus-d2d/src/backend/`).
2. **Milestone 1.2 — `apps/tasks-desktop-d2d` Shell & Core Tasks Workflow:**
   - App shell, tray icon, Tokio worker bridge, `WorkspaceWatcher` + HLC prefs sync, Sidebar with gliding selection pill, Global Search (`Ctrl+K`), Undo/Redo, Toast banners, and Notification center popover.
   - **Today / Inbox / Upcoming / Overdue / Project view** with time-block grouping, Lunar badges, **NLP Quick Add** + floating sub-popovers, and full **Task Detail Drawer** (subtasks, reminders/alarms, solar/lunar repeat, tags, projects).
3. **Milestone 1.3 — Habits, Pomodoro & Smooth-Style Settings:**
   - **Habits** screen (check-in, counter, skip, daily note, streaks, 20-week heatmap, Habit Editor modal).
   - **Pomodoro** screen (270° Direct2D arc timer, task attachment, session history synced 3-way with Desktop/Smooth/Android).
   - **Settings** (Smooth 2-column card layout: General + Updater, Appearance + Wallpaper Accent/Glass/Zoom, Dual-Provider Sync `Google Drive | pCloud` + independent `Google Tasks`, Notifications).

#### Phase 2 — Full Feature Parity & GPUI Retirement
4. **Milestone 2.1 — Visual Planning Views:**
   - **Calendar** (Month + Week + Lunar grid, hover Pomodoro quick-start popover, click-to-add).
   - **Projects Detail + Kanban Board** (drag-and-drop cards between columns with spring preview, custom project sections).
   - **Eisenhower Matrix** (4 quadrants with click & drag reclassification).
5. **Milestone 2.2 — Advanced Planning & Analytics:**
   - **Gantt / Timeline View** (multi-day horizontal bars, date range navigation, drag resize/reschedule).
   - **Recurring Series Overview**, **Tags Manager**, **Trash** (restore/purge/empty).
   - **Statistics Dashboard** (Direct2D Bar/Area/Ring charts with tabular numerals & range switcher).
6. **Milestone 2.3 — Cutover & Retirement:**
   - Verify full feature parity checklist + performance budgets (`<= 10 MB` release exe, `< 40 MB` idle RAM, `0%` idle CPU, Vietnamese IME + mixed DPI + Light/Dark contrast).
   - Switch NSIS installer & GitHub Release packaging to `nototasks-d2d` (renamed to `NotoTasks`), merge single-instance lock, and remove GPUI `apps/tasks-desktop` + `crates/notoplus-ui` once verified.

---

## 7. Decisions Left to the Builder

- Exact WinRT `Windows.UI.Composition` vs raw `IDCompositionDevice` COM glue details inside `crates/notoplus-d2d/src/backend/` (both ship in `windows = "0.62"`, whichever yields cleaner zero-leak Rust bindings with `CreateHostBackdropBrush` and `DXGI_ALPHA_MODE_PREMULTIPLIED` swapchain).
- Exact internal `HitId` hashing/allocation strategy for `Ui` immediate-mode spots and scroll state persistence map.
- Internal helper decomposition to stay strictly under `clippy::too_many_lines` and `clippy::cognitive_complexity`.
- Exact offscreen WIC PNG export path for `--render-smoke` tests.

---

## 8. Verification Plan

1. **Automated Static & Unit Gates (every milestone):**
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace` (including `notoplus-d2d` WCAG AA contrast tests across all 360° accent hues, spring convergence tests, Vietnamese IME `TextBuffer` composition/cursor tests, layout hit-test tests, and `source_checks` Win32 boundary enforcement).
2. **Visual & Runtime Verification:**
   - Offscreen Direct2D `--render-smoke` capturing Dark & Light glass snapshots at 100% and 150% DPI.
   - Measured binary size (`nototasks-d2d.exe`), idle RAM, idle CPU, and live Vietnamese IME typing check (UniKey + Windows Telex) before Phase 1 completion and Phase 2 cutover.
