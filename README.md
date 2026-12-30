<div align="center">
  <img src="logo.svg" alt="NotoTasks Logo" width="84" height="84" />

  <h1>NotoTasks</h1>

  <p>
    <strong>Pure Rust Direct2D Frosted-Glass Productivity Suite for Windows &amp; Native Android</strong><br/>
    Tasks · Habits · Solar &amp; Lunar Calendar · Kanban · Eisenhower Matrix · Gantt · Pomodoro · Desktop Widget · BYOD Cloud Sync
  </p>

  <p>
    <a href="https://github.com/hoagio107/NotoTasks/releases/latest">
      <img src="https://img.shields.io/github/v/release/hoagio107/NotoTasks?style=for-the-badge&logo=github&color=5B7CFA&label=Release" alt="Latest Release" />
    </a>
    <img src="https://img.shields.io/badge/Rust-Edition%202024-F74C00?style=for-the-badge&logo=rust&logoColor=white" alt="Rust 2024" />
    <img src="https://img.shields.io/badge/Windows-Direct2D%20%2B%20DComp-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows Direct2D" />
    <img src="https://img.shields.io/badge/Android-Jetpack%20Compose%20%2B%20UniFFI-3DDC84?style=for-the-badge&logo=android&logoColor=white" alt="Android Jetpack Compose + UniFFI" />
    <img src="https://img.shields.io/badge/License-MIT-22C55E?style=for-the-badge" alt="MIT License" />
  </p>

  <p>
    <a href="#-live-tour">Live Tour</a> &nbsp;·&nbsp;
    <a href="#-key-features">Key Features</a> &nbsp;·&nbsp;
    <a href="#-visual-showcase">Screenshots</a> &nbsp;·&nbsp;
    <a href="#-byod-cloud-sync--privacy">BYOD Sync</a> &nbsp;·&nbsp;
    <a href="#-download--install">Download</a> &nbsp;·&nbsp;
    <a href="#-architecture">Architecture</a> &nbsp;·&nbsp;
    <a href="#-build-from-source">Build</a>
  </p>
</div>

<br/>

<div align="center">
  <img src="docs/assets/hero.png" alt="NotoTasks Desktop Direct2D Frosted Glass & Companion Widget" width="100%" />
</div>

---

## Why NotoTasks?

Most modern productivity apps ship an entire Chromium runtime (200–400 MB RAM at idle) and lock your tasks inside a proprietary SaaS database.

**NotoTasks takes the opposite path:**

- **Featherweight Native Rendering** — Built directly on **Win32 + Direct2D + DirectComposition + DirectWrite** (zero Electron, zero WebView). Instant startup, smooth frosted-glass acrylic & wallpaper blur, and **0.0% idle CPU**.
- **Single Shared Rust Core (`notoplus-*`)** — Domain rules, Vietnamese Solar/Lunar recurrence math, HLC/LWW conflict-free sync, and per-account vault isolation are written once in pure Rust and shared identically across **Windows Desktop**, **Desktop Widget**, **Headless Reminder Daemon**, and **Native Android (Jetpack Compose via UniFFI)**.
- **100% Bring Your Own Data (BYOD)** — No NotoTasks cloud server, no telemetry, no account lock-in. Sync directly to your own **Google Drive** or **pCloud** (`nototasks_data.json`), with optional independent 2-way **Google Tasks** synchronization.
- **Native Bilingual UX** — Full **Tiếng Việt** and **English** parity across every view, shortcut, toast, and picker, with first-class **Vietnamese Lunar Calendar (Âm lịch)** support everywhere.

---

## 🎬 Live Tour

<div align="center">
  <img src="docs/assets/demo.gif" alt="NotoTasks Interactive Product Tour" width="100%" />
  <br/>
  <sub><em>Today &amp; Details → NLP Quick Add &amp; Lunar Calendar → Habits → Pomodoro Focus → Week Calendar &amp; Gantt → Eisenhower Matrix → BYOD Cloud Sync</em></sub>
</div>

---

## ✨ Key Features

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>📋 Tasks, Subtasks &amp; Smart Quick Add</h3>
      <ul>
        <li><strong>Natural-Language Quick Add</strong>: Type <code>Họp 9h mai #work !1</code> to parse date, time, tags, and priority inline.</li>
        <li><strong>Nested Subtasks &amp; Attachments</strong>: Multi-level checklists plus file pickers and <code>Ctrl+V</code> clipboard image paste with lazy cloud attachment sync.</li>
        <li><strong>Solar &amp; Lunar Recurrence</strong>: Daily, weekly, monthly, yearly, custom rules, and Vietnamese Lunar repeating schedules.</li>
        <li><strong>Smart Filters</strong>: Today, Inbox, Upcoming, Overdue, Next 7 Days, Tags, Recurring Series, Completed, Won't Do, and Trash with Undo/Redo.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>🗓️ Multi-View Planning &amp; Focus</h3>
      <ul>
        <li><strong>Calendar &amp; Gantt Timeline</strong>: Week &amp; Month views with integrated Lunar dates and multi-day drag/timeline bars.</li>
        <li><strong>Kanban &amp; Eisenhower Matrix</strong>: Organize by Project, Priority, Schedule, or Q1–Q4 Urgency/Importance quadrants.</li>
        <li><strong>Habits &amp; Streaks</strong>: Daily check-ins, quantitative targets, skip tracking, and 20-week heatmaps.</li>
        <li><strong>Pomodoro &amp; Analytics</strong>: Focus timer &amp; stopwatch linked to tasks with completion trends and daily goals.</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🔔 Reliable Cross-Device Alarms</h3>
      <ul>
        <li><strong>Windows Interactive Toasts</strong>: Native <code>nototasks://</code> protocol buttons (<strong>Complete</strong>, <strong>Snooze</strong>, <strong>Dismiss</strong>) + frosted in-app Alarm Modal.</li>
        <li><strong>Headless Reminder Daemon</strong>: Tiny <code>notoplus-reminder-daemon.exe</code> keeps firing alarms even when the main window is closed.</li>
        <li><strong>Android Exact Alarms</strong>: Dedicated foreground audio, lockscreen controls, instant cross-device cancellation on completion, and background WorkManager push.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>🪟 Frosted Glass UI &amp; Windows Integration</h3>
      <ul>
        <li><strong>3 Glass Materials</strong>: Live Glass, Blurred Wallpaper, and Solid surface — with independent Dark (Gray / Obsidian) &amp; Light themes plus automatic wallpaper accent extraction.</li>
        <li><strong>Companion Desktop Widget</strong>: Pin today's agenda &amp; Quick Add on your desktop with its own independent glass &amp; theme controls.</li>
        <li><strong>Granular Windows Startup</strong>: Independently toggle startup for Desktop App (with <code>--minimized</code> to tray), Desktop Widget, and Reminder Daemon.</li>
      </ul>
    </td>
  </tr>
</table>

---

## 🖼️ Visual Showcase

### Calendar, Gantt Timeline, Kanban & Eisenhower Matrix
<div align="center">
  <img src="docs/assets/planning-suite.png" alt="Calendar, Gantt Timeline, Kanban Board, and Eisenhower Matrix" width="100%" />
</div>

### Habits & Streaks · Pomodoro Focus · Productivity Analytics
<div align="center">
  <img src="docs/assets/focus-and-habits.png" alt="Habits, Pomodoro Timer, and Productivity Analytics" width="100%" />
</div>

### Dark & Light Frosted Glass + Standalone Desktop Widget
<div align="center">
  <img src="docs/assets/themes-and-widget.png" alt="Dark and Light Frosted Glass Themes with Desktop Widget" width="100%" />
</div>

### BYOD Cloud Sync & Granular Windows Startup Control
<div align="center">
  <img src="docs/assets/settings-byod.png" alt="BYOD Dual Cloud Sync and Windows Startup Settings" width="100%" />
</div>

---

## ☁️ BYOD Cloud Sync & Privacy

NotoTasks follows a strict **Bring Your Own Data** model:

| Capability | How It Works |
|---|---|
| **Primary Cloud Storage** | Choose **Google Drive** or **pCloud** — your full snapshot is stored directly in your own cloud account as `nototasks_data.json`. |
| **Independent Google Tasks** | Optional 2-way sync via the official Google Tasks API with per-list project mapping, completely decoupled from primary storage. |
| **Per-Account Vault Isolation** | Local, Google, and pCloud profiles each live in isolated vault directories (`%LOCALAPPDATA%\NotoTasks\vaults\*`) with onboarding merge-or-separate prompts and shared-PC wipe on sign-out. |
| **Conflict-Free Merging** | Last-Write-Wins (LWW) with Hybrid Logical Clocks (HLC), pre-sync automatic backups, and revision fencing so passive reminders never overwrite real edits on another device. |
| **OS Keyring Secrets** | OAuth tokens are persisted strictly in Windows Credential Manager / Android Keystore — never written to plaintext JSON files. |

---

## 📥 Download & Install

Grab the latest verified binaries from [**GitHub Releases**](https://github.com/hoagio107/NotoTasks/releases/latest):

| Platform | Package | Highlights |
|---|---|---|
| **Windows (Installer)** | `NotoTasks-Rust-v2.2.1-setup.exe` | Recommended · Installs Desktop App, Desktop Widget & Reminder Daemon (per-user, no Admin required) + in-app GitHub auto-updater |
| **Windows (Portable)** | `NotoTasks-Rust-v2.2.1-win64-portable.zip` | Extract and run anywhere — zero installation |
| **Android (Direct APK)** | `NotoTasks-Android-v2.2.1-arm64-v8a.apk` | `githubRelease` flavor with built-in GitHub Release update checker & SHA-256 verification |
| **Integrity Check** | `SHA256SUMS.txt` | Official SHA-256 digests for every published asset |

> **Android Distribution Flavors**: `apps/mobile-android` ships two cleanly separated Gradle product flavors — `github` (includes direct GitHub Release APK updater with SHA-256 verification) and `play` (100% Google Play compliant `.aab`, zero self-update permissions).

---

## 🏗️ Architecture

```mermaid
flowchart LR
    subgraph Core["Shared Pure Rust Core (crates/)"]
        DOM["notoplus-domain\nModels · Recurrence · Lunar · i18n"]
        STO["notoplus-storage\nAtomic JSON · Vault Isolation · HLC"]
        AUT["notoplus-auth\nOAuth PKCE · Keyring · pCloud"]
        SYN["notoplus-sync\nDrive · pCloud · Google Tasks · LWW"]
        PLT["notoplus-platform\nWin32 · Toasts · Protocol · Startup"]
        D2D["notoplus-d2d\nDirect2D · DComp · DirectWrite · Glass UI"]
        FFI["notoplus-mobile-ffi\nUniFFI 0.29 Android Bridge"]
    end

    subgraph Apps["Native Client Applications (apps/)"]
        DESK["tasks-desktop-d2d\nWindows Frosted-Glass App"]
        WGT["widget-rust\nWindows Desktop Widget"]
        DMN["reminder-daemon\nHeadless Alarm Daemon"]
        AND["mobile-android\nJetpack Compose Multi-Module App"]
    end

    DOM --> STO --> SYN
    AUT --> SYN
    PLT --> DESK
    PLT --> WGT
    PLT --> DMN
    D2D --> DESK
    D2D --> WGT
    SYN --> DESK
    SYN --> FFI --> AND
    STO --> WGT
    STO --> DMN
```

<details>
<summary><strong>Workspace Directory Layout</strong></summary>

| Path | Role |
|---|---|
| `crates/notoplus-domain` | Pure business logic: tasks, subtasks, attachments, habits, Pomodoro, Solar/Lunar recurrence, filters, analytics, VI/EN i18n |
| `crates/notoplus-storage` | Atomic crash-safe persistence, per-account BYOD vault isolation, HLC three-way prefs merging, file watcher |
| `crates/notoplus-auth` | Google OAuth PKCE & pCloud token auth backed by OS credential stores |
| `crates/notoplus-sync` | Google Drive, pCloud, independent Google Tasks 2-way sync, LWW reconciler, GitHub Releases updater |
| `crates/notoplus-platform` | Isolated Win32 APIs: single-instance mutexes, interactive alarm Toasts, `nototasks://` protocol handler, HKCU startup, wallpaper sampling |
| `crates/notoplus-d2d` | Custom immediate-mode Direct2D + DirectComposition + DirectWrite UI engine with frosted glass, spring physics, and Vietnamese IME support |
| `crates/notoplus-mobile-ffi` | UniFFI 0.29 bridge exposing the shared Rust core to Android Kotlin |
| `apps/tasks-desktop-d2d` | Primary Windows desktop application (`nototasks-d2d.exe`) |
| `apps/widget-rust` | Standalone Windows desktop widget (`notoplus-widget.exe`) |
| `apps/reminder-daemon` | Lightweight headless background alarm daemon (`notoplus-reminder-daemon.exe`) |
| `apps/mobile-android` | Native Kotlin Jetpack Compose Gradle project (`:app-nototasks`, `:core-rust`, `:core-ui`, `:core-auth`, `:feature-tasks`, `:feature-alarm`, `:feature-widget`) |

</details>

---

## 🛠️ Build from Source

### Prerequisites
- **Windows 10 / 11 (x64)** with [Rust toolchain](https://rustup.rs/) (Edition 2024)
- *(Optional, for Windows installer)* [NSIS (`makensis`)](https://nsis.sourceforge.io/)
- *(Optional, for Android)* Android SDK (`compileSdk 36`), Android NDK, `cargo-ndk`, and JDK 17+

### 1. Run Verification Suite (Rust)

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### 2. Run & Package Windows Desktop Release

```powershell
# Launch desktop app in dev/release
cargo run -p nototasks-d2d --release

# Build Release binaries + Portable ZIP + NSIS Installer + SHA256SUMS.txt
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\package-nototasks.ps1 -Version 2.2.1
```

### 3. Build & Verify Android (`github` APK / `play` AAB)

```powershell
# Run Kotlin unit tests & Android Lint for both flavors
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-mobile-android.ps1 -SkipReleaseApk

# Cross-compile Rust arm64-v8a .so, regenerate UniFFI bindings, and assemble signed GitHub Release APK
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-mobile-android.ps1 -Flavor github

# Or build Google Play AAB bundle
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-mobile-android.ps1 -Flavor play
```

---

## 📄 License

Released under the **MIT License**. Made with ❤️ and pure Rust.
