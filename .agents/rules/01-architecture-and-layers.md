---
trigger: always_on
---

# Architecture, Layer Separation & Single Source of Truth (SSOT)

## 1. Strict Unidirectional Dependency Graph

Never bypass or invert layer boundaries:

1. **Pure Shared Core (`packages/core`)**
   - Contains platform-agnostic sync engines (`DriveSyncManager`), generic utilities (`generateId`), and shared stores.
   - FORBIDDEN: importing `react`, `react-native`, `expo*`, `nativewind`, `@react-native-async-storage/async-storage`, or DOM globals without guards.
2. **Pure Task Domain (`packages/tasks`)**
   - Contains domain types (`Task`, `Project`, `Tag`, `RepeatConfig`, `TaskReminder`), `IStorageAdapter`, `repeatUtils`, canonical `dateUtils`, and `useTasksStore`.
   - Depends ONLY on `@notoplus/core` (and pure JS libs like `rrule`, `lunar-javascript`, `zustand`).
   - FORBIDDEN: importing React Native / Expo UI or storage SDKs directly. Always persist via injected `IStorageAdapter`.
3. **Platform Adapters & Services (`apps/mobile/src/api`, `apps/mobile/src/services`, `apps/mobile/modules`)**
   - Only layer permitted to import `AsyncStorage`, `GoogleSignin`, `NativeModules`, `Linking`, `fetch`, or register Android Headless JS / Alarm bridges (`NotoAlarmModule`).
   - Auth adapters MUST refresh expired tokens automatically rather than relying on stale cached tokens.
   - Sync orchestrators MUST compare remote/local `updatedAt` timestamps (or checksums) and prevent concurrent write races — never blindly overwrite newer local edits on startup.
4. **Hooks & Controllers (`apps/mobile/src/hooks`)**
   - Encapsulate calendar computation, screen view-models, and store selectors. Never call `useTasksStore()` without a selector (`local-rules/forbid-unscoped-store-subscription`).
5. **Feature Components (`apps/mobile/src/components/{tasks,calendar,settings,navigation}`) & Screens (`apps/mobile/src/screens`)**
   - Compose UI bricks from `src/components/ui/` + domain state from hooks/selectors.
   - Screens MUST stay under 150 lines and MUST NEVER import other files from `src/screens/` (`local-rules/forbid-cross-screen-import`).
6. **Pure UI Primitives (`apps/mobile/src/components/ui`)**
   - Zero imports from `@notoplus/tasks`, `@notoplus/core`, `zustand`, `src/services/`, or `src/api/` (`local-rules/forbid-ui-store-coupling`).
   - Receive all state, labels, variants, and callbacks strictly through typed props.

## 2. Single Source of Truth (Zero Overlap Policy)

Before writing a new helper, constant, hook, or modal, inspect existing canonical owners:

- **ID Generation**: Only `generateId` from `@notoplus/core`. Never use `Date.now().toString()` or `Math.random().toString(36)` in stores/components (`local-rules/forbid-ad-hoc-id-generation`). Remove duplicate copies instead of keeping two implementations.
- **Date Normalization & Calculations**: Only canonical `dateUtils` (`startOfDay`, `endOfDay`, `toLocalDateKey`). Never repeat `.setHours(0, 0, 0, 0)` or compare UTC `.toISOString()` against local dates (`local-rules/forbid-ad-hoc-date-normalization`).
- **Time Blocks & Repeat Options**: Define `TIME_BLOCKS`, repeat presets, reminder offsets, and color palettes in ONE `src/constants/` registry; share between `TodayScreen`, `CalendarScreen`, pickers, and domain filters.
- **Side-Effect Mounts**: Global sync hooks such as `useTaskAlarmsSync()` and `initStore()` mount ONCE at app root (`App.tsx`), never duplicated inside individual screens.
- **Dead / Orphaned Screens**: Maintain ONE canonical navigation flow. Do not keep legacy parallel screens/modals (e.g., old `TasksScreen` vs active `TodayScreen`/`InboxScreen`/`CalendarScreen`) with overlapping logic.

