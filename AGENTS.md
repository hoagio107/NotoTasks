# NotoTasks / NotoPlus Workspace Engineering Charter

NotoTasks is a unified pnpm + Cargo monorepo (`packages/core`, `packages/tasks`, `packages/notes`, `packages/editor`, `vendor/*`, `crates/notoplus-*`, `apps/desktop-rust`, `apps/widget-rust`, `apps/mobile`, `apps/gas-web`, and frozen `legacy/desktop-tauri`) governed by strict architectural separation, Single Source of Truth (SSOT), pure domain logic, and a unified Design System UI component contract.

All detailed always-on rules live in `.agents/rules/` and are mechanically enforced by `eslint.config.js` + `eslint-local-rules.cjs`.

## Core Principles

1. **Thống nhất (Consistency)**: All UI, tokens, naming (`is/has/can/should`, `*_MS`), and user-facing copy come from centralized registries (`tailwind.config.js`, `src/constants/theme.ts`, `src/components/ui/`, `src/i18n/`).
2. **Minh bạch (Transparency)**: Zero silent `catch` blocks, zero `any`, explicit `import type`, mandatory `-- <reason>` on any non-local `eslint-disable`, and scoped `TODO(scope): ...` comments.
3. **Tách bạch (Separation of Concerns)**: Unidirectional dependencies only:
   - `packages/core` -> platform-agnostic sync, storage/widget contracts, canonical ID utilities.
   - `packages/tasks` -> pure task domain, recurring rules (`rrule` + lunar), `useTasksStore` (`IStorageAdapter`).
   - `packages/editor` -> reusable BlockNote / Shadcn rich document editor package for Desktop.
   - `crates/notoplus-{platform,domain,storage,auth,sync,editor-core}` -> pure Rust shared workspace crates (Win32 isolated strictly in `notoplus-platform`).
   - `apps/desktop-rust` -> pure Rust GPUI + `gpui-component` desktop workspace (replacing frozen `legacy/desktop-tauri`).
   - `apps/widget-rust` -> pure Rust Slint native desktop widget reusing `crates/notoplus-*`.
   - `legacy/desktop-tauri` -> frozen Tauri v2 + React reference app (`desktop-legacy`).
   - `apps/mobile/src/api` & `src/services` -> React Native / Android / Google SignIn / AsyncStorage / Alarm / Widget adapters.
   - `apps/mobile/src/hooks` & `src/components/tasks|calendar|settings` -> feature logic + composed UI.
   - `apps/mobile/src/screens` -> thin route entry shells (never importing each other).
   - `apps/mobile/src/components/ui` -> 100% pure presentational UI bricks (zero store, service, or native adapter imports).
4. **Duy nhất, không chồng chéo (Single Source of Truth)**: Never reimplement ID generation, date normalization (`startOfDay`), `TIME_BLOCKS`, pickers, modals, or empty states in feature files.
5. **Dễ bảo trì & dễ sinh code (Maintainability & AI Codegen)**: Max 300 lines/file, max 150 lines/component, cognitive complexity <= 15, granular Zustand selectors (`useTasksStore(s => ...)`), zero ad-hoc React Native primitives or inline styles outside `src/components/ui/`.
6. **UI thống nhất, không sinh UI tuỳ tiện**: Every screen and feature component MUST compose UI strictly from `@/components/ui` bricks and semantic theme tokens.

- **Android / Mobile**: Check existing `.agents/rules/01..03`.
- **Rust (`crates/notoplus-*`, `apps/desktop-rust`, `apps/widget-rust`)**: Follow [04-rust-standards.md](.agents/rules/04-rust-standards.md) (adapted from `Koimsurai/Arke`: strict `clippy::pedantic`, `parking_lot` over `std::sync`, `#[expect(..., reason = "...")]` over `#[allow]`, no `mod.rs`, single `// SAFETY:` op per `unsafe` block, `notoplus-platform` Win32 isolation, lossless serde + `tempfile` tests).

## Mandatory Verification Commands

Before considering any task complete, run from `e:\NotoTasks`:

```powershell
pnpm test:tasks
pnpm typecheck
pnpm lint:strict
```

And whenever Rust files are modified:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

