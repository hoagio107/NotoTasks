---
name: notoplus-ui-craft
description: >-
  Synthesizes ui-ux-pro-max design intelligence and Astryx design-system foundations
  for designing, redesigning, and auditing NotoTasks interfaces across Rust Direct2D
  (apps/tasks-desktop-d2d, apps/widget-rust, crates/notoplus-d2d) and Android Jetpack
  Compose (:core-ui, :feature-tasks). Use whenever creating or polishing screens,
  themes, layouts, charts, popovers, or reviewing UI visual quality.
---

# NotoTasks UI/UX Craft Runbook

Combines **ui-ux-pro-max** (BM25 design intelligence, contrast & accessibility checklists)
and **Astryx** (4-tier surface elevation, frame-first layout, weakest-container rule,
evidence-backed UI review) adapted to Rust Direct2D (`crates/notoplus-d2d`) and Android Compose.

## Step 1: Query Design Intelligence Before Coding
1. **Product & Domain lookup (`ui-ux-pro-max`)**:
   ```powershell
   python "$env:USERPROFILE\.gemini\config\skills\ui-ux-pro-max\scripts\search.py" "<query>" --design-system --density 7 --variance 4 --motion 3 -f markdown
   python "$env:USERPROFILE\.gemini\config\skills\ui-ux-pro-max\scripts\search.py" "<ux_concern>" --domain ux -n 5
   python "$env:USERPROFILE\.gemini\config\skills\ui-ux-pro-max\scripts\search.py" "<chart_need>" --domain chart -n 4
   ```
   *(On Windows always invoke `python`, never `python3`.)*
2. **Foundational layout & token lookup (`Astryx`)**:
   ```powershell
   pnpm dlx @astryxdesign/cli docs layout/structure --dense
   pnpm dlx @astryxdesign/cli docs color --dense
   pnpm dlx @astryxdesign/cli docs elevation --dense
   ```

## Step 2: Core Visual Craft Principles (Astryx + UI/UX Pro Max)
1. **4-Tier Surface Ladder (`canvas -> surface -> card -> popover`)**:
   - Every visual layer MUST differ measurably in luminance in BOTH Light and Dark mode (and across Wallpaper Glass, Acrylic, and Solid surfaces on Desktop & Widget).
   - Never collapse `bg == card == popover` (light) or `hover == selected == border` (dark).
   - Pair dark popovers/modals with a 1px specular hairline border.
2. **Frame-First Outside-In Layout & Weakest Container Rule**:
   - Settle shell regions and width budgets BEFORE content: Icon Rail (`62px`) + `SideNav` (`220-260px`, collapsible) + `MainContent` (pinned header, readable list measure) + `DetailPanel` (`384px`, seamless right column).
   - **Rows over Card-Soup**: Dense collections (Tasks, Overdue, Unplanned, Recurring, Tags) render as clean scannable rows inside a `Section` with subtle dividers — reserve `Card` for Kanban cards, KPI tiles, and self-contained settings/sync panels.
   - **Chrome Budget**: Never stack > 3 chrome bars above the primary list; never duplicate toggles (e.g. "Show Completed" or "Add Task") in adjacent bars.
3. **Typography & Tabular Discipline**:
   - Establish hierarchy via **weight + semantic text color (`primary` / `secondary`)**, NOT by shrinking body text below `13-14px` or using disabled color for readable content.
   - Always set explicit line-height on wrapped text, proper truncation ellipsis on single-line labels, and tabular numerals on dates, times, counters, KPIs, and timers.
4. **Semantic Color, Priority & Contrast Parity**:
   - Wallpaper-derived accent (or brand preset) drives primary CTAs, active tabs, and selection — never monochrome black/white slabs.
   - Priority heat ramp stays consistent across Desktop & Android: `Urgent = Red`, `High = Orange`, `Medium = Amber`, `Low = Blue`, `None = Slate`. Never collide Urgent with Purple or Low with Success Green.
   - Tinted badges/chips MUST guarantee `>= 4.5:1` text contrast in BOTH Light and Dark modes (darken saturated hues like amber/cyan/emerald on light surfaces).
5. **Elevation & Concentric Radii**:
   - Elevation encodes stacking order only (`none` embedded -> `low` raised card/composer -> `med` floating popover -> `high` modal + scrim).
   - Concentric radius scale: `inner (4px)` -> `element (8px)` -> `container (12-14px)` -> `full (9999px)`.

## Step 3: Direct2D (`crates/notoplus-d2d`) & Compose (`:core-ui`) First-Class Reuse Checklist
Before hand-rolling any control in `apps/tasks-desktop-d2d`, `apps/widget-rust`, or `apps/mobile-android`:
- Reuse centralized primitives in `crates/notoplus-d2d/src/widgets.rs`, `color.rs`, `icons.rs`, and `:core-ui` (`NotoBricks`, `NotoSettingsBricks`, `NotoDialogs`).
- Render all icons via `Segoe Fluent Icons` (`crates/notoplus-d2d/src/icons.rs`) on Desktop/Widget and `Icons.Rounded` on Android — zero raw emojis or ASCII icons.
- Respect `GlassSurfaceMode` (`WallpaperGlass`, `Acrylic`, `Solid`) on every popover, modal, and backdrop surface.
- Ensure IME composition (`WM_IME_COMPOSITION` / `WM_UNICHAR`) and keyboard `Escape` dismissal work cleanly on every text input and overlay.

## Step 4: Evidence-Based Pre-Delivery UI Review (Astryx `is-my-code-good`)
Never declare a UI task complete without checking:
- [ ] Both Light and Dark modes checked independently (`>= 4.5:1` text contrast, visible dividers/hover/selected states).
- [ ] Zero emojis (`⏰`, `🔔`) or raw ASCII (`<`, `>`, `x`) used as structural UI icons (`Segoe Fluent Icons` / Material Vectors only).
- [ ] Narrow (`820px` desktop / `360dp` Android) and wide (`1600px`) widths checked — zero crushed columns or stretched list rows.
- [ ] Empty, loading, error, and long-title/long-description states handled gracefully with purposeful CTAs.
- [ ] Keyboard `Escape` dismisses active modal/popover/inspector cleanly; titlebar interactive controls never block window controls or trigger accidental drags.
