---
name: notoplus-ui-craft
description: >-
  Synthesizes ui-ux-pro-max design intelligence and Astryx design-system foundations
  for designing, redesigning, and auditing NotoTasks & NotoPlus interfaces across
  Rust GPUI (apps/tasks-desktop, apps/desktop-rust, crates/notoplus-ui), Slint
  (apps/widget-rust), and Android Jetpack Compose (:core-ui, :feature-tasks,
  :feature-notes). Use whenever creating or polishing screens, themes, layouts,
  charts, popovers, or reviewing UI visual quality.
---

# NotoPlus & NotoTasks UI/UX Craft Runbook

Combines **ui-ux-pro-max** (BM25 design intelligence, contrast & accessibility checklists)
and **Astryx** (4-tier surface elevation, frame-first layout, weakest-container rule,
evidence-backed UI review) adapted to Rust GPUI, Slint, and Android Compose.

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
   - Every visual layer MUST differ measurably in luminance in BOTH Light and Dark mode.
   - Never collapse `bg == card == popover` (light) or `hover == selected == border` (dark).
   - Pair dark popovers/modals with a 1px specular hairline border (`foreground.opacity(0.10)`).
2. **Frame-First Outside-In Layout & Weakest Container Rule**:
   - Settle shell regions and width budgets BEFORE content: `SideNav` (`220-248px`, resizable/collapsible) + `MainContent` (pinned header, readable list measure `<= 880-960px` on wide viewports) + `DetailPanel` (`340-400px`, resizable, `hasDivider`).
   - **Rows over Card-Soup**: Dense collections (Tasks, Overdue, Unplanned, Recurring, Tags) render as clean scannable rows inside a `Section` with subtle dividers — reserve `Card` for Kanban cards, KPI tiles, and self-contained widgets.
   - **Chrome Budget**: Never stack > 3 chrome bars above the primary list; never duplicate toggles (e.g. "Show Completed" or "Add Task") in adjacent bars.
3. **Typography & Tabular Discipline**:
   - Establish hierarchy via **weight + semantic text color (`primary` / `secondary`)**, NOT by shrinking body text below `13-14px` or using disabled color for readable content.
   - Always set explicit `.line_height(...)` on wrapped text, `.text_ellipsis()` on single-line truncation (never raw `.chars().take(N)`), and OpenType `tnum` tabular numerals on dates, times, counters, KPIs, and chart ticks.
4. **Semantic Color, Priority & Contrast Parity**:
   - Brand accent (`#4772FA` light / `#5B84FF` dark) drives primary CTAs, active tabs, and selection — never monochrome black/white slabs.
   - Priority heat ramp stays consistent across Desktop & Android: `Urgent = Red`, `High = Orange`, `Medium = Amber`, `Low = Blue`, `None = Slate`. Never collide Urgent with Purple or Low with Success Green.
   - Tinted badges/chips MUST guarantee `>= 4.5:1` text contrast in BOTH Light and Dark modes (darken saturated hues like amber/cyan/emerald on light surfaces).
5. **Elevation & Concentric Radii**:
   - Elevation encodes stacking order only (`none` embedded -> `low` raised card/composer -> `med` floating popover -> `high` modal + scrim).
   - **GPUI Shadow Calibration**: GPUI's `BoxShadow::blur_radius` is Gaussian sigma (`CSS blur / 2`). Use `px(1.5)` for `sm`, `px(3.)` + `px(2.)` for `md`, `px(6.)` for `lg` — never raw CSS `10px/24px` blur values.
   - Concentric radius scale: `inner (4px)` -> `element (8px)` -> `container (12px)` -> `full (9999px)`.

## Step 3: GPUI & `gpui-component` First-Class Reuse Checklist
Before hand-rolling any desktop widget in `apps/tasks-desktop` or `apps/desktop-rust`, prefer:
- `gpui_component::scroll::ScrollableElement` (`.overflow_y_scrollbar()`) over bare `.overflow_y_scroll()`.
- `gpui_component::popover::Popover` over inline-expanding panels that shift layout.
- `gpui_component::resizable::{h_resizable, resizable_panel}` for multi-pane shells.
- `gpui_component::button::{Button, ButtonVariants}`, `switch::Switch`, `tab::TabBar`, `spinner::Spinner`, `kbd::Kbd`, `progress::Progress`.
- `gpui_component::chart::{BarChart, AreaChart, LineChart, PieChart}` over hand-drawn div bars.
- GPUI native `.group(...)` + `.group_hover(...)` (progressive disclosure of row actions & drag handles), `.drag_over::<T>(...)` (drop zone ring), `.active(...)` (pressed tactile state), `.focus(...)` (keyboard focus ring), and `with_tooltip` on every icon-only control.
- Sync the complete `gpui_component::ThemeColor` struct inside `apply_notoplus_theme`.

## Step 4: Evidence-Based Pre-Delivery UI Review (Astryx `is-my-code-good`)
Never declare a UI task complete without checking:
- [ ] Both Light and Dark modes checked independently (`>= 4.5:1` text contrast, visible dividers/hover/selected states).
- [ ] Zero emojis (`⏰`, `🔔`) or raw ASCII (`<`, `>`, `x`) used as structural UI icons (Tabler SVGs / Material Vectors only).
- [ ] Narrow (`820px` desktop / `360dp` Android) and wide (`1600px`) widths checked — zero crushed columns or 1400px stretched list rows.
- [ ] Empty, loading, error, and long-title/long-description states handled gracefully with purposeful CTAs.
- [ ] Keyboard `Escape` dismisses active modal/popover/inspector cleanly; `TitleBar` interactive controls block window drag (`block_titlebar_drag`).
