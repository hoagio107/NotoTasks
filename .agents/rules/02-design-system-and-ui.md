# Unified Design System & Strict Component UI Contract

All user-facing UI across the workspace MUST be assembled from standardized, centralized Design System primitives and semantic theme tokens rather than ad-hoc styling inside feature screens:

- **Desktop Windows (`apps/tasks-desktop-d2d`, `apps/widget-rust`)**: centralized Direct2D glass surfaces, wallpaper-derived accent palette, typography, and Segoe Fluent Icons in `crates/notoplus-d2d` (`04-rust-standards.md`).
- **Mobile Android (`apps/mobile-android`)**: pure Jetpack Compose Design System under `:core-ui` (`NotoThemeTokens.colors`, `NotoPaletteSwatches`, `NotoBricks`, `NotoSettingsBricks`, `NotoDialogs`, `NotoStringsVi`/`NotoStringsEn` + delegated `*Strings.kt` — `05-android-kotlin-uniffi.md`).
- **Legacy GPUI (`apps/tasks-desktop`)**: centralized palette/typography/icons in `crates/notoplus-ui`.

## 1. UI Authoring Decision Rule (All Platforms)

When building a new feature or screen (Rust Direct2D or Android Compose):
1. Inspect the canonical UI library FIRST (`crates/notoplus-d2d` or `:core-ui`).
2. If an existing brick covers 80%+ of the requirement, add a clean semantic variant prop (`variant`, `size`, `tone`) inside the UI library — NEVER copy-paste raw markup or invent parallel `CustomXxx` primitives in feature modules.
3. Keep Android Kotlin files `<= 300` non-blank/non-comment code lines (mechanically enforced by `android_kotlin_enforces_file_size_budget`) and Rust functions within clippy complexity/length caps (`<= 120` lines, cognitive complexity `<= 18`).
4. Never hardcode raw `Color(0x...)` / `Color.White` / `Color.Black` outside `NotoTheme.kt` on Android (mechanically enforced by `android_kotlin_enforces_layer_and_theme_isolation`), and always derive Direct2D colors from the active `ThemePalette` / `GlassSurfaceMode`.

## 2. Cross-Platform Visual Craft & Interaction Invariants

Synthesized from `ui-ux-pro-max` and `Astryx` (see `.agents/skills/notoplus-ui-craft/SKILL.md` for full runbook):

1. **Distinct 4-Tier Surface Hierarchy**: Maintain measurable contrast across `canvas -> surface -> card -> popover` in BOTH Light and Dark modes (plus Wallpaper Glass / Acrylic / Solid modes on Desktop & Widget). Never collapse `hover == selected == border` or `bg == card == popover`.
2. **Semantic Priority & Accessible Contrast**: Use the unified priority heat ramp across Desktop & Mobile (`Urgent = Red`, `High = Orange`, `Medium = Amber`, `Low = Blue`, `None = Slate`). Every badge/chip/text pair MUST meet `>= 4.5:1` contrast in both Light and Dark modes.
3. **Rows Over Card-Soup & Bounded Reading Width**: Render dense task/tag lists as scannable rows with hairline dividers inside clean sections. Reserve `Card` for Kanban cards, KPI tiles, and self-contained settings/sync panels.
4. **Zero Structural Emojis or ASCII Icons**: Always render vector/glyph icons (`Segoe Fluent Icons` in Direct2D, `Icons.Rounded` in Compose, `Tabler SVG` in legacy GPUI) with uniform sizing and tooltips on icon-only controls. Never use raw emojis (`⏰`, `🔔`, `📌`) or `<` / `>` / `x` text as UI icons (mechanically enforced by `source_checks.rs`).
5. **Complete Interactive States & Real Overlays**: Every clickable control MUST define hover + active/pressed + focus states without layout shift; popovers and modals MUST float cleanly above content (and respect the active backdrop/glass mode), close deterministically on outside click / `Escape` (except blocking onboarding prompts), and never clip off-screen.
6. **Typography & Tabular Precision**: Set explicit line-height on multi-line copy, proper text ellipsis on truncated labels, and tabular numerals for dates, times, badges, KPIs, and countdown timers.
7. **100% Bilingual Copy Parity (VI & EN)**: Never mix hardcoded English and Vietnamese literals inside UI components. Store all user-facing copy in centralized dictionaries (`crates/notoplus-domain/src/i18n.rs`, `:core-ui/.../i18n/*.kt`) with mechanical VI/EN key parity checks.
