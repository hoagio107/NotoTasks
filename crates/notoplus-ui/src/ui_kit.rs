use crate::theme::{FS_LG, FS_MD, FS_SM, FS_XS, NotoPalette, shadow_sm, ui_px};
use gpui::{
    AnyElement, App, Bounds, Hsla, IntoElement, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage as _, WindowBounds, div, img, point,
    px as raw_px, size, svg,
};
use gpui_component::tooltip::Tooltip;
use notoplus_domain::models::DesktopPrefs;

/// Restores persisted desktop window bounds safely within visible screen geometry.
#[must_use]
pub fn restored_window_bounds(
    prefs: &DesktopPrefs,
    default_w: f32,
    default_h: f32,
    min_w: f32,
    min_h: f32,
    cx: &App,
) -> WindowBounds {
    if let Some(wb) = &prefs.window_bounds
        && wb.width >= min_w
        && wb.height >= min_h
        && wb.x > -2000.0
        && wb.y > -2000.0
    {
        let rect = Bounds::new(
            point(raw_px(wb.x), raw_px(wb.y)),
            size(raw_px(wb.width), raw_px(wb.height)),
        );
        return if wb.is_maximized {
            WindowBounds::Maximized(rect)
        } else {
            WindowBounds::Windowed(rect)
        };
    }
    WindowBounds::Windowed(Bounds::centered(
        None,
        size(raw_px(default_w), raw_px(default_h)),
        cx,
    ))
}

#[must_use]
pub fn svg_icon(path: &'static str, size_px: f32, color: Hsla) -> AnyElement {
    svg()
        .path(path)
        .size(ui_px(size_px))
        .flex_shrink_0()
        .text_color(color)
        .into_any_element()
}

#[must_use]
pub fn brand_logo(size_px: f32) -> AnyElement {
    img("icons/notoplus-logo.png")
        .size(ui_px(size_px))
        .object_fit(ObjectFit::Contain)
        .flex_shrink_0()
        .into_any_element()
}

pub fn pill_chip(label: impl Into<SharedString>, p: NotoPalette) -> AnyElement {
    div()
        .px(ui_px(8.))
        .py(ui_px(3.))
        .rounded(ui_px(999.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .text_size(ui_px(FS_XS))
        .text_color(p.muted_fg)
        .child(label.into())
        .into_any_element()
}

pub fn heading_text(label: impl Into<SharedString>, p: NotoPalette) -> AnyElement {
    div()
        .text_size(ui_px(FS_LG))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(p.foreground)
        .child(label.into())
        .into_any_element()
}

pub fn with_tooltip<E: StatefulInteractiveElement>(el: E, label: impl Into<SharedString>) -> E {
    let text: SharedString = label.into();
    el.tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
}

#[must_use]
pub fn view_toolbar(left: AnyElement, right: AnyElement, p: NotoPalette) -> AnyElement {
    div()
        .w_full()
        .h(ui_px(56.))
        .px(ui_px(24.))
        .bg(p.bg)
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(ui_px(12.))
        .flex_shrink_0()
        .child(left)
        .child(right)
        .into_any_element()
}

#[must_use]
pub fn count_square_badge(count: usize, is_destructive: bool, p: NotoPalette) -> AnyElement {
    div()
        .min_w(ui_px(24.))
        .h(ui_px(24.))
        .px(ui_px(6.))
        .rounded(ui_px(6.))
        .bg(p.bg)
        .border_1()
        .border_color(p.border)
        .shadow(shadow_sm(p.is_dark))
        .flex()
        .items_center()
        .justify_center()
        .text_size(ui_px(FS_XS))
        .font_weight(if is_destructive {
            gpui::FontWeight::BOLD
        } else {
            gpui::FontWeight::MEDIUM
        })
        .text_color(if is_destructive {
            p.destructive
        } else {
            p.muted_fg
        })
        .child(count.to_string())
        .into_any_element()
}

pub fn tinted_badge(label: impl Into<SharedString>, accent: Hsla, p: NotoPalette) -> AnyElement {
    div()
        .px(ui_px(8.))
        .py(ui_px(2.))
        .rounded(ui_px(999.))
        .bg(accent.opacity(if p.is_dark { 0.2 } else { 0.12 }))
        .border_1()
        .border_color(accent.opacity(0.35))
        .text_size(ui_px(FS_XS))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(accent)
        .child(label.into())
        .into_any_element()
}

pub fn empty_state_hero(
    icon_path: &'static str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    cta: Option<AnyElement>,
    p: NotoPalette,
) -> AnyElement {
    let mut box_el = div()
        .w_full()
        .py(ui_px(64.))
        .px(ui_px(24.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(ui_px(10.))
        .child(
            div()
                .size(ui_px(48.))
                .rounded(ui_px(12.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .child(svg_icon(icon_path, 22.0, p.muted_fg)),
        )
        .child(
            div()
                .mt(ui_px(4.))
                .text_size(ui_px(FS_MD))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.foreground)
                .text_center()
                .child(title.into()),
        )
        .child(
            div()
                .max_w(ui_px(360.))
                .text_size(ui_px(FS_SM))
                .text_color(p.muted_fg)
                .text_center()
                .child(subtitle.into()),
        );
    if let Some(cta_el) = cta {
        box_el = box_el.child(div().mt(ui_px(8.)).child(cta_el));
    }
    box_el.into_any_element()
}
