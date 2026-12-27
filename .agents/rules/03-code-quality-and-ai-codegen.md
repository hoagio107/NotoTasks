---
trigger: always_on
---

# Code Quality, Transparency & AI-Codegen Standards

## 1. Function, File & Complexity Budgets

- **Max File Length**: `<= 300` non-blank/non-comment lines across TypeScript (`max-lines` -> error under `lint:strict`) and Android Kotlin (`android_kotlin_enforces_file_size_budget`).
- **Max Component / Hook Length**: `<= 150` lines in TypeScript (`local-rules/max-component-lines`). Split large pickers, modals, and ViewModels into cohesive subcomponents and internal delegates.
- **Complexity Caps**: Cyclomatic complexity `<= 15`, SonarJS cognitive complexity `<= 15`. Use lookup maps/tables and early returns instead of nested `if/else` chains or repeated ternaries.
- **No Duplicated Logic**: `sonarjs/no-identical-functions`, `sonarjs/no-duplicated-branches`, `sonarjs/no-all-duplicated-branches`, and `sonarjs/no-duplicate-string` must stay clean.

## 2. Transparency & Error Handling

- **Explicit Error Handling** (`local-rules/forbid-empty-catch`): Every `catch (err)` / `runCatching` block MUST recover meaningfully, surface user-visible error feedback (snackbar/banner/state), log via a centralized logger, or rethrow typed domain errors. Never silently swallow exceptions.
- **Strict Type Safety**:
  - `@typescript-eslint/no-explicit-any: error` (use `unknown` + runtime type guards/parsers for `fetch().json()`, storage JSON, and native payloads).
  - Use `import type { ... }` consistently (`@typescript-eslint/consistent-type-imports: error`).
  - Serialize async store initializations and mutations explicitly to prevent load/write race conditions.
- **No Silent Rule Suppression** (`local-rules/require-eslint-disable-description`):
  - Suppressing `local-rules/*` is strictly forbidden.
  - Any other `eslint-disable` comment MUST explain why after `--` (e.g., `// eslint-disable-next-line react-hooks/exhaustive-deps -- runs once on mount`).

## 3. Naming, Constants, i18n & AI-Codegen Predictability

- **Semantic Naming**:
  - Booleans start with `is`, `has`, `can`, `should`, `show`, `enable`, or `allow` (`local-rules/enforce-boolean-naming`).
  - Async callbacks/timers use named `*_MS` constants instead of bare numeric literals (`local-rules/forbid-magic-timeout`).
  - `TODO` / `FIXME` comments follow `TODO(scope): actionable next step` (`local-rules/forbid-contextless-todo`).
- **Unified Bilingual Copy (`local-rules/require-i18n-strings`)**:
  - Never mix English and Vietnamese hardcoded literals inside UI components. Store all UI strings in centralized typed dictionaries (`crates/notoplus-domain/src/i18n.rs`, `:core-ui/.../i18n/NotoStrings*.kt`, or `src/i18n/`) with 100% VI/EN parity.
- **Shallow Predictable Imports (`local-rules/forbid-deep-relative-imports`)**:
  - Use `@/*` aliases or barrel exports (`index.ts`) rather than `../../../` relative chains.
- **Pre-Codegen & Verification Checklist**:
  1. Verify exact types in `packages/tasks/src/types/index.ts`, `crates/notoplus-domain/src/`, and `crates/notoplus-mobile-ffi/src/`.
  2. Reuse canonical utilities (`generateId`, `dateUtils`, `repeatUtils`, `TaskDateHelpers`, `MarkdownHelpers`) and Design System bricks.
  3. Update all dependent callers when adding/changing callbacks (`onSave`, `onSelect`, `onConfirm`) — verify no no-op callbacks drop user data.
  4. Verify mandatory commands pass after changes:
     - TS/Web: `pnpm test:tasks`, `pnpm typecheck`, `pnpm lint:strict`
     - Rust: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
     - Android / FFI: `pnpm android:verify`
