---
trigger: always_on
---

# Unified Design System & Strict Component UI Contract

All user-facing UI across the workspace MUST be assembled from standardized, centralized Design System primitives and semantic theme tokens rather than ad-hoc styling inside feature screens:

- **Desktop Rust (`apps/desktop-rust`, `apps/tasks-desktop`, `apps/widget-rust`)**: centralized palette/typography/icons in `crates/notoplus-ui` and `ui/theme.slint` (`04-rust-standards.md`).
- **Mobile Android (`apps/mobile-android`)**: pure Jetpack Compose Design System under `:core-ui` (`NotoThemeTokens.colors`, `NotoPaletteSwatches`, `NotoBricks`, `NotoDialogs`, `NotoStringsVi`/`NotoStringsEn` — `05-android-kotlin-uniffi.md`).
- **Web / TypeScript Packages (`packages/editor`, `apps/gas-web`)**: centralized UI bricks + semantic Tailwind tokens mechanically checked by ESLint below.

## 1. Forbidden TypeScript / React UI Patterns (Mechanically Blocked by ESLint)

Outside designated `components/ui/**` primitives:

1. **No Raw Unwrapped Primitives** (`local-rules/forbid-native-rn-elements`):
   - NEVER import or render raw ad-hoc primitives where a Design System brick exists.
2. **No Inline Styles or Ad-hoc StyleSheets** (`local-rules/forbid-explicit-css`):
   - Inline `style={...}` is only allowed inside core UI primitives when dynamic/animated or platform-required.
3. **No Hardcoded Colors or Undefined Tokens** (`local-rules/strict-tailwind-tokens`, `local-rules/forbid-hardcoded-color-prop`):
   - NEVER use raw Tailwind palette classes (`bg-blue-600`, `text-indigo-700`, `bg-white`, `text-black`, `border-red-500`) or raw hex/rgb color props in feature JSX.
   - Always use semantic tokens (`background`, `foreground`, `card`, `popover`, `primary`, `secondary`, `muted`, `accent`, `destructive`, `success`, `warning`, `info`, `border`, `input`, `ring`) and standard font sizes (`xs`, `sm`, `base`, `lg`, `xl`, `2xl`, `3xl`, `4xl`).
4. **No Arbitrary Brackets or Ad-hoc Dimensions** (`local-rules/forbid-arbitrary-tailwind-values`, `local-rules/forbid-custom-hw-classes`):
   - NEVER write `w-[18px]`, `border-[1.5px]`, `bg-[#...]`, or scatter custom `w-10 h-10` across feature screens. Expose semantic `size` props on UI bricks instead.
5. **No Ad-hoc Class Concatenation or Unwrapped Icons** (`local-rules/forbid-template-literal-classname`, `local-rules/forbid-ad-hoc-icon`):
   - Always use `cn(...)` instead of ``className={`... ${...}`}``.
   - Always render icons via the platform icon brick / semantic tint tokens.

## 2. UI Authoring Decision Rule (All Platforms)

When building a new feature or screen (TypeScript, Rust GPUI/Slint, or Android Compose):
1. Inspect the canonical UI library FIRST (`crates/notoplus-ui`, `:core-ui`, or `components/ui`).
2. If an existing brick covers 80%+ of the requirement, add a clean semantic variant prop (`variant`, `size`, `tone`) inside the UI library — NEVER copy-paste raw markup or invent parallel `CustomXxx` primitives in feature modules.
3. Keep feature components focused, typed, free of duplicated branches, and within file/component line budgets (`<= 300` code lines/file).

## 3. Cross-Platform Visual Craft & Interaction Invariants

Synthesized from `ui-ux-pro-max` and `Astryx` (see `.agents/skills/notoplus-ui-craft/SKILL.md` for full runbook):

1. **Distinct 4-Tier Surface Hierarchy**: Maintain measurable contrast across `canvas -> surface -> card -> popover` in BOTH Light and Dark modes. Never collapse `hover == selected == border` or `bg == card == popover`.
2. **Semantic Priority & Accessible Contrast**: Use the unified priority heat ramp across Desktop & Mobile (`Urgent = Red`, `High = Orange`, `Medium = Amber`, `Low = Blue`, `None = Slate`). Every badge/chip/text pair MUST meet `>= 4.5:1` contrast in both Light and Dark modes (never draw bright amber/cyan directly on light backgrounds).
3. **Rows Over Card-Soup & Bounded Reading Width**: Render dense task/tag lists as scannable rows with hairline dividers inside a clean `Section` (capped at readable width `<= 960px` on wide desktop monitors). Reserve `Card` for Kanban cards, KPI tiles, and self-contained widgets.
4. **Zero Structural Emojis or ASCII Icons**: Always render vector icons (`Tabler SVG` in Rust, `Icons.Rounded` in Compose) with uniform sizing and tooltips on icon-only controls. Never use raw emojis (`⏰`, `🔔`) or `<` / `>` / `x` text as UI icons.
5. **Complete Interactive States & Real Overlays**: Every clickable control MUST define hover + active/pressed + focus states without layout shift; drag-and-drop targets MUST highlight via `.drag_over(...)`; secondary row actions MUST reveal progressively via `.group_hover(...)`; popovers MUST float above content instead of pushing layout down.
6. **Reuse Platform Component Libraries First**: In Rust GPUI, prefer `gpui-component` primitives (`ScrollableElement`, `Popover`, `Resizable`, `Button`, `Switch`, `TabBar`, `Spinner`, `Kbd`, `BarChart`/`AreaChart`/`PieChart`) over hand-rolled divs, keep `apply_notoplus_theme` synchronized with `ThemeColor`, and calibrate `BoxShadow::blur_radius` for GPUI Gaussian sigma (`CSS blur / 2`).
7. **Typography & Tabular Precision**: Set explicit line-height on multi-line copy, `.text_ellipsis()` on truncated text (never raw `.chars().take(N)`), and `tnum` tabular numerals for dates, times, badges, KPIs, and chart axes.
