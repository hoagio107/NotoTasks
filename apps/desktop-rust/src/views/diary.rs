use crate::editor::canvas::render_block_editor_canvas;
use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::theme::{FS_LG, FS_SM, FS_XS, NotoPalette};
use chrono::Local;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::recurrence::local_ms_to_naive_date;

const MOOD_OPTIONS: &[(&str, &str, &str, &str)] = &[
    ("happy", "icons/smile.svg", "Vui vẻ", "Happy"),
    ("calm", "icons/sun.svg", "Bình yên", "Calm"),
    ("neutral", "icons/meh.svg", "Bình thường", "Neutral"),
    ("tired", "icons/frown.svg", "Mệt mỏi", "Tired"),
    ("energized", "icons/zap.svg", "Năng lượng", "Energized"),
];

const WEATHER_OPTIONS: &[(&str, &str, &str, &str)] = &[
    ("sunny", "icons/sun.svg", "Nắng", "Sunny"),
    ("cloudy", "icons/cloud.svg", "Nhiều mây", "Cloudy"),
    ("rainy", "icons/zap.svg", "Mưa", "Rainy"),
];

fn mood_icon_for(emotion: &str) -> &'static str {
    MOOD_OPTIONS
        .iter()
        .find(|(key, _, _, _)| *key == emotion)
        .map_or("icons/smile.svg", |(_, icon, _, _)| *icon)
}

fn render_diary_lock_screen(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut card = div()
        .w(px(420.))
        .p(px(24.))
        .rounded(px(12.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(svg_icon("icons/lock.svg", 20.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_LG))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(p.foreground)
                        .child(strings.diary_lock_heading),
                ),
        )
        .child(Input::new(&shell.diary_ui.pin_input))
        .child(
            div()
                .id("btn-diary-unlock")
                .h(px(34.))
                .px(px(14.))
                .rounded(px(8.))
                .bg(p.primary)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, w, c| this.unlock_diary_with_pin(w, c)))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.primary_fg)
                        .child(strings.diary_unlock_btn),
                ),
        );

    if let Some(err) = shell.diary_ui.pin_error.as_deref() {
        card = card.child(
            div()
                .p(px(8.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.ring)
                .text_size(px(FS_XS))
                .text_color(p.foreground)
                .child(err.to_string()),
        );
    }

    div()
        .w_full()
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .child(card)
        .into_any_element()
}

fn render_diary_pin_controls(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut row = div().flex().flex_wrap().items_center().gap(px(6.));
    if shell.diary_ui.is_pin_configured {
        row = row
            .child(
                div()
                    .id("btn-diary-lock-now")
                    .h(px(28.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.diary_ui.is_unlocked = false;
                        this.diary_ui.pin_error = None;
                        inner_cx.notify();
                    }))
                    .child(svg_icon("icons/lock.svg", 13.0, p.foreground))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.foreground)
                            .child(strings.diary_lock_now_btn),
                    ),
            )
            .child(
                div()
                    .id("btn-diary-pin-setup-toggle")
                    .h(px(28.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .bg(p.muted)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.diary_ui.show_set_pin_form = !this.diary_ui.show_set_pin_form;
                        this.diary_ui.pin_error = None;
                        inner_cx.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.foreground)
                            .child(strings.diary_clear_pin_btn),
                    ),
            );
    } else {
        row = row.child(
            div()
                .id("btn-diary-pin-setup-toggle")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.diary_ui.show_set_pin_form = !this.diary_ui.show_set_pin_form;
                    this.diary_ui.pin_error = None;
                    inner_cx.notify();
                }))
                .child(svg_icon("icons/unlock.svg", 13.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.diary_set_pin_btn),
                ),
        );
    }
    row.into_any_element()
}

fn render_diary_timeline_panel(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut left = div()
        .id("diary-timeline-scroll")
        .w(px(250.))
        .h_full()
        .flex_shrink_0()
        .overflow_y_scroll()
        .pr(px(12.))
        .border_r_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(heading_text(strings.nav_diary, p))
                .child(
                    div()
                        .id("btn-diary-new")
                        .h(px(26.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .bg(p.primary)
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, c| this.create_new_diary_entry(c)))
                        .child(svg_icon("icons/plus.svg", 12.0, p.primary_fg))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.primary_fg)
                                .child(strings.diary_new_entry_btn),
                        ),
                ),
        );

    for (idx, entry) in shell.diary_ui.entries.iter().enumerate() {
        let eid = entry.id.clone();
        let sel = shell.diary_ui.active_entry_id.as_deref() == Some(eid.as_str());
        let date = local_ms_to_naive_date(entry.created_at);
        let solar = date.format("%d/%m/%Y").to_string();
        let lunar = format_lunar_badge(date);
        left = left.child(
            div()
                .id(SharedString::from(format!("diary-card-{idx}")))
                .p(px(10.))
                .rounded(px(8.))
                .bg(if sel { p.selected } else { p.card })
                .border_1()
                .border_color(if sel { p.ring } else { p.border })
                .flex()
                .flex_col()
                .gap(px(4.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, c| this.select_diary_entry(&eid, c)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.))
                        .child(svg_icon(mood_icon_for(&entry.emotion), 14.0, p.foreground))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(p.foreground)
                                .child(entry.title.clone()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(pill_chip(solar, p))
                        .child(pill_chip(lunar, p)),
                ),
        );
    }
    left.into_any_element()
}

fn render_diary_mood_weather_bar(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == notoplus_domain::models::LocaleMode::Vi;
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .children(
            MOOD_OPTIONS
                .iter()
                .enumerate()
                .map(|(i, (k, icon, lbl_vi, lbl_en))| {
                    let key = (*k).to_string();
                    let active = shell.diary_ui.selected_emotion == *k;
                    let lbl = if is_vi { *lbl_vi } else { *lbl_en };
                    div()
                        .id(SharedString::from(format!("mood-{i}")))
                        .h(px(26.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .bg(if active { p.primary } else { p.card })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.diary_ui.selected_emotion.clone_from(&key);
                            this.diary_editor.is_dirty = true;
                            this.schedule_local_auto_save(c);
                            c.notify();
                        }))
                        .child(svg_icon(
                            icon,
                            12.0,
                            if active { p.primary_fg } else { p.foreground },
                        ))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(if active { p.primary_fg } else { p.foreground })
                                .child(lbl),
                        )
                }),
        )
        .children(
            WEATHER_OPTIONS
                .iter()
                .enumerate()
                .map(|(i, (k, icon, lbl_vi, lbl_en))| {
                    let key = (*k).to_string();
                    let active = shell.diary_ui.selected_weather.as_deref() == Some(*k);
                    let lbl = if is_vi { *lbl_vi } else { *lbl_en };
                    div()
                        .id(SharedString::from(format!("weather-{i}")))
                        .h(px(26.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .bg(if active { p.selected } else { p.card })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, c| {
                            this.diary_ui.selected_weather = Some(key.clone());
                            this.diary_editor.is_dirty = true;
                            this.schedule_local_auto_save(c);
                            c.notify();
                        }))
                        .child(svg_icon(icon, 12.0, p.muted_fg))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(lbl),
                        )
                }),
        )
        .into_any_element()
}

fn render_diary_entry_toolbar(
    shell: &NotoShell,
    entry_id: &str,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let entry_id_del = entry_id.to_string();
    let is_confirming = shell.diary_ui.pending_delete_id.as_deref() == Some(entry_id);
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w(px(200.))
                .child(Input::new(&shell.diary_ui.title_input)),
        )
        .child(
            div()
                .w(px(170.))
                .child(Input::new(&shell.diary_ui.location_input)),
        )
        .child(
            div()
                .id("btn-diary-save")
                .h(px(32.))
                .px(px(12.))
                .rounded(px(6.))
                .bg(p.primary)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, c| this.save_active_diary_entry(c)))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.primary_fg)
                        .child(strings.detail_save_btn),
                ),
        );

    if is_confirming {
        row = row
            .child(
                div()
                    .id("btn-diary-del-confirm")
                    .h(px(32.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .bg(p.primary)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, c| {
                        this.delete_diary_entry_by_id(&entry_id_del, c);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.primary_fg)
                            .child(strings.diary_confirm_delete_btn),
                    ),
            )
            .child(
                div()
                    .id("btn-diary-del-cancel")
                    .h(px(32.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, c| {
                        this.diary_ui.pending_delete_id = None;
                        c.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(strings.common_cancel_btn),
                    ),
            );
    } else {
        row = row.child(
            div()
                .id("btn-diary-del")
                .size(px(32.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, c| {
                    this.diary_ui.pending_delete_id = Some(entry_id_del.clone());
                    c.notify();
                }))
                .child(svg_icon("icons/trash.svg", 14.0, p.muted_fg)),
        );
    }
    row.into_any_element()
}

pub(crate) fn render_diary_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    if (shell.diary_ui.is_pin_configured && !shell.diary_ui.is_unlocked)
        || shell.diary_ui.force_locked_preview
    {
        return render_diary_lock_screen(shell, strings, p, cx);
    }

    let left = render_diary_timeline_panel(shell, strings, p, cx);
    let mut right = div()
        .id("diary-editor-scroll")
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(pill_chip(
                    format!(
                        "{} • {}",
                        Local::now().format("%d/%m/%Y"),
                        format_lunar_badge(Local::now().date_naive())
                    ),
                    p,
                ))
                .child(render_diary_pin_controls(shell, strings, p, cx)),
        );

    if shell.diary_ui.show_set_pin_form {
        let mut pin_box = div()
            .p(px(10.))
            .rounded(px(8.))
            .bg(p.muted)
            .border_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(220.))
                            .child(Input::new(&shell.diary_ui.pin_input)),
                    )
                    .child(
                        div()
                            .id("btn-diary-pin-confirm")
                            .h(px(30.))
                            .px(px(12.))
                            .rounded(px(6.))
                            .bg(p.primary)
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .on_click(
                                cx.listener(|this, _, w, c| this.apply_diary_pin_change(w, c)),
                            )
                            .child(div().text_size(px(FS_XS)).text_color(p.primary_fg).child(
                                if shell.diary_ui.is_pin_configured {
                                    strings.diary_clear_pin_btn
                                } else {
                                    strings.diary_set_pin_btn
                                },
                            )),
                    ),
            );
        if let Some(err) = shell.diary_ui.pin_error.as_deref() {
            pin_box = pin_box.child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.foreground)
                    .child(err.to_string()),
            );
        }
        right = right.child(pin_box);
    }

    if let Some(entry) = shell.diary_ui.active_entry() {
        let vault_dir = shell.active_vault_path();
        right = right
            .child(render_diary_entry_toolbar(shell, &entry.id, strings, p, cx))
            .child(render_diary_mood_weather_bar(shell, p, cx))
            .child(render_block_editor_canvas(
                &shell.diary_editor,
                &vault_dir,
                shell.locale,
                p,
                cx,
            ));
    }

    div()
        .w_full()
        .h_full()
        .flex()
        .gap(px(14.))
        .child(left)
        .child(right)
        .into_any_element()
}
