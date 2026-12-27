use crate::shell::sidebar::svg_icon;
use crate::theme::px;
use crate::theme::{FS_15, FS_SM, FS_XS, NotoPalette, elev_dialog, elev_menu, elev_thumb};
use gpui::{
    AnyElement, Div, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled, div,
};

pub(crate) use notoplus_ui::ui_kit::with_tooltip;

/// Tauri `ColorPicker` standard 10-color row + 30 theme shades (4 rows × 10 columns).
pub(crate) const TAURI_COLOR_PALETTE: [&str; 40] = [
    // Row 1: Standard vivid colors (matches Tauri Standard Colors)
    "#EF4444", "#F97316", "#F59E0B", "#EAB308", "#22C55E", "#10B981", "#06B6D4", "#3B82F6",
    "#8B5CF6", "#EC4899", // Row 2: Soft pastel tints
    "#FCA5A5", "#FDBA74", "#FCD34D", "#FDE047", "#86EFAC", "#6EE7B7", "#67E8F9", "#93C5FD",
    "#C4B5FD", "#F9A8D4", // Row 3: Deep saturated shades
    "#B91C1C", "#C2410C", "#B45309", "#A16207", "#15803D", "#047857", "#0E7490", "#1D4ED8",
    "#6D28D9", "#BE185D", // Row 4: Neutrals & slates
    "#18181B", "#3F3F46", "#52525B", "#71717A", "#94A3B8", "#64748B", "#475569", "#334155",
    "#78716C", "#0F766E",
];

/// Curated 16 Tabler project icons matching Tauri's `IconPicker`.
pub(crate) const PROJECT_ICON_CATALOG: [&str; 16] = [
    "folder",
    "star",
    "zap",
    "book",
    "code",
    "inbox",
    "calendar",
    "flag",
    "home",
    "briefcase",
    "heart",
    "target",
    "rocket",
    "bulb",
    "shopping-cart",
    "music",
];

/// Primary filled CTA button (`32px` height, `14px` text, `r_8`).
pub(crate) fn arke_primary_btn(id: impl Into<ElementId>, p: NotoPalette) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(p.primary)
        .text_size(px(FS_SM))
        .text_color(p.primary_fg)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.primary_hover()))
        .active(move |s| s.bg(p.primary_pressed()))
}

/// Standard outlined button (`32px` height, `14px` text, `r_8`, `1px line_strong`).
pub(crate) fn arke_standard_btn(
    id: impl Into<ElementId>,
    active: bool,
    p: NotoPalette,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(if active {
            p.primary_soft()
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if active {
            p.primary_ring()
        } else {
            p.line_strong()
        })
        .text_size(px(FS_SM))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .active(move |s| s.bg(p.wash_strong()))
}

/// Quiet borderless button (`32px` height, `14px` text, `r_8`).
pub(crate) fn arke_quiet_btn(
    id: impl Into<ElementId>,
    active: bool,
    p: NotoPalette,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .px(px(10.))
        .rounded(px(8.))
        .bg(if active {
            p.wash_strong()
        } else {
            gpui::transparent_black()
        })
        .text_size(px(FS_SM))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .active(move |s| s.bg(p.wash_strong()))
}

/// Danger filled button (`32px` height, `14px` text, `r_8`).
pub(crate) fn arke_danger_btn(id: impl Into<ElementId>, p: NotoPalette) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(32.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(p.destructive)
        .text_size(px(FS_SM))
        .text_color(NotoPalette::destructive_fg())
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.destructive_hover()))
}

/// Borderless square icon button (standard `32px` -> `r_8`, compact `<=24px` -> `r_4`).
pub(crate) fn arke_icon_btn(
    id: impl Into<ElementId>,
    size_px: f32,
    active: bool,
    p: NotoPalette,
) -> Stateful<Div> {
    let radius = if size_px <= 24.0 { 4.0 } else { 8.0 };
    div()
        .id(id)
        .size(px(size_px))
        .rounded(px(radius))
        .bg(if active {
            p.wash_strong()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .active(move |s| s.bg(p.wash_strong()))
}

/// Segmented control recessed groove (`h = 32px` with `28px` items + `2px` padding).
#[must_use]
pub(crate) fn arke_segmented_track(p: NotoPalette) -> Div {
    div()
        .h(px(32.))
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded(px(8.))
        .bg(p.segment_track())
}

/// Segmented control item (`28px` height inside `32px` track, `14px` text, concentric `r_6`).
pub(crate) fn arke_segment_item(
    id: impl Into<ElementId>,
    icon: Option<&'static str>,
    label: impl Into<SharedString>,
    active: bool,
    p: NotoPalette,
) -> Stateful<Div> {
    let fg = if active { p.foreground } else { p.body_fg() };
    let mut item = div()
        .id(id)
        .h(px(28.))
        .px(px(10.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .cursor_pointer();
    if active {
        item = item.bg(p.segment_thumb()).shadow(elev_thumb(p));
    } else {
        item = item
            .hover(move |s| s.bg(p.wash()).text_color(p.foreground))
            .active(move |s| s.bg(p.wash_strong()));
    }
    if let Some(ico) = icon {
        item = item.child(svg_icon(ico, 14.0, fg));
    }
    item.child(
        div()
            .text_size(px(FS_SM))
            .font_weight(if active {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_color(fg)
            .child(label.into()),
    )
}

/// Arke on/off switch (`40x20` pill track, `14px` circular thumb).
#[must_use]
pub(crate) fn arke_switch_visual(on: bool, p: NotoPalette) -> AnyElement {
    div()
        .flex_none()
        .w(px(40.))
        .h(px(20.))
        .px(px(3.))
        .rounded(px(999.))
        .bg(if on { p.primary } else { p.wash_strong() })
        .border_1()
        .border_color(if on {
            gpui::transparent_black()
        } else {
            p.line_strong()
        })
        .flex()
        .items_center()
        .child(
            div()
                .ml(px(if on { 18. } else { 0. }))
                .size(px(14.))
                .rounded(px(999.))
                .bg(if on { p.primary_fg } else { p.body_fg() }),
        )
        .into_any_element()
}

/// Neutral metadata chip (`12px`).
pub(crate) fn pill_chip(label: impl Into<SharedString>, p: NotoPalette) -> AnyElement {
    div()
        .px(px(8.))
        .py(px(2.))
        .rounded(px(4.))
        .bg(p.muted)
        .text_size(px(FS_XS))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.body_fg())
        .child(label.into())
        .into_any_element()
}

/// Section heading (`15px semibold`).
pub(crate) fn heading_text(label: impl Into<SharedString>, p: NotoPalette) -> AnyElement {
    div()
        .text_size(px(FS_15))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.heading_fg())
        .child(label.into())
        .into_any_element()
}

/// Soft semantic badge (`12px`, `r_4`).
pub(crate) fn orbi_pastel_pill(label: impl Into<SharedString>, fg: Hsla, bg: Hsla) -> AnyElement {
    div()
        .px(px(8.))
        .py(px(2.))
        .rounded(px(4.))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(FS_XS))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(label.into())
        .into_any_element()
}

/// Thin progress bar using Arke `signal` fill on subtle track + tabular `%`.
#[must_use]
pub(crate) fn orbi_progress_bar(done: usize, total: usize, p: NotoPalette) -> AnyElement {
    let pct: u32 = if total == 0 {
        0
    } else {
        let d = u64::try_from(done).unwrap_or(0);
        let t = u64::try_from(total).unwrap_or(1).max(1);
        u32::try_from((d.saturating_mul(100)) / t).unwrap_or(100)
    };
    let ratio = (f32::from(u16::try_from(pct).unwrap_or(100)) / 100.0).clamp(0.0, 1.0);
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .h(px(4.))
                .rounded(px(999.))
                .bg(p.wash_strong())
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(ratio))
                        .rounded(px(999.))
                        .bg(if pct == 100 { p.success() } else { p.primary }),
                ),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.muted_fg)
                .child(format!("{pct}%")),
        )
        .into_any_element()
}

/// Invisible flexible drag region (`HTCAPTION` on Windows) placed in empty header gaps
/// so frameless windows stay effortlessly draggable and double-click-maximizable without
/// intercepting clicks on adjacent buttons.
#[must_use]
pub(crate) fn window_drag_spacer() -> AnyElement {
    div()
        .flex_1()
        .h_full()
        .min_w(px(16.))
        .window_control_area(gpui::WindowControlArea::Drag)
        .into_any_element()
}

/// Arke `44px` Context Bar sitting directly at the top of the raised Paper sheet.
#[must_use]
pub(crate) fn view_toolbar(left: AnyElement, right: AnyElement, p: NotoPalette) -> AnyElement {
    div()
        .w_full()
        .h(px(44.))
        .px(px(16.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .gap(px(10.))
        .flex_shrink_0()
        .child(left)
        .child(window_drag_spacer())
        .child(right)
        .into_any_element()
}

/// Subtle tabular count badge (`12px`).
#[must_use]
pub(crate) fn count_square_badge(count: usize, is_destructive: bool, p: NotoPalette) -> AnyElement {
    let (fg, bg) = if is_destructive {
        (p.destructive_text(), p.destructive_soft())
    } else {
        (p.body_fg(), p.muted)
    };
    div()
        .min_w(px(22.))
        .h(px(20.))
        .px(px(6.))
        .rounded(px(4.))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(FS_XS))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(count.to_string())
        .into_any_element()
}

/// Soft accent tag chip (`12px`).
pub(crate) fn tinted_badge(
    label: impl Into<SharedString>,
    accent: Hsla,
    p: NotoPalette,
) -> AnyElement {
    div()
        .px(px(7.))
        .py(px(2.))
        .rounded(px(4.))
        .bg(accent.opacity(if p.is_dark { 0.18 } else { 0.12 }))
        .text_size(px(FS_XS))
        .font_weight(FontWeight::MEDIUM)
        .text_color(accent)
        .child(label.into())
        .into_any_element()
}

/// Flat Arke empty state directly on Paper (zero card box).
pub(crate) fn empty_state_hero(
    icon_path: &'static str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    cta: Option<AnyElement>,
    p: NotoPalette,
) -> AnyElement {
    let mut box_el = div()
        .w_full()
        .py(px(56.))
        .px(px(24.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .child(svg_icon(icon_path, 28.0, p.muted_fg))
        .child(
            div()
                .mt(px(4.))
                .text_size(px(FS_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(title.into()),
        )
        .child(
            div()
                .max_w(px(380.))
                .text_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(subtitle.into()),
        );
    if let Some(btn) = cta {
        box_el = box_el.child(div().mt(px(8.)).child(btn));
    }
    box_el.into_any_element()
}

/// Tauri `PopoverContent` container (`rounded-lg` 8px, `bg-popover`, 1px border, `elev_dialog`).
pub(crate) fn tauri_popover_shell(
    id: impl Into<ElementId>,
    width_px: f32,
    p: NotoPalette,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(width_px))
        .rounded(px(8.))
        .bg(p.popover)
        .border_1()
        .border_color(p.border)
        .shadow(elev_dialog(p))
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
}

/// Tauri `DropdownMenuContent` container (`rounded-lg` 8px, `p-1` 4px, `bg-popover`, `elev_menu`).
pub(crate) fn tauri_dropdown_shell(
    id: impl Into<ElementId>,
    width_px: f32,
    p: NotoPalette,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(width_px))
        .p(px(4.))
        .rounded(px(8.))
        .bg(p.popover)
        .border_1()
        .border_color(p.border)
        .shadow(elev_menu(p))
        .flex()
        .flex_col()
        .gap(px(2.))
        .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
}

/// Full-bleed hairline menu separator (`DropdownMenuSeparator`).
#[must_use]
pub(crate) fn tauri_menu_divider(p: NotoPalette) -> AnyElement {
    div()
        .w_full()
        .h(px(1.))
        .my(px(3.))
        .bg(p.border)
        .into_any_element()
}

/// Full-window dialog veil (`bg-black/10` / dark scrim) covering the frameless surface cleanly.
pub(crate) fn tauri_dialog_backdrop(id: impl Into<ElementId>, p: NotoPalette) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .inset_0()
        .bg(p.veil())
        .flex()
        .items_center()
        .justify_center()
}

/// Tauri `DialogContent` card (`rounded-xl` 12px, `bg-popover`, 1px border, `elev_dialog`).
pub(crate) fn tauri_dialog_card(
    id: impl Into<ElementId>,
    width_px: f32,
    p: NotoPalette,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(width_px))
        .max_w(gpui::relative(0.94))
        .max_h(gpui::relative(0.92))
        .rounded(px(12.))
        .bg(p.popover)
        .border_1()
        .border_color(p.border)
        .shadow(elev_dialog(p))
        .overflow_hidden()
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
}

/// Tauri `DialogHeader` (`16px` medium title, optional `14px` muted description, optional top-right `×`).
pub(crate) fn tauri_dialog_header(
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    leading_icon: Option<(&'static str, Hsla)>,
    close_btn: Option<AnyElement>,
    p: NotoPalette,
) -> AnyElement {
    let mut title_row = div().flex().items_center().gap(px(8.));
    if let Some((ico, col)) = leading_icon {
        title_row = title_row.child(svg_icon(ico, 18.0, col));
    }
    title_row = title_row.child(
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.heading_fg())
            .child(title.into()),
    );

    let mut left_col = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(title_row);
    if let Some(sub) = subtitle {
        left_col = left_col.child(div().text_size(px(FS_SM)).text_color(p.muted_fg).child(sub));
    }

    let mut header = div()
        .px(px(16.))
        .pt(px(16.))
        .pb(px(12.))
        .flex()
        .items_start()
        .justify_between()
        .gap(px(8.))
        .child(left_col);
    if let Some(btn) = close_btn {
        header = header.child(btn);
    }
    header.into_any_element()
}

/// Tauri full-bleed recessed `DialogFooter` (`border-t bg-muted/50 px-4 py-3`).
pub(crate) fn tauri_dialog_footer(
    left: Option<AnyElement>,
    right: AnyElement,
    p: NotoPalette,
) -> AnyElement {
    let mut row = div()
        .w_full()
        .px(px(16.))
        .py(px(12.))
        .border_t_1()
        .border_color(p.border)
        .bg(p.muted)
        .flex()
        .items_center()
        .gap(px(8.));
    if let Some(l) = left {
        row = row.justify_between().child(l).child(right);
    } else {
        row = row.justify_end().child(right);
    }
    row.into_any_element()
}

/// Compact `Checkbox` visual (`16x16` rounded-4, primary fill + check when on).
#[must_use]
pub(crate) fn tauri_checkbox_visual(checked: bool, p: NotoPalette) -> AnyElement {
    let mut box_el = div()
        .flex_none()
        .size(px(16.))
        .rounded(px(4.))
        .bg(if checked {
            p.primary
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if checked { p.primary } else { p.line_strong() })
        .flex()
        .items_center()
        .justify_center();
    if checked {
        box_el = box_el.child(svg_icon("icons/check.svg", 11.0, p.primary_fg));
    }
    box_el.into_any_element()
}
