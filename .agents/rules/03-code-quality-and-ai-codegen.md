---
trigger: always_on
---

# Code Quality, Transparency & AI-Codegen Standards

## 1. Function, File & Complexity Budgets

- **Max File Length**: `<= 300` non-blank/non-comment lines (`max-lines` warning -> error under `lint:strict`).
- **Max Component / Hook Length**: `<= 150` lines (`local-rules/max-component-lines`). Split large pickers/modals (like date/time/repeat/reminder pickers) into cohesive subcomponents (`DateCalendarPanel`, `ReminderPresetList`, `RepeatSummaryRow`) + dedicated state hooks.
- **Complexity Caps**: Cyclomatic complexity `<= 15`, SonarJS cognitive complexity `<= 15`. Use lookup maps/tables and early returns instead of nested `if/else` chains or repeated JSX ternaries.
- **No Duplicated Logic**: `sonarjs/no-identical-functions`, `sonarjs/no-duplicated-branches`, `sonarjs/no-all-duplicated-branches`, and `sonarjs/no-duplicate-string` must stay clean.

## 2. Transparency & Error Handling

- **Explicit Error Handling** (`local-rules/forbid-empty-catch`): Every `catch (err)` block MUST either recover meaningfully, update user-visible error state (`syncError` / toast), log via a centralized logger, or rethrow typed domain errors. Never write `catch (e) {}` or commented-out catch blocks.
- **Strict Type Safety**:
  - `@typescript-eslint/no-explicit-any: error` (use `unknown` + runtime type guards/parsers for `fetch().json()`, storage JSON, and native module payloads).
  - Use `import type { ... }` consistently (`@typescript-eslint/consistent-type-imports: error`).
  - Handle async initializations explicitly (`await initStore()`, await `autoSpawnMissedTasks()`) to prevent load/write race conditions.
- **No Silent Rule Suppression** (`local-rules/require-eslint-disable-description`):
  - Suppressing `local-rules/*` is strictly forbidden.
  - Any other `eslint-disable` comment MUST explain why after `--` (e.g., `// eslint-disable-next-line react-hooks/exhaustive-deps -- runs once on mount`).

## 3. Naming, Constants, i18n & AI-Codegen Predictability

- **Semantic Naming**:
  - Booleans start with `is`, `has`, `can`, `should`, `show`, `enable`, or `allow` (`local-rules/enforce-boolean-naming`).
  - Async callbacks/timers use named `*_MS` constants instead of bare numeric literals (`local-rules/forbid-magic-timeout`).
  - `TODO` / `FIXME` comments follow `TODO(scope): actionable next step` (`local-rules/forbid-contextless-todo`).
- **Unified Language / Copy (`local-rules/require-i18n-strings`)**:
  - Never mix English and Vietnamese hardcoded literals inside JSX components. Store all UI strings in centralized typed dictionaries (`src/i18n/`) with typed keys so AI codegen can reuse labels predictably.
- **Shallow Predictable Imports (`local-rules/forbid-deep-relative-imports`)**:
  - Use `@/*` aliases or barrel exports (`index.ts`) rather than `../../../` relative chains.
- **Pre-Codegen Checklist**:
  1. Verify exact types in `packages/tasks/src/types/index.ts` and `packages/core/src/`.
  2. Reuse `@notoplus/core` / `@notoplus/tasks` utilities (`generateId`, `dateUtils`, `repeatUtils`) + `src/components/ui/` bricks.
  3. Update all dependent callers when adding/changing modal callbacks (`onSave`, `onSelect`, `onConfirm`) — verify no no-op callbacks (`() => setVisible(false)`) drop user data!
  4. Verify `pnpm typecheck`, `pnpm lint:strict`, and domain tests pass after every change.

