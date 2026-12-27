---
trigger: always_on
---

# Architecture, Layer Separation & Single Source of Truth (SSOT)

## 1. Strict Unidirectional Dependency Graph

Never bypass or invert layer boundaries across the TypeScript, Rust, and Android Gradle layers:

1. **Pure Shared Core (`packages/core`)**
   - Contains platform-agnostic sync engines (`DriveSyncManager`), generic utilities (`generateId`), and shared stores.
   - FORBIDDEN: importing `react`, `react-native`, `expo*`, `nativewind`, `@react-native-async-storage/async-storage`, or DOM globals without guards.
2. **Pure Task & Notes Domains (`packages/tasks`, `packages/notes`)**
   - Contains domain types (`Task`, `Project`, `Tag`, `RepeatConfig`, `TaskReminder`), `IStorageAdapter`, `repeatUtils`, canonical `dateUtils`, and `useTasksStore`.
   - Depends ONLY on `@notoplus/core` (and pure JS libs like `rrule`, `lunar-javascript`, `zustand`).
   - FORBIDDEN: importing UI frameworks or platform storage SDKs directly. Always persist via injected `IStorageAdapter`.
3. **Reusable Web Editor & GAS Web (`packages/editor`, `apps/gas-web`)**
   - Compose pure domain packages with centralized UI primitives and granular Zustand selectors (`useTasksStore(s => ...)` — `local-rules/forbid-unscoped-store-subscription`).
   - Auth/sync orchestrators MUST compare remote/local `updatedAt` timestamps (or checksums) and prevent concurrent write races — never blindly overwrite newer local edits on startup.
4. **Pure Rust Shared Workspace (`crates/notoplus-{platform,domain,storage,auth,sync,editor-core,mobile-ffi,ui}`)**
   - Governed by `04-rust-standards.md`. Win32/OS APIs are isolated strictly inside `crates/notoplus-platform`.
   - Consumed by `apps/desktop-rust` (Knowledge Base), `apps/tasks-desktop` (standalone Tasks), `apps/widget-rust` (Slint desktop widget), and `crates/notoplus-mobile-ffi` (UniFFI bridge).
5. **Native Android Kotlin Compose (`apps/mobile-android`)**
   - Governed by `05-android-kotlin-uniffi.md`: `:core-rust` -> `:core-ui` / `:core-auth` -> `:feature-{alarm,widget,tasks,notes}` -> `:app-nototasks` & `:app-notoplus`.
   - `:feature-tasks` and `:feature-notes` are completely decoupled; `:core-ui` remains pure UI without FFI or auth coupling.
   - *(Note: legacy React Native `apps/mobile` has been removed; `legacy/desktop-tauri` is frozen.)*

## 2. Single Source of Truth (Zero Overlap Policy)

Before writing a new helper, constant, hook, or modal, inspect existing canonical owners:

- **ID Generation**: Only `generateId` from `@notoplus/core` in TypeScript (`local-rules/forbid-ad-hoc-id-generation`) and `uuid::Uuid` / deterministic `rec:<series>:<YYYY-MM-DD>` helpers in `crates/notoplus-domain`.
- **Date Normalization & Calculations**: Only canonical `dateUtils` (`startOfDay`, `endOfDay`, `toLocalDateKey`) in TS (`local-rules/forbid-ad-hoc-date-normalization`), `crates/notoplus-domain` date/lunar helpers in Rust, and `TaskDateHelpers.localMidnightMs` in Android Kotlin. Never compare UTC `.toISOString()` against local dates.
- **Constants, Time Blocks & Tokens**: Keep repeat presets, reminder offsets (signed `offset_minutes`: `-15` for timed, `+540` for all-day `09:00`), and color palettes in ONE canonical registry per platform (`crates/notoplus-domain`, `crates/notoplus-ui`, `:core-ui`).
- **Side-Effect Mounts**: Global sync hooks and lifecycle observers mount ONCE at the app root (`MainActivity` / root ViewModel / `App.tsx`), never duplicated inside leaf screens.
- **No Orphaned Parallel Implementations**: Maintain ONE canonical flow per feature; remove obsolete parallel screens instead of duplicating logic.
