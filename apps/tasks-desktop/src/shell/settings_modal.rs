use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::shell::ui_kit::{
    arke_danger_btn, arke_icon_btn, arke_primary_btn, arke_quiet_btn, arke_segment_item,
    arke_segmented_track, arke_standard_btn, arke_switch_visual, tauri_dialog_backdrop,
    tauri_dialog_card, tauri_dialog_footer, tauri_dialog_header, tinted_badge, with_tooltip,
};
use crate::shell::update_actions::{APP_VERSION, UpdateUiState};
use crate::shell::{NotoShell, SyncRunState, clamp_zoom_pct};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, accent_label, accent_spec};
use chrono::{Local, TimeZone};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, rgb,
};
use gpui_component::input::Input;
use gpui_component::slider::Slider;
use notoplus_auth::{LOCAL_PROFILE_SUB, PCloudAccountMeta, has_embedded_pcloud_client_id};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{
    AccentPreset, CloudSyncProvider, DarkShade, DateFormatMode, LocaleMode, NotificationSoundKind,
    ThemeMode, WindowMaterial,
};
use notoplus_platform::{launch_widget_app, open_folder_in_explorer};
use notoplus_sync::{GoogleTaskListMapping, GoogleTaskTargetType};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TasksSettingsTab {
    #[default]
    General,
    Appearance,
    Sync,
    Notifications,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SettingsSyncSubTab {
    #[default]
    Cloud,
    LocalFolder,
}

fn tab_label(tab: TasksSettingsTab, locale: LocaleMode) -> &'static str {
    match (tab, locale) {
        (TasksSettingsTab::General, LocaleMode::Vi) => "Chung",
        (TasksSettingsTab::General, LocaleMode::En) => "General",
        (TasksSettingsTab::Appearance, LocaleMode::Vi) => "Giao diện",
        (TasksSettingsTab::Appearance, LocaleMode::En) => "Appearance",
        (TasksSettingsTab::Sync, LocaleMode::Vi) => "Đồng bộ",
        (TasksSettingsTab::Sync, LocaleMode::En) => "Sync",
        (TasksSettingsTab::Notifications, LocaleMode::Vi) => "Thông báo",
        (TasksSettingsTab::Notifications, LocaleMode::En) => "Notifications",
    }
}

fn fmt_time(ms: Option<i64>, fallback: &str) -> String {
    ms.and_then(|v| Local.timestamp_millis_opt(v).single())
        .map_or_else(
            || fallback.to_string(),
            |dt| dt.format("%Y-%m-%d %H:%M").to_string(),
        )
}

fn tauri_section_card(
    title: &'static str,
    subtitle: &'static str,
    header_right: Option<AnyElement>,
    body: AnyElement,
    p: NotoPalette,
) -> AnyElement {
    let mut header = div()
        .w_full()
        .p(px(16.))
        .bg(p.muted)
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading_fg())
                        .child(title),
                )
                .when(!subtitle.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(FS_SM))
                            .text_color(p.muted_fg)
                            .child(subtitle),
                    )
                }),
        );
    if let Some(right) = header_right {
        header = header.child(right);
    }
    div()
        .w_full()
        .rounded(px(12.))
        .border_1()
        .border_color(p.border)
        .bg(p.paper_solid())
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(header)
        .child(body)
        .into_any_element()
}

fn settings_row(
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    trailing: AnyElement,
    p: NotoPalette,
) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .p(px(16.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(title),
                )
                .when(!subtitle.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(subtitle),
                    )
                }),
        )
        .child(trailing)
        .into_any_element()
}

fn render_toggle_row(
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    checked: bool,
    p: NotoPalette,
    on_toggle: impl Fn(&mut NotoShell, &mut gpui::Window, &mut Context<NotoShell>) + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .px(px(16.))
        .py(px(12.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(14.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.wash()))
        .on_click(cx.listener(move |this, _, window, inner_cx| on_toggle(this, window, inner_cx)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(title),
                )
                .when(!subtitle.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(subtitle),
                    )
                }),
        )
        .child(arke_switch_visual(checked, p))
        .into_any_element()
}

fn action_btn(
    id: &'static str,
    label: &'static str,
    is_primary: bool,
    is_destructive: bool,
    p: NotoPalette,
    on_click: impl Fn(&mut NotoShell, &mut gpui::Window, &mut Context<NotoShell>) + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let base = if is_primary {
        arke_primary_btn(id, p)
    } else if is_destructive {
        arke_danger_btn(id, p)
    } else {
        arke_standard_btn(id, false, p)
    };
    let fg = if is_primary {
        p.primary_fg
    } else if is_destructive {
        NotoPalette::destructive_fg()
    } else {
        p.foreground
    };
    base.on_click(cx.listener(move |this, _, win, inner_cx| on_click(this, win, inner_cx)))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .child(label),
        )
        .into_any_element()
}

fn render_accent_swatch(
    accent: AccentPreset,
    idx: usize,
    selected: bool,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let spec = accent_spec(accent);
    let label = accent_label(accent, locale);
    let dot_col: gpui::Hsla = rgb(spec.swatch).into();

    with_tooltip(
        div()
            .id(("arke-accent-swatch", idx))
            .size(px(30.))
            .rounded(px(999.))
            .p(px(3.))
            .border_2()
            .border_color(if selected {
                dot_col
            } else {
                gpui::transparent_black()
            })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| {
                if selected {
                    s
                } else {
                    s.border_color(p.line_strong())
                }
            })
            .on_click(cx.listener(move |this, _, window, inner_cx| {
                this.set_accent_color(accent, window, inner_cx);
            }))
            .child(
                div()
                    .size_full()
                    .rounded(px(999.))
                    .bg(dot_col)
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(selected, |el| {
                        el.child(svg_icon("icons/check.svg", 11.0, rgb(0x00FF_FFFF).into()))
                    }),
            ),
        label,
    )
    .into_any_element()
}

fn render_appearance_accent_row(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let mut row = div().flex().flex_wrap().items_center().gap(px(6.));
    for (idx, accent) in AccentPreset::ALL.into_iter().enumerate() {
        row = row.child(render_accent_swatch(
            accent,
            idx,
            shell.prefs.accent_color == accent,
            shell.locale,
            p,
            cx,
        ));
    }
    div()
        .p(px(16.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(if is_vi { "Màu nhấn" } else { "Accent Color" }),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(if is_vi {
                            "Áp dụng riêng cho nút chính, mục đang chọn và lịch — giữ nền luôn trung tính sạch sẽ"
                        } else {
                            "Highlights active items, buttons, and calendar while keeping surfaces purely neutral"
                        }),
                ),
        )
        .child(row)
        .into_any_element()
}

fn render_appearance_desktop_rows(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let material_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "mat-solid",
                None,
                if is_vi { "Nền đặc" } else { "Solid" },
                shell.prefs.window_material == WindowMaterial::Solid,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_window_material(WindowMaterial::Solid, win, inner_cx);
            })),
        )
        .child(
            arke_segment_item(
                "mat-mica",
                None,
                "Mica",
                shell.prefs.window_material == WindowMaterial::Mica,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_window_material(WindowMaterial::Mica, win, inner_cx);
            })),
        )
        .into_any_element();

    settings_row(
        "row-material",
        if is_vi {
            "Chất liệu cửa sổ"
        } else {
            "Window Material"
        },
        if is_vi {
            "Bề mặt Arke sắc nét hoặc Mica xuyên sáng Windows 11"
        } else {
            "Crisp solid Arke surfaces or Windows 11 Mica backdrop"
        },
        material_seg,
        p,
    )
}

fn render_appearance_theme_controls(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let mode = shell.prefs.theme_mode;
    let shade = shell.prefs.dark_shade;

    let mode_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "theme-mode-light",
                Some("icons/sun.svg"),
                if is_vi { "Sáng" } else { "Light" },
                mode == ThemeMode::Light,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_theme_mode(ThemeMode::Light, win, inner_cx);
            })),
        )
        .child(
            arke_segment_item(
                "theme-mode-dark",
                Some("icons/moon.svg"),
                if is_vi { "Tối" } else { "Dark" },
                mode == ThemeMode::Dark,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_theme_mode(ThemeMode::Dark, win, inner_cx);
            })),
        )
        .child(
            arke_segment_item(
                "theme-mode-sys",
                None,
                if is_vi { "Hệ thống" } else { "System" },
                mode == ThemeMode::System,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_theme_mode(ThemeMode::System, win, inner_cx);
            })),
        )
        .into_any_element();

    let shade_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "dark-shade-gray",
                None,
                if is_vi {
                    "Xám hiện đại"
                } else {
                    "Dark Gray"
                },
                shade == DarkShade::Gray,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_dark_shade(DarkShade::Gray, win, inner_cx);
            })),
        )
        .child(
            arke_segment_item(
                "dark-shade-obsidian",
                None,
                if is_vi { "Tối sâu" } else { "Obsidian" },
                shade == DarkShade::Dark,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_dark_shade(DarkShade::Dark, win, inner_cx);
            })),
        )
        .into_any_element();

    div()
        .flex()
        .flex_col()
        .child(settings_row(
            "row-theme-mode",
            if is_vi {
                "Chế độ nền"
            } else {
                "Theme Mode"
            },
            if is_vi {
                "Chọn nền Sáng tinh khiết, Tối hoặc tự động theo Windows"
            } else {
                "Choose airy Light paper, Dark, or follow Windows automatically"
            },
            mode_seg,
            p,
        ))
        .child(settings_row(
            "row-dark-shade",
            if is_vi {
                "Sắc độ nền tối"
            } else {
                "Dark Surface Shade"
            },
            if is_vi {
                "Xám hiện đại (thoáng dịu mắt) hoặc Tối sâu sắc nét kiểu Arke"
            } else {
                "Soft Graphite Dark Gray or crisp Obsidian Dark"
            },
            shade_seg,
            p,
        ))
        .into_any_element()
}

fn render_appearance_zoom_row(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let applied_pct = clamp_zoom_pct(shell.prefs.normalized_ui_zoom() * 100.0);
    let shown_pct = shell.ui_zoom_preview_pct.unwrap_or(applied_pct);
    let reset_tip = if is_vi {
        "Đặt lại mặc định (100%)"
    } else {
        "Reset to default (100%)"
    };

    let header = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.heading_fg())
                        .child(if is_vi {
                            "Thu phóng giao diện"
                        } else {
                            "Interface Zoom"
                        }),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(if is_vi {
                            "Điều chỉnh tỷ lệ toàn bộ ứng dụng từ 50% đến 200% (Ctrl + / - / 0)"
                        } else {
                            "Scale the entire interface from 50% to 200% (Ctrl + / - / 0)"
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .when(applied_pct != 100, |el| {
                    el.child(with_tooltip(
                        arke_icon_btn("zoom-reset-100", 26.0, false, p)
                            .on_click(cx.listener(|this, _, win, inner_cx| {
                                this.set_ui_zoom_pct(100, win, inner_cx);
                            }))
                            .child(svg_icon("icons/rotate-2.svg", 14.0, p.muted_fg)),
                        reset_tip,
                    ))
                })
                .child(
                    div()
                        .h(px(26.))
                        .min_w(px(54.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(p.primary_soft())
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(FS_XS))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.readable_accent)
                        .child(format!("{shown_pct}%")),
                ),
        );

    let slider_row = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            arke_icon_btn("zoom-step-down", 28.0, false, p)
                .on_click(cx.listener(|this, _, win, inner_cx| {
                    this.step_ui_zoom(-10, win, inner_cx);
                }))
                .child(svg_icon("icons/minus.svg", 14.0, p.body_fg())),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(Slider::new(&shell.ui_zoom_slider).horizontal()),
        )
        .child(
            arke_icon_btn("zoom-step-up", 28.0, false, p)
                .on_click(cx.listener(|this, _, win, inner_cx| {
                    this.step_ui_zoom(10, win, inner_cx);
                }))
                .child(svg_icon("icons/plus.svg", 14.0, p.body_fg())),
        );

    div()
        .w_full()
        .p(px(16.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(header)
        .child(slider_row)
        .into_any_element()
}

fn render_appearance_tab(
    shell: &NotoShell,
    _strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let lang_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "lang-vi",
                None,
                "Tiếng Việt",
                shell.locale == LocaleMode::Vi,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_locale(LocaleMode::Vi, win, inner_cx);
            })),
        )
        .child(
            arke_segment_item(
                "lang-en",
                None,
                "English",
                shell.locale == LocaleMode::En,
                p,
            )
            .on_click(cx.listener(|this, _, win, inner_cx| {
                this.set_locale(LocaleMode::En, win, inner_cx);
            })),
        )
        .into_any_element();

    let body = div()
        .flex()
        .flex_col()
        .child(render_appearance_theme_controls(shell, p, cx))
        .child(render_appearance_accent_row(shell, p, cx))
        .child(render_appearance_zoom_row(shell, p, cx))
        .child(render_appearance_desktop_rows(shell, p, cx))
        .child(settings_row(
            "row-language",
            if is_vi { "Ngôn ngữ" } else { "Language" },
            if is_vi {
                "Chọn ngôn ngữ hiển thị cho ứng dụng"
            } else {
                "Choose your preferred display language"
            },
            lang_seg,
            p,
        ))
        .into_any_element();

    tauri_section_card(
        tab_label(TasksSettingsTab::Appearance, shell.locale),
        if is_vi {
            "Tuỳ chỉnh bảng màu trung tính Arke, màu nhấn và ngôn ngữ."
        } else {
            "Customize neutral Arke surfaces, accent color, and language."
        },
        None,
        body,
        p,
    )
}

fn render_general_top_controls(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> (AnyElement, AnyElement, AnyElement) {
    let is_vi = shell.locale == LocaleMode::Vi;
    let vault_str = shell.active_vault_path().to_string_lossy().to_string();
    let vault_open = shell.active_vault_path();

    let df_seg = arke_segmented_track(p)
        .child(
            arke_segment_item(
                "df-mdy",
                None,
                "MM/DD/YYYY",
                shell.prefs.date_format == DateFormatMode::Mdy,
                p,
            )
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.prefs.date_format = DateFormatMode::Mdy;
                inner_cx.notify();
            })),
        )
        .child(
            arke_segment_item(
                "df-dmy",
                None,
                "DD/MM/YYYY",
                shell.prefs.date_format == DateFormatMode::Dmy,
                p,
            )
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.prefs.date_format = DateFormatMode::Dmy;
                inner_cx.notify();
            })),
        )
        .into_any_element();

    let data_dir_ctrl = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .max_w(px(240.))
                .truncate()
                .px(px(10.))
                .py(px(6.))
                .rounded(px(6.))
                .border_1()
                .border_color(p.border)
                .bg(p.muted)
                .text_size(px(FS_XS))
                .text_color(p.body_fg())
                .child(vault_str),
        )
        .child(action_btn(
            "tasks-pick-vault",
            if is_vi { "Đổi" } else { "Change" },
            false,
            false,
            p,
            |this, _, inner_cx| this.pick_custom_vault_dir(inner_cx),
            cx,
        ))
        .into_any_element();

    let support_btn = arke_standard_btn("tasks-report-bug", false, p)
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            let _ = open_folder_in_explorer(&vault_open);
            this.set_status_info(if is_vi {
                "Đã mở thư mục dữ liệu để lấy tệp nhật ký lỗi."
            } else {
                "Opened vault directory to inspect logs or report an issue."
            });
            inner_cx.notify();
        }))
        .child(svg_icon("icons/bug.svg", 15.0, p.body_fg()))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.foreground)
                .child(if is_vi { "Báo lỗi" } else { "Report a Bug" }),
        )
        .into_any_element();

    (data_dir_ctrl, df_seg, support_btn)
}

fn render_update_status_badge(
    state: &UpdateUiState,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    match state {
        UpdateUiState::Idle => div()
            .text_size(px(FS_XS))
            .text_color(p.muted_fg)
            .child(format!(
                "{} • v{APP_VERSION}",
                strings.setting_update_current_version
            ))
            .into_any_element(),
        UpdateUiState::Checking => tinted_badge(strings.setting_update_checking, p.primary, p),
        UpdateUiState::UpToDate => tinted_badge(strings.setting_update_up_to_date, p.success(), p),
        UpdateUiState::Available(rel) => tinted_badge(
            format!("{} • v{}", strings.setting_update_available, rel.version),
            p.primary,
            p,
        ),
        UpdateUiState::Downloading => {
            tinted_badge(strings.setting_update_downloading, p.warning(), p)
        }
        UpdateUiState::Restarting => {
            tinted_badge(strings.setting_update_restarting, p.success(), p)
        }
        UpdateUiState::Error(err) => div()
            .text_size(px(FS_XS))
            .text_color(p.destructive)
            .child(err.clone())
            .into_any_element(),
    }
}

fn render_update_notes_box(
    rel: &notoplus_sync::ReleaseInfo,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let preview = if rel.body.len() > 420 {
        let cut = rel
            .body
            .char_indices()
            .take_while(|(i, _)| *i < 420)
            .last()
            .map_or(rel.body.len(), |(i, c)| i + c.len_utf8());
        format!("{}…", &rel.body[..cut])
    } else {
        rel.body.clone()
    };
    div()
        .w_full()
        .p(px(16.))
        .bg(p.muted)
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.heading_fg())
                .child(format!(
                    "{} • {}",
                    strings.setting_update_notes_label, rel.asset_name
                )),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.body_fg())
                .child(preview),
        )
        .into_any_element()
}

fn render_updates_card(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let busy = matches!(
        shell.update_state,
        UpdateUiState::Checking | UpdateUiState::Downloading | UpdateUiState::Restarting
    );
    let version_badge = tinted_badge(format!("v{APP_VERSION}"), p.primary, p);

    let mut actions = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(action_btn(
            "tasks-check-update-btn",
            if matches!(shell.update_state, UpdateUiState::Checking) {
                strings.setting_update_checking
            } else {
                strings.setting_update_check_btn
            },
            false,
            busy,
            p,
            |this, _, inner_cx| this.check_for_updates(true, inner_cx),
            cx,
        ))
        .child(action_btn(
            "tasks-open-release-btn",
            strings.setting_update_open_release_btn,
            false,
            false,
            p,
            |this, _, inner_cx| this.open_update_release_page(inner_cx),
            cx,
        ));

    if let UpdateUiState::Available(rel) = &shell.update_state {
        let ver_btn = format!("{} (v{})", strings.setting_update_download_btn, rel.version);
        actions = actions.child(
            arke_primary_btn("tasks-install-update-btn", p)
                .on_click(cx.listener(|this, _, win, inner_cx| {
                    this.download_and_install_update(win, inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(ver_btn),
                ),
        );
    }

    let repo_input_box = div()
        .w(px(260.))
        .child(Input::new(&shell.update_repo_input));

    let mut body = div()
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .p(px(16.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(render_update_status_badge(&shell.update_state, strings, p))
                .child(actions),
        )
        .child(render_toggle_row(
            "tasks-toggle-auto-update",
            strings.setting_update_auto_check,
            strings.setting_update_auto_check_desc,
            shell.prefs.auto_check_updates,
            p,
            |this, _, inner_cx| {
                this.prefs.auto_check_updates = !this.prefs.auto_check_updates;
                inner_cx.notify();
            },
            cx,
        ))
        .child(settings_row(
            "row-update-repo",
            strings.setting_update_repo_label,
            strings.setting_update_repo_desc,
            repo_input_box.into_any_element(),
            p,
        ));

    if let UpdateUiState::Available(rel) = &shell.update_state
        && !rel.body.is_empty()
    {
        body = body.child(render_update_notes_box(rel, strings, p));
    }

    tauri_section_card(
        strings.setting_update_title,
        strings.setting_update_subtitle,
        Some(version_badge),
        body.into_any_element(),
        p,
    )
}

fn render_general_tab(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let (data_dir_ctrl, df_seg, support_btn) = render_general_top_controls(shell, p, cx);

    let body = div()
        .flex()
        .flex_col()
        .child(settings_row(
            "row-data-dir",
            strings.auth_vault_dir_label,
            if is_vi {
                "Nơi lưu trữ cục bộ tasks.json và tệp cấu hình"
            } else {
                "Local folder storing your tasks and configuration"
            },
            data_dir_ctrl,
            p,
        ))
        .child(settings_row(
            "row-date-fmt",
            if is_vi {
                "Định dạng ngày"
            } else {
                "Date Format"
            },
            if is_vi {
                "Hiển thị ngày trên Timeline và chi tiết công việc"
            } else {
                "How dates are formatted across Timeline and tasks"
            },
            df_seg,
            p,
        ))
        .child(render_toggle_row(
            "tasks-toggle-startup",
            strings.setting_run_on_startup,
            "",
            shell.desktop_startup_enabled,
            p,
            |this, _, inner_cx| this.toggle_startup(inner_cx),
            cx,
        ))
        .child(render_toggle_row(
            "tasks-toggle-tray",
            strings.setting_close_to_tray,
            "",
            shell.prefs.close_to_tray,
            p,
            |this, _, inner_cx| {
                this.prefs.close_to_tray = !this.prefs.close_to_tray;
                inner_cx.notify();
            },
            cx,
        ))
        .child(settings_row(
            "row-support",
            if is_vi {
                "Hỗ trợ & Phản hồi"
            } else {
                "Support & Feedback"
            },
            if is_vi {
                "Mở thư mục nhật ký cục bộ hoặc gửi phản hồi"
            } else {
                "Open local data directory or report an issue"
            },
            support_btn,
            p,
        ))
        .into_any_element();

    let general_card = tauri_section_card(
        tab_label(TasksSettingsTab::General, shell.locale),
        if is_vi {
            "Quản lý các tuỳ chọn chung của ứng dụng."
        } else {
            "Manage your general application preferences."
        },
        None,
        body,
        p,
    );

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(general_card)
        .child(render_updates_card(shell, strings, p, cx))
        .into_any_element()
}

fn render_pcloud_connected_body(
    meta: &PCloudAccountMeta,
    is_syncing: bool,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.body_fg())
                .child(format!("{} • {}", meta.email, meta.api_hostname)),
        )
        .child(
            div()
                .flex()
                .gap(px(8.))
                .child(action_btn(
                    "tasks-pcloud-sync-now",
                    if is_syncing {
                        strings.action_syncing
                    } else {
                        strings.action_sync_now
                    },
                    true,
                    false,
                    p,
                    |this, _, inner_cx| this.trigger_manual_sync(inner_cx),
                    cx,
                ))
                .child(action_btn(
                    "tasks-pcloud-disconnect",
                    strings.pcloud_disconnect_btn,
                    false,
                    true,
                    p,
                    |this, _, inner_cx| this.disconnect_pcloud_account(inner_cx),
                    cx,
                )),
        )
        .into_any_element()
}

fn render_pcloud_disconnected_body(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let show_client_id_input = !has_embedded_pcloud_client_id();
    let mut panel = div().p(px(16.)).flex().flex_col().gap(px(10.)).child(
        div()
            .text_size(px(FS_SM))
            .text_color(p.muted_fg)
            .child(strings.pcloud_subtitle),
    );
    if show_client_id_input {
        panel = panel.child(Input::new(&shell.pcloud_client_id_input));
    }
    panel
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(action_btn(
                    "tasks-pcloud-connect-btn",
                    if shell.pcloud_connecting {
                        strings.pcloud_waiting_browser
                    } else {
                        strings.pcloud_connect_btn
                    },
                    true,
                    false,
                    p,
                    |this, _, inner_cx| this.start_pcloud_connect(inner_cx),
                    cx,
                ))
                .children(shell.pcloud_connecting.then(|| {
                    action_btn(
                        "tasks-pcloud-cancel-btn",
                        strings.pcloud_cancel_btn,
                        false,
                        false,
                        p,
                        |this, _, inner_cx| this.cancel_pcloud_connect(inner_cx),
                        cx,
                    )
                })),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(strings.pcloud_redirect_uri_hint),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&shell.pcloud_callback_input)),
                )
                .child(action_btn(
                    "tasks-pcloud-paste-connect",
                    strings.pcloud_paste_connect_btn,
                    false,
                    false,
                    p,
                    |this, window, inner_cx| {
                        this.connect_pcloud_from_pasted_url(window, inner_cx);
                    },
                    cx,
                )),
        )
        .into_any_element()
}

fn render_gtasks_mapping_row(
    shell: &NotoShell,
    m: &GoogleTaskListMapping,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let lid_tog = m.google_task_list_id.clone();
    let lid_cyc = m.google_task_list_id.clone();
    let lid_auto = m.google_task_list_id.clone();
    let target_lbl = if m.target_type == GoogleTaskTargetType::Inbox {
        strings.sync_target_inbox.to_string()
    } else {
        m.project_id
            .as_deref()
            .and_then(|pid| shell.snapshot.projects.iter().find(|pr| pr.id == pid))
            .map_or_else(
                || strings.sync_target_inbox.to_string(),
                |pr| pr.name.clone(),
            )
    };
    div()
        .px(px(16.))
        .py(px(10.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .id(SharedString::from(format!("gt-en-{lid_tog}")))
                .flex()
                .items_center()
                .gap(px(10.))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.toggle_google_list_mapping(&lid_tog, inner_cx);
                }))
                .child(arke_switch_visual(m.is_enabled, p))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(m.google_task_list_title.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(6.))
                .child(
                    arke_standard_btn(SharedString::from(format!("gt-tgt-{lid_cyc}")), false, p)
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.cycle_google_list_target(&lid_cyc, inner_cx);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(target_lbl),
                        ),
                )
                .child(
                    arke_standard_btn(SharedString::from(format!("gt-auto-{lid_auto}")), false, p)
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.auto_create_project_for_google_list(&lid_auto, inner_cx);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.primary)
                                .child("+ Project"),
                        ),
                ),
        )
        .into_any_element()
}

fn render_cloud_provider_card(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let provider = shell.prefs.cloud_sync_provider;
    let switcher = arke_segmented_track(p)
        .w_full()
        .h(px(36.))
        .p(px(3.))
        .child(
            arke_segment_item(
                "sync-provider-gdrive",
                Some("icons/cloud.svg"),
                "Google Drive",
                provider == CloudSyncProvider::GoogleDrive,
                p,
            )
            .flex_1()
            .h(px(30.))
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.set_cloud_sync_provider(CloudSyncProvider::GoogleDrive, inner_cx);
            })),
        )
        .child(
            arke_segment_item(
                "sync-provider-pcloud",
                Some("icons/cloud.svg"),
                "pCloud",
                provider == CloudSyncProvider::PCloud,
                p,
            )
            .flex_1()
            .h(px(30.))
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.set_cloud_sync_provider(CloudSyncProvider::PCloud, inner_cx);
            })),
        );

    let mut body = div()
        .flex()
        .flex_col()
        .child(
            div()
                .p(px(16.))
                .border_b_1()
                .border_color(p.border)
                .child(switcher),
        )
        .child(render_toggle_row(
            "tasks-toggle-autosync",
            strings.sync_auto_toggle,
            "",
            shell.prefs.auto_sync_enabled,
            p,
            |this, _, inner_cx| {
                this.prefs.auto_sync_enabled = !this.prefs.auto_sync_enabled;
                inner_cx.notify();
            },
            cx,
        ));

    if let Some(rep) = shell.last_sync_report.as_ref() {
        body = body.child(
            div()
                .px(px(16.))
                .py(px(12.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.body_fg())
                        .child(format!(
                            "{}: {} • {}: {} • GTasks: +{}/^{}",
                            strings.sync_report_drive_pulled,
                            rep.pulled_tasks,
                            strings.sync_report_drive_pushed,
                            rep.pushed_tasks,
                            rep.google_tasks_pulled,
                            rep.google_tasks_pushed
                        )),
                )
                .child(pill_chip(
                    fmt_time(Some(rep.synced_at_ms), strings.sync_never_synced),
                    p,
                )),
        );
    }

    tauri_section_card(
        if is_vi {
            "Chế độ lưu trữ đám mây"
        } else {
            "Cloud Storage Mode"
        },
        if is_vi {
            "Chọn nơi lưu file nototasks_data.json trên tài khoản riêng của bạn"
        } else {
            "Choose where nototasks_data.json is stored in your own account"
        },
        Some(pill_chip("nototasks_data.json", p)),
        body.into_any_element(),
        p,
    )
}

fn render_sync_gdrive_card(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let signed_in = shell
        .active_account
        .as_ref()
        .is_some_and(|a| a.google_sub != LOCAL_PROFILE_SUB);
    let badge = if signed_in {
        tinted_badge(
            shell
                .active_account
                .as_ref()
                .map_or("", |a| a.email.as_str())
                .to_string(),
            p.success(),
            p,
        )
    } else {
        pill_chip(strings.pcloud_disconnected_badge, p)
    };

    let body = if signed_in {
        div()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.body_fg())
                    .child(if is_vi {
                        "Đang đồng bộ trực tiếp file nototasks_data.json trên Google Drive của bạn."
                    } else {
                        "Syncing nototasks_data.json directly to your own Google Drive."
                    }),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(action_btn(
                        "tasks-gdrive-sync-now",
                        if shell.sync_state == SyncRunState::Syncing {
                            strings.action_syncing
                        } else {
                            strings.action_sync_now
                        },
                        true,
                        false,
                        p,
                        |this, _, inner_cx| this.trigger_manual_sync(inner_cx),
                        cx,
                    ))
                    .child(action_btn(
                        "tasks-gdrive-signout",
                        strings.auth_sign_out,
                        false,
                        true,
                        p,
                        |this, _, inner_cx| this.sign_out_google_tasks(inner_cx),
                        cx,
                    )),
            )
            .into_any_element()
    } else {
        let missing_client = shell.client_config.is_none();
        div()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(if missing_client {
                        p.warning()
                    } else {
                        p.muted_fg
                    })
                    .child(if missing_client {
                        strings.auth_missing_client_id
                    } else if is_vi {
                        "Đăng nhập tài khoản Google của bạn (chỉ xin quyền file do app tạo, không đọc các tệp khác)."
                    } else {
                        "Sign in to your own Google account (app-created file scope only)."
                    }),
            )
            .when(!missing_client, |el| {
                el.child(action_btn(
                    "tasks-gdrive-signin",
                    if shell.google_connecting {
                        strings.auth_waiting_browser
                    } else {
                        strings.action_sign_in_google
                    },
                    true,
                    false,
                    p,
                    |this, _, inner_cx| this.start_google_tasks_sign_in(inner_cx),
                    cx,
                ))
            })
            .into_any_element()
    };

    tauri_section_card("Google Drive", "", Some(badge), body, p)
}

fn render_sync_pcloud_card(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let badge = if let Some(meta) = shell.pcloud_meta.as_ref() {
        let reg = if meta.location_id == 2 {
            strings.pcloud_region_eu
        } else {
            strings.pcloud_region_us
        };
        tinted_badge(reg, p.success(), p)
    } else {
        pill_chip(strings.pcloud_disconnected_badge, p)
    };
    let inner = if let Some(meta) = shell.pcloud_meta.as_ref() {
        render_pcloud_connected_body(
            meta,
            shell.sync_state == SyncRunState::Syncing,
            strings,
            p,
            cx,
        )
    } else {
        render_pcloud_disconnected_body(shell, strings, p, cx)
    };
    tauri_section_card(strings.tasks_pcloud_section, "", Some(badge), inner, p)
}

fn render_gtasks_connected_body(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let show_signout = shell.prefs.cloud_sync_provider == CloudSyncProvider::PCloud;
    let mut body = div().flex().flex_col().child(render_toggle_row(
        "tasks-gtasks-toggle",
        if is_vi {
            "Bật đồng bộ 2 chiều Google Tasks"
        } else {
            "Enable 2-way Google Tasks Sync"
        },
        if is_vi {
            "Hoạt động độc lập dù bạn lưu dữ liệu chính trên Google Drive hay pCloud"
        } else {
            "Runs independently regardless of whether primary storage is Google Drive or pCloud"
        },
        shell.google_tasks_config.is_enabled,
        p,
        |this, _, inner_cx| this.toggle_google_tasks_enabled(inner_cx),
        cx,
    ));
    if shell.google_tasks_config.is_enabled {
        body = body.child(
            div()
                .p(px(16.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(action_btn(
                    "tasks-gtasks-refresh",
                    strings.sync_refresh_lists,
                    false,
                    false,
                    p,
                    |this, _, inner_cx| this.refresh_google_task_lists(inner_cx),
                    cx,
                ))
                .child(action_btn(
                    "tasks-gtasks-force",
                    strings.sync_force_full_gtasks,
                    false,
                    false,
                    p,
                    |this, _, inner_cx| this.trigger_force_full_google_tasks_sync(inner_cx),
                    cx,
                ))
                .when(show_signout, |el| {
                    el.child(action_btn(
                        "tasks-google-signout",
                        strings.auth_sign_out,
                        false,
                        true,
                        p,
                        |this, _, inner_cx| this.sign_out_google_tasks(inner_cx),
                        cx,
                    ))
                }),
        );
        for m in &shell.google_tasks_config.mappings {
            body = body.child(render_gtasks_mapping_row(shell, m, strings, p, cx));
        }
    } else if show_signout {
        body = body.child(div().p(px(16.)).child(action_btn(
            "tasks-google-signout",
            strings.auth_sign_out,
            false,
            true,
            p,
            |this, _, inner_cx| this.sign_out_google_tasks(inner_cx),
            cx,
        )));
    }
    body.into_any_element()
}

fn render_sync_gtasks_card(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let signed_in = shell
        .active_account
        .as_ref()
        .is_some_and(|a| a.google_sub != LOCAL_PROFILE_SUB);
    let badge = if signed_in {
        tinted_badge(
            shell
                .active_account
                .as_ref()
                .map_or("", |a| a.email.as_str())
                .to_string(),
            p.info(),
            p,
        )
    } else {
        pill_chip(strings.pcloud_disconnected_badge, p)
    };

    let body = if signed_in {
        render_gtasks_connected_body(shell, strings, p, cx)
    } else {
        let missing_client = shell.client_config.is_none();
        div()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(if missing_client {
                        p.warning()
                    } else {
                        p.muted_fg
                    })
                    .child(if missing_client {
                        strings.auth_missing_client_id
                    } else if is_vi {
                        "Cầu nối API độc lập đồng bộ công việc với Google Tasks / Google Calendar trên tài khoản của bạn."
                    } else {
                        "Optional API bridge to sync tasks with Google Tasks / Google Calendar on your own account."
                    }),
            )
            .when(!missing_client, |el| {
                el.child(action_btn(
                    "tasks-google-signin",
                    if shell.google_connecting {
                        strings.auth_waiting_browser
                    } else {
                        strings.action_sign_in_google
                    },
                    true,
                    false,
                    p,
                    |this, _, inner_cx| this.start_google_tasks_sign_in(inner_cx),
                    cx,
                ))
            })
            .into_any_element()
    };

    tauri_section_card(strings.tasks_gtasks_section, "", Some(badge), body, p)
}

fn render_sync_local_subtab(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let vault_str = shell.active_vault_path().to_string_lossy().to_string();
    let vault_open = shell.active_vault_path();
    let is_vi = shell.locale == LocaleMode::Vi;

    let body = div()
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(36.))
                        .rounded(px(999.))
                        .bg(p.muted)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon("icons/folder.svg", 18.0, p.primary)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .text_color(p.body_fg())
                        .child(vault_str),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(action_btn(
                    "sync-pick-vault",
                    strings.auth_choose_vault,
                    false,
                    false,
                    p,
                    |this, _, inner_cx| this.pick_custom_vault_dir(inner_cx),
                    cx,
                ))
                .child(action_btn(
                    "sync-open-vault",
                    strings.vault_open_explorer,
                    false,
                    false,
                    p,
                    move |_, _, _| {
                        let _ = open_folder_in_explorer(&vault_open);
                    },
                    cx,
                ))
                .child(action_btn(
                    "sync-launch-widget",
                    strings.action_open_widget,
                    true,
                    false,
                    p,
                    |_, _, _| {
                        let _ = launch_widget_app();
                    },
                    cx,
                )),
        )
        .into_any_element();

    tauri_section_card(
        if is_vi {
            "Thư mục cục bộ"
        } else {
            "Folder Sync"
        },
        if is_vi {
            "Đồng bộ trực tiếp qua thư mục vault cục bộ trên máy"
        } else {
            "Store and sync your tasks directly in a local folder"
        },
        None,
        body,
        p,
    )
}

fn render_sync_tab(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let cur = shell.settings_sync_subtab;
    let subtabs = arke_segmented_track(p)
        .w_full()
        .h(px(38.))
        .p(px(3.))
        .child(
            arke_segment_item(
                "sync-st-cloud",
                Some("icons/cloud.svg"),
                if is_vi {
                    "Đám mây & Google Tasks"
                } else {
                    "Cloud & Google Tasks"
                },
                cur == SettingsSyncSubTab::Cloud,
                p,
            )
            .flex_1()
            .h(px(32.))
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.settings_sync_subtab = SettingsSyncSubTab::Cloud;
                inner_cx.notify();
            })),
        )
        .child(
            arke_segment_item(
                "sync-st-local",
                Some("icons/folder.svg"),
                if is_vi {
                    "Thư mục cục bộ"
                } else {
                    "Local Folder"
                },
                cur == SettingsSyncSubTab::LocalFolder,
                p,
            )
            .flex_1()
            .h(px(32.))
            .on_click(cx.listener(|this, _, _, inner_cx| {
                this.settings_sync_subtab = SettingsSyncSubTab::LocalFolder;
                inner_cx.notify();
            })),
        );

    let panel = match cur {
        SettingsSyncSubTab::Cloud => {
            let storage_card = match shell.prefs.cloud_sync_provider {
                CloudSyncProvider::GoogleDrive => render_sync_gdrive_card(shell, strings, p, cx),
                CloudSyncProvider::PCloud => render_sync_pcloud_card(shell, strings, p, cx),
            };
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(render_cloud_provider_card(shell, strings, p, cx))
                .child(storage_card)
                .child(render_sync_gtasks_card(shell, strings, p, cx))
                .into_any_element()
        }
        SettingsSyncSubTab::LocalFolder => render_sync_local_subtab(shell, strings, p, cx),
    };

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(subtabs)
        .child(panel)
        .into_any_element()
}

fn notif_section_label(label: &'static str, p: NotoPalette) -> AnyElement {
    div()
        .px(px(16.))
        .pt(px(12.))
        .pb(px(6.))
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.muted_fg)
        .child(label)
        .into_any_element()
}

fn render_dnd_time_row(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let n = &shell.prefs.notifications;
    let dnd_on = n.dnd_enabled;
    let is_vi = shell.locale == LocaleMode::Vi;

    let mut from_pills = div().flex().items_center().gap(px(4.));
    for (idx, hhmm) in ["21:00", "22:00", "23:00", "00:00"].into_iter().enumerate() {
        let active = n.dnd_start == hhmm;
        let val = hhmm.to_string();
        let mut pill = arke_standard_btn(SharedString::from(format!("dnd-from-{idx}")), active, p)
            .h(px(28.))
            .px(px(8.))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(if active { p.primary } else { p.body_fg() })
                    .child(hhmm),
            );
        if dnd_on {
            pill = pill.on_click(cx.listener(move |this, _, _, inner_cx| {
                if this.prefs.notifications.dnd_enabled {
                    this.prefs.notifications.dnd_start.clone_from(&val);
                    inner_cx.notify();
                }
            }));
        } else {
            pill = pill.cursor_default();
        }
        from_pills = from_pills.child(pill);
    }

    let mut to_pills = div().flex().items_center().gap(px(4.));
    for (idx, hhmm) in ["06:00", "07:00", "08:00", "09:00"].into_iter().enumerate() {
        let active = n.dnd_end == hhmm;
        let val = hhmm.to_string();
        let mut pill = arke_standard_btn(SharedString::from(format!("dnd-to-{idx}")), active, p)
            .h(px(28.))
            .px(px(8.))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(if active { p.primary } else { p.body_fg() })
                    .child(hhmm),
            );
        if dnd_on {
            pill = pill.on_click(cx.listener(move |this, _, _, inner_cx| {
                if this.prefs.notifications.dnd_enabled {
                    this.prefs.notifications.dnd_end.clone_from(&val);
                    inner_cx.notify();
                }
            }));
        } else {
            pill = pill.cursor_default();
        }
        to_pills = to_pills.child(pill);
    }

    let mut window_row = div()
        .px(px(16.))
        .pb(px(14.))
        .pt(px(8.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(if is_vi { "Từ" } else { "From" }),
        )
        .child(from_pills)
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(if is_vi { "đến" } else { "to" }),
        )
        .child(to_pills);
    if !dnd_on {
        window_row = window_row.opacity(0.45);
    }

    div()
        .flex()
        .flex_col()
        .child(render_toggle_row(
            "tasks-noti-dnd",
            strings.notif_setting_dnd,
            strings.notif_setting_dnd_window,
            dnd_on,
            p,
            |this, _, inner_cx| {
                this.prefs.notifications.dnd_enabled = !this.prefs.notifications.dnd_enabled;
                inner_cx.notify();
            },
            cx,
        ))
        .child(window_row)
        .into_any_element()
}

fn render_notifications_sound_ctrl(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let n = &shell.prefs.notifications;
    let sounds = [
        (
            "snd-chime",
            strings.notif_sound_chime,
            NotificationSoundKind::Chime,
        ),
        (
            "snd-pop",
            strings.notif_sound_pop,
            NotificationSoundKind::Pop,
        ),
        (
            "snd-subtle",
            strings.notif_sound_subtle,
            NotificationSoundKind::Subtle,
        ),
    ];
    let mut sound_seg = arke_segmented_track(p);
    for (id, label, kind) in sounds {
        sound_seg = sound_seg.child(
            arke_segment_item(id, None, label, n.sound_kind == kind, p).on_click(cx.listener(
                move |this, _, _, inner_cx| {
                    this.prefs.notifications.sound_kind = kind;
                    inner_cx.notify();
                },
            )),
        );
    }
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .when(!n.sound_enabled, |d| d.opacity(0.45))
                .child(sound_seg),
        )
        .child(
            div()
                .id("tasks-noti-sound-sw")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.prefs.notifications.sound_enabled =
                        !this.prefs.notifications.sound_enabled;
                    inner_cx.notify();
                }))
                .child(arke_switch_visual(n.sound_enabled, p)),
        )
        .into_any_element()
}

fn render_notifications_events_section(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let n = &shell.prefs.notifications;
    let is_vi = shell.locale == LocaleMode::Vi;
    div()
        .flex()
        .flex_col()
        .child(notif_section_label(
            if is_vi { "SỰ KIỆN" } else { "EVENTS" },
            p,
        ))
        .child(render_toggle_row(
            "tasks-noti-reminders",
            strings.notif_setting_task_reminders,
            "",
            n.task_reminders,
            p,
            |this, _, inner_cx| {
                this.prefs.notifications.task_reminders = !this.prefs.notifications.task_reminders;
                inner_cx.notify();
            },
            cx,
        ))
        .child(render_toggle_row(
            "tasks-noti-digest",
            strings.notif_setting_daily_digest,
            "",
            n.daily_digest,
            p,
            |this, _, inner_cx| {
                this.prefs.notifications.daily_digest = !this.prefs.notifications.daily_digest;
                inner_cx.notify();
            },
            cx,
        ))
        .child(render_toggle_row(
            "tasks-noti-sync",
            strings.notif_setting_sync_alerts,
            "",
            n.sync_alerts,
            p,
            |this, _, inner_cx| {
                this.prefs.notifications.sync_alerts = !this.prefs.notifications.sync_alerts;
                inner_cx.notify();
            },
            cx,
        ))
        .into_any_element()
}

fn render_notifications_tab(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let n = &shell.prefs.notifications;
    let is_vi = shell.locale == LocaleMode::Vi;
    let sound_ctrl = render_notifications_sound_ctrl(shell, strings, p, cx);
    let test_btn = action_btn(
        "tasks-test-toast-btn",
        strings.detail_toast_test_btn,
        false,
        false,
        p,
        |this, _, inner_cx| this.send_test_notification(inner_cx),
        cx,
    );

    let body = div()
        .flex()
        .flex_col()
        .child(notif_section_label(
            if is_vi {
                "KÊNH THÔNG BÁO"
            } else {
                "DELIVERY CHANNELS"
            },
            p,
        ))
        .child(render_toggle_row(
            "tasks-noti-bg-daemon",
            strings.notif_setting_background_daemon,
            strings.notif_setting_background_daemon_desc,
            n.background_daemon_enabled,
            p,
            |this, _, inner_cx| {
                this.toggle_background_reminder_daemon(inner_cx);
            },
            cx,
        ))
        .child(render_toggle_row(
            "tasks-noti-push",
            strings.notif_setting_desktop_push,
            "",
            n.desktop_push,
            p,
            |this, _, inner_cx| {
                this.prefs.notifications.desktop_push = !this.prefs.notifications.desktop_push;
                inner_cx.notify();
            },
            cx,
        ))
        .child(render_toggle_row(
            "tasks-noti-inapp",
            strings.notif_setting_in_app,
            "",
            n.in_app_badges,
            p,
            |this, _, inner_cx| {
                this.prefs.notifications.in_app_badges = !this.prefs.notifications.in_app_badges;
                inner_cx.notify();
            },
            cx,
        ))
        .child(settings_row(
            "row-notif-sound",
            strings.notif_setting_sound,
            "",
            sound_ctrl,
            p,
        ))
        .child(render_notifications_events_section(shell, strings, p, cx))
        .child(notif_section_label(
            if is_vi {
                "KHÔNG LÀM PHIỀN"
            } else {
                "DO NOT DISTURB"
            },
            p,
        ))
        .child(render_dnd_time_row(shell, strings, p, cx))
        .into_any_element();

    tauri_section_card(
        tab_label(TasksSettingsTab::Notifications, shell.locale),
        if is_vi {
            "Cấu hình kênh gửi, loại sự kiện và lịch không làm phiền."
        } else {
            "Configure how and when you receive alerts."
        },
        Some(test_btn),
        body,
        p,
    )
}

fn render_category_rail(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let tabs = [
        ("tset-gen", "icons/settings.svg", TasksSettingsTab::General),
        (
            "tset-app",
            "icons/palette.svg",
            TasksSettingsTab::Appearance,
        ),
        ("tset-sync", "icons/cloud.svg", TasksSettingsTab::Sync),
        (
            "tset-noti",
            "icons/bell.svg",
            TasksSettingsTab::Notifications,
        ),
    ];

    let mut rail = div()
        .w(px(192.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(6.));

    for (id, icon, tab) in tabs {
        let active = shell.settings_tab == tab;
        rail = rail.child(
            div()
                .id(id)
                .w_full()
                .h(px(36.))
                .px(px(12.))
                .rounded(px(8.))
                .bg(if active {
                    p.wash_strong()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .gap(px(10.))
                .cursor_pointer()
                .hover(move |s| if active { s } else { s.bg(p.wash()) })
                .active(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.settings_tab = tab;
                    inner_cx.notify();
                }))
                .child(svg_icon(
                    icon,
                    16.0,
                    if active { p.heading_fg() } else { p.body_fg() },
                ))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(if active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if active { p.heading_fg() } else { p.body_fg() })
                        .child(tab_label(tab, shell.locale)),
                ),
        );
    }

    rail.into_any_element()
}

/// Exact Tauri `SettingsModal`: centered `896px` Dialog with `192px` vertical tabs,
/// bordered section cards, top-right `×`, and full-bleed `Reset / Cancel / Save` footer.
pub(crate) fn render_settings_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.settings_modal_open {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let body = match shell.settings_tab {
        TasksSettingsTab::General => render_general_tab(shell, strings, p, cx),
        TasksSettingsTab::Appearance => render_appearance_tab(shell, strings, p, cx),
        TasksSettingsTab::Sync => render_sync_tab(shell, strings, p, cx),
        TasksSettingsTab::Notifications => render_notifications_tab(shell, strings, p, cx),
    };

    let close_btn = arke_icon_btn("tasks-settings-x", 32.0, false, p)
        .on_click(cx.listener(|this, _, win, inner_cx| {
            this.cancel_settings_modal(win, inner_cx);
        }))
        .child(svg_icon("icons/x.svg", 16.0, p.muted_fg))
        .into_any_element();

    let header = tauri_dialog_header(
        strings.sidebar_settings_label,
        Some(SharedString::from(if is_vi {
            "Quản lý tuỳ chọn và cấu hình ứng dụng"
        } else {
            "Manage your app preferences and configurations"
        })),
        None,
        Some(close_btn),
        p,
    );

    let reset_btn = arke_quiet_btn("tasks-settings-reset", false, p)
        .on_click(cx.listener(|this, _, win, inner_cx| {
            this.reset_settings_to_defaults(win, inner_cx);
        }))
        .child(svg_icon("icons/rotate-2.svg", 16.0, p.body_fg()))
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.body_fg())
                .child(if is_vi {
                    "Khôi phục mặc định"
                } else {
                    "Reset to defaults"
                }),
        )
        .into_any_element();

    let footer_right = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_standard_btn("tasks-settings-cancel", false, p)
                .on_click(cx.listener(|this, _, win, inner_cx| {
                    this.cancel_settings_modal(win, inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.common_cancel_btn),
                ),
        )
        .child(
            arke_primary_btn("tasks-settings-save", p)
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.save_settings_modal(inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(if is_vi {
                            "Lưu cài đặt"
                        } else {
                            "Save preferences"
                        }),
                ),
        )
        .into_any_element();

    let modal_w = (shell.viewport_width - 32.0).clamp(440.0, 896.0);
    let modal_h = (shell.viewport_height - 64.0).clamp(280.0, 660.0);
    let dialog = tauri_dialog_card("tasks-settings-dialog", modal_w, p)
        .h(px(modal_h))
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .px(px(16.))
                .pb(px(16.))
                .flex()
                .gap(px(24.))
                .overflow_hidden()
                .child(render_category_rail(shell, p, cx))
                .child(
                    div()
                        .id("tasks-settings-body-scroll")
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .overflow_y_scroll()
                        .pr(px(4.))
                        .child(body),
                ),
        )
        .child(tauri_dialog_footer(Some(reset_btn), footer_right, p));

    Some(
        tauri_dialog_backdrop("tasks-settings-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, win, inner_cx| {
                    this.cancel_settings_modal(win, inner_cx);
                }),
            )
            .child(dialog)
            .into_any_element(),
    )
}
