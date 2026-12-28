//! Self-managed Account & Sign-in Popover + Merge-vs-Separate Cloud Onboarding Modal.
//! Lets users pick Local (offline), Google (Drive & Tasks), or pCloud right from Sign-in
//! with strict per-account vault isolation, optional shared-PC cache wipe on sign-out,
//! and explicit Merge-vs-Separate choice when upgrading from Local to Cloud.

use crate::actions::Action;
use crate::copy::copy_for;
use crate::state::{AppState, SettingsCategory};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::{
    ButtonTone, badge_chip, draw_card_14, draw_popover_surface, icon_button, pill_button,
};
use notoplus_domain::models::{CloudSyncProvider, LocaleMode};

struct CloudCardSpec<'a> {
    key: &'a str,
    provider: CloudSyncProvider,
    title: &'a str,
    subtitle: String,
    icon_tint: Color,
    is_connected: bool,
    is_primary: bool,
    sign_in_label: &'a str,
    sign_in_tone: ButtonTone,
    sign_in_action: Action,
    sign_out_action: Action,
}

pub(crate) fn render_account_popover(ui: &mut Ui<'_, Action>, state: &AppState) {
    if !state.account_popover_open {
        return;
    }
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let copy = copy_for(state.prefs.locale);
    ui.set_layer(2);

    ui.click_spot(
        widget_id("account-scrim"),
        ui.viewport,
        Action::CloseOverlays,
        CursorKind::Arrow,
        None,
    );

    let extra_wipe_h: f32 = if state.pending_wipe_confirm.is_some() {
        80.0
    } else {
        0.0
    };
    let pop_w = (ui.viewport.w - 86.0).clamp(310.0, 404.0);
    let pop_h = (434.0_f32 + extra_wipe_h).min((ui.viewport.h - 24.0).max(320.0));
    let pop = Rect::new(70.0, ui.viewport.bottom() - pop_h - 12.0, pop_w, pop_h)
        .clamp_to(ui.viewport, 12.0);
    draw_popover_surface(ui, pop);

    let mut inner = pop.inset(14.0, 12.0);
    let mut hdr = inner.cut_top(28.0);
    icon_button(
        ui,
        widget_id("acct-pop-close"),
        hdr.cut_right(26.0).center(26.0, 26.0),
        icons::CLOSE,
        11.0,
        false,
        copy.cancel,
        Action::CloseOverlays,
    );
    ui.out.draw.text(
        hdr,
        if is_vi {
            "Đăng nhập & Tài khoản"
        } else {
            "Sign in & Account"
        },
        TextStyle::new(14.5, FontWeight::SemiBold, p.text),
    );
    let _ = inner.cut_top(6.0);

    let priv_r = inner.cut_top(28.0);
    ui.out.draw.fill_rect(priv_r, 8.0, p.accent_soft);
    let mut pi = priv_r.inset(8.0, 0.0);
    ui.out
        .draw
        .icon(pi.cut_left(16.0), icons::SHIELD, 12.0, p.accent);
    let _ = pi.cut_left(6.0);
    ui.out.draw.text(
        pi,
        if is_vi {
            "Kho dữ liệu cô lập theo từng tài khoản · Không lưu máy chủ"
        } else {
            "Isolated vault per account · Local-first, zero app servers"
        },
        TextStyle::new(11.0, FontWeight::Medium, p.accent),
    );
    let _ = inner.cut_top(10.0);

    if let Some(wipe_prov) = state.pending_wipe_confirm {
        render_wipe_confirm_bar(ui, state, wipe_prov, inner.cut_top(72.0));
        let _ = inner.cut_top(8.0);
    }

    render_cloud_account_cards(ui, state, &mut inner);
    render_local_account_card(ui, state, inner.cut_top(90.0));
    let _ = inner.cut_top(10.0);

    pill_button(
        ui,
        widget_id("acct-open-sync-settings"),
        inner.cut_top(32.0),
        Some(icons::SETTINGS),
        if is_vi {
            "Cài đặt đồng bộ nâng cao..."
        } else {
            "Advanced sync settings..."
        },
        ButtonTone::Ghost,
        Action::OpenSettings(SettingsCategory::Sync),
    );
    ui.set_layer(0);
}

fn render_wipe_confirm_bar(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    provider: CloudSyncProvider,
    rect: Rect,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let prov_name = match provider {
        CloudSyncProvider::GoogleDrive => "Google Drive",
        CloudSyncProvider::PCloud => "pCloud",
    };
    ui.out.draw.fill_rect(rect, 10.0, p.danger.alpha(0.14));
    ui.out
        .draw
        .stroke_rect(rect, 10.0, 1.0, p.danger.alpha(0.45));
    let mut r = rect.inset(10.0, 6.0);
    let warn_text = if is_vi {
        format!("Đăng xuất {prov_name} & xóa bản đệm máy này? (Cloud vẫn an toàn)")
    } else {
        format!("Sign out of {prov_name} & wipe local cache? (Cloud copy stays safe)")
    };
    ui.out.draw.text(
        r.cut_top(32.0),
        warn_text,
        TextStyle::new(11.0, FontWeight::SemiBold, p.danger).wrap(),
    );
    let _ = r.cut_top(4.0);
    let mut btns = r.cut_top(22.0);
    pill_button(
        ui,
        widget_id("acct-wipe-yes"),
        btns.cut_right(112.0),
        Some(icons::DELETE),
        if is_vi { "Xóa đệm" } else { "Wipe cache" },
        ButtonTone::Danger,
        Action::ConfirmSignOutAndWipe(provider),
    );
    let _ = btns.cut_right(6.0);
    pill_button(
        ui,
        widget_id("acct-wipe-no"),
        btns.cut_right(68.0),
        None,
        if is_vi { "Huỷ" } else { "Cancel" },
        ButtonTone::Secondary,
        Action::CancelSignOutAndWipe,
    );
}

fn render_cloud_account_cards(ui: &mut Ui<'_, Action>, state: &AppState, inner: &mut Rect) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let gg_sub = state.active_google.as_ref().map_or_else(
        || {
            if is_vi {
                "Đăng nhập để lưu & đồng bộ ngay trên Google của bạn".to_string()
            } else {
                "Sign in to sync directly with your Google Drive & Tasks".to_string()
            }
        },
        |a| a.email.clone(),
    );
    render_cloud_provider_card(
        ui,
        state,
        inner.cut_top(92.0),
        &CloudCardSpec {
            key: "gg",
            provider: CloudSyncProvider::GoogleDrive,
            title: "Google Drive & Tasks",
            subtitle: gg_sub,
            icon_tint: p.accent,
            is_connected: state.active_google.is_some(),
            is_primary: state.prefs.cloud_sync_provider == CloudSyncProvider::GoogleDrive
                && state.active_google.is_some(),
            sign_in_label: if is_vi {
                "Đăng nhập bằng Google"
            } else {
                "Sign in with Google"
            },
            sign_in_tone: ButtonTone::Primary,
            sign_in_action: Action::SignInWithGoogle,
            sign_out_action: Action::DisconnectGoogle,
        },
    );
    let _ = inner.cut_top(8.0);

    let pc_sub = state.pcloud_meta.as_ref().map_or_else(
        || {
            if is_vi {
                "Đăng nhập pCloud để tự lưu & đồng bộ qua ổ pCloud riêng".to_string()
            } else {
                "Sign in to sync directly with your own pCloud drive".to_string()
            }
        },
        |m| {
            let reg = if m.api_hostname.contains("eapi") {
                "EU"
            } else {
                "US"
            };
            format!("{} ({reg})", m.email)
        },
    );
    render_cloud_provider_card(
        ui,
        state,
        inner.cut_top(92.0),
        &CloudCardSpec {
            key: "pc",
            provider: CloudSyncProvider::PCloud,
            title: "pCloud (/tasks/)",
            subtitle: pc_sub,
            icon_tint: p.info,
            is_connected: state.pcloud_meta.is_some(),
            is_primary: state.prefs.cloud_sync_provider == CloudSyncProvider::PCloud
                && state.pcloud_meta.is_some(),
            sign_in_label: if is_vi {
                "Đăng nhập bằng pCloud"
            } else {
                "Sign in with pCloud"
            },
            sign_in_tone: ButtonTone::Secondary,
            sign_in_action: Action::SignInWithPCloud,
            sign_out_action: Action::DisconnectPCloud,
        },
    );
    let _ = inner.cut_top(8.0);
}

fn render_provider_header(
    ui: &mut Ui<'_, Action>,
    mut row: Rect,
    icon: &str,
    icon_tint: Color,
    title: &str,
    active_badge: Option<(&str, Color)>,
) {
    let p = ui.palette;
    ui.out.draw.icon(row.cut_left(18.0), icon, 14.0, icon_tint);
    let _ = row.cut_left(7.0);
    if let Some((badge, col)) = active_badge {
        let bw = (ui.measure(badge, 11.5, FontWeight::SemiBold, false) + 24.0).clamp(74.0, 130.0);
        badge_chip(ui, row.cut_right(bw).center(bw, 20.0), badge, col);
        let _ = row.cut_right(6.0);
    }
    ui.out.draw.text(
        row,
        title,
        TextStyle::new(13.0, FontWeight::SemiBold, p.text),
    );
}

fn render_cloud_provider_card(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    spec: &CloudCardSpec<'_>,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    draw_card_14(ui, rect, false);
    if spec.is_primary {
        ui.out
            .draw
            .stroke_rect(rect, 14.0, 1.2, p.accent.alpha(0.65));
    }
    let mut r = rect.inset(12.0, 10.0);
    let badge = if spec.is_primary {
        Some((
            if is_vi {
                "Đang đồng bộ"
            } else {
                "Syncing"
            },
            p.success,
        ))
    } else if spec.is_connected {
        Some((
            if is_vi {
                "Đã kết nối"
            } else {
                "Connected"
            },
            p.accent,
        ))
    } else {
        None
    };
    render_provider_header(
        ui,
        r.cut_top(22.0),
        icons::CLOUD,
        spec.icon_tint,
        spec.title,
        badge,
    );
    ui.out.draw.text(
        r.cut_top(18.0),
        spec.subtitle.as_str(),
        TextStyle::new(11.5, FontWeight::Regular, p.dim),
    );
    let _ = r.cut_top(4.0);
    render_cloud_card_actions(ui, state, r.cut_top(26.0), spec);
}

fn render_cloud_card_actions(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    mut actions: Rect,
    spec: &CloudCardSpec<'_>,
) {
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    if spec.is_connected {
        icon_button(
            ui,
            widget_id(("acct-wipe", spec.key)),
            actions.cut_right(26.0),
            icons::DELETE,
            12.0,
            state.pending_wipe_confirm == Some(spec.provider),
            if is_vi {
                "Đăng xuất & xóa bản đệm trên máy này (máy dùng chung)"
            } else {
                "Sign out & wipe local cache (shared PC)"
            },
            Action::RequestSignOutAndWipe(spec.provider),
        );
        let _ = actions.cut_right(4.0);
        let out_lbl = if is_vi { "Đăng xuất" } else { "Sign out" };
        let out_w = (ui.measure(out_lbl, 13.0, FontWeight::SemiBold, false) + 28.0).max(86.0);
        pill_button(
            ui,
            widget_id(("acct-out", spec.key)),
            actions.cut_right(out_w),
            None,
            out_lbl,
            ButtonTone::Danger,
            spec.sign_out_action.clone(),
        );
        let _ = actions.cut_right(6.0);
        let (act_lbl, act) = if spec.is_primary {
            (
                if is_vi {
                    "Đồng bộ ngay"
                } else {
                    "Sync now"
                },
                Action::SyncNow,
            )
        } else {
            (
                if is_vi {
                    "Dùng làm kho chính"
                } else {
                    "Use as primary"
                },
                spec.sign_in_action.clone(),
            )
        };
        pill_button(
            ui,
            widget_id(("acct-act", spec.key)),
            actions,
            Some(icons::SYNC),
            act_lbl,
            ButtonTone::Secondary,
            act,
        );
    } else {
        if state.connecting_auth {
            pill_button(
                ui,
                widget_id(("acct-cancel", spec.key)),
                actions.cut_right(72.0),
                None,
                if is_vi { "Huỷ" } else { "Cancel" },
                ButtonTone::Danger,
                Action::CancelOAuth,
            );
            let _ = actions.cut_right(6.0);
        }
        pill_button(
            ui,
            widget_id(("acct-signin", spec.key)),
            actions,
            Some(icons::CLOUD),
            spec.sign_in_label,
            spec.sign_in_tone,
            spec.sign_in_action.clone(),
        );
    }
}

fn render_local_account_card(ui: &mut Ui<'_, Action>, state: &AppState, rect: Rect) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let is_local = state.active_google.is_none() && state.pcloud_meta.is_none();
    draw_card_14(ui, rect, false);
    if is_local {
        ui.out
            .draw
            .stroke_rect(rect, 14.0, 1.2, p.accent.alpha(0.65));
    }
    let mut r = rect.inset(12.0, 10.0);
    let badge = is_local.then_some((if is_vi { "Đang dùng" } else { "Active" }, p.accent));
    render_provider_header(
        ui,
        r.cut_top(22.0),
        icons::USER,
        p.muted,
        if is_vi {
            "Tài khoản Local (Trên máy)"
        } else {
            "Local Account (Offline)"
        },
        badge,
    );
    ui.out.draw.text(
        r.cut_top(18.0),
        if is_vi {
            "Lưu 100% trên máy · Có thể bật đồng bộ sau trong Cài đặt"
        } else {
            "100% offline on device · Enable cloud sync anytime in Settings"
        },
        TextStyle::new(11.5, FontWeight::Regular, p.dim),
    );
    let _ = r.cut_top(4.0);
    let mut actions = r.cut_top(26.0);
    let folder_lbl = if is_vi {
        "Chọn thư mục"
    } else {
        "Vault folder"
    };
    let fw = (ui.measure(folder_lbl, 13.0, FontWeight::SemiBold, false) + 46.0).max(134.0);
    pill_button(
        ui,
        widget_id("acct-local-folder"),
        actions.cut_right(fw),
        Some(icons::FOLDER),
        folder_lbl,
        ButtonTone::Ghost,
        Action::ChooseLocalVaultFolder,
    );
    let _ = actions.cut_right(6.0);
    if is_local {
        let mut status_r = actions;
        let dot = status_r.cut_left(14.0);
        ui.out
            .draw
            .circle(Point::new(dot.cx(), dot.cy()), 3.5, Some(p.success), None);
        let _ = status_r.cut_left(4.0);
        ui.out.draw.text(
            status_r,
            if is_vi {
                "Đang chạy chế độ Local"
            } else {
                "Running in Local mode"
            },
            TextStyle::new(11.5, FontWeight::Medium, p.muted),
        );
    } else {
        pill_button(
            ui,
            widget_id("acct-use-local"),
            actions,
            Some(icons::USER),
            if is_vi {
                "Chuyển sang Local"
            } else {
                "Switch to Local"
            },
            ButtonTone::Secondary,
            Action::UseLocalAccount,
        );
    }
}

/// Centered frosted-glass onboarding dialog shown when upgrading from a non-empty Local vault
/// into a brand-new Cloud account vault on this PC (`Merge Local` vs `Keep Local Separate`).
pub(crate) fn render_cloud_onboarding_modal(ui: &mut Ui<'_, Action>, state: &AppState) {
    let Some(prompt) = &state.cloud_onboarding else {
        return;
    };
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    ui.set_layer(2);

    ui.out.draw.fill_rect(
        ui.viewport,
        0.0,
        Color::BLACK.alpha(if p.is_dark { 0.50 } else { 0.24 }),
    );
    ui.block_surface(widget_id("onboarding-scrim-block"), ui.viewport);

    let mw = (ui.viewport.w - 32.0).clamp(340.0, 452.0);
    let mh = 286.0;
    let modal = ui.viewport.center(mw, mh);
    draw_popover_surface(ui, modal);

    let mut r = modal.inset(20.0, 18.0);
    let mut hdr = r.cut_top(28.0);
    ui.out
        .draw
        .icon(hdr.cut_left(22.0), icons::SHIELD, 17.0, p.accent);
    let _ = hdr.cut_left(8.0);
    ui.out.draw.text(
        hdr,
        if is_vi {
            "Xử lý dữ liệu Local hiện có"
        } else {
            "Handle existing Local data"
        },
        TextStyle::new(15.5, FontWeight::SemiBold, p.text),
    );
    let _ = r.cut_top(8.0);

    let prov_name = match prompt.provider {
        CloudSyncProvider::GoogleDrive => "Google Drive",
        CloudSyncProvider::PCloud => "pCloud",
    };
    let desc = if is_vi {
        format!(
            "Bạn vừa đăng nhập {} ({}) trên máy này. Bạn muốn xử lý dữ liệu Local như thế nào?",
            prov_name, prompt.account_label
        )
    } else {
        format!(
            "Signed in to {} ({}). How should we handle your existing offline Local data?",
            prov_name, prompt.account_label
        )
    };
    ui.out.draw.text(
        r.cut_top(38.0),
        desc,
        TextStyle::new(12.5, FontWeight::Regular, p.dim).wrap(),
    );
    let _ = r.cut_top(8.0);

    let summary_r = r.cut_top(32.0);
    ui.out.draw.fill_rect(summary_r, 9.0, p.accent_soft);
    let summary_text = if is_vi {
        format!(
            "Local hiện có: {} công việc · {} dự án · {} thói quen",
            prompt.local_tasks, prompt.local_projects, prompt.local_habits
        )
    } else {
        format!(
            "Local vault contains: {} tasks · {} projects · {} habits",
            prompt.local_tasks, prompt.local_projects, prompt.local_habits
        )
    };
    ui.out.draw.text(
        summary_r.inset(10.0, 0.0),
        summary_text,
        TextStyle::new(12.0, FontWeight::SemiBold, p.accent)
            .align(TextAlign::Center)
            .tabular(),
    );
    let _ = r.cut_top(14.0);

    pill_button(
        ui,
        widget_id("onboard-merge-local"),
        r.cut_top(36.0),
        Some(icons::SYNC),
        if is_vi {
            "Gộp dữ liệu Local vào tài khoản Cloud này"
        } else {
            "Merge Local data into this Cloud account"
        },
        ButtonTone::Primary,
        Action::ConfirmCloudOnboarding { merge_local: true },
    );
    let _ = r.cut_top(8.0);

    pill_button(
        ui,
        widget_id("onboard-keep-separate"),
        r.cut_top(36.0),
        Some(icons::CLOUD),
        if is_vi {
            "Giữ Local riêng & tải sạch từ Cloud"
        } else {
            "Keep Local separate & pull clean from Cloud"
        },
        ButtonTone::Secondary,
        Action::ConfirmCloudOnboarding { merge_local: false },
    );
    let _ = r.cut_top(10.0);

    ui.out.draw.text(
        r.cut_top(18.0),
        if is_vi {
            "Bản sao Local trên máy luôn được giữ nguyên an toàn ở cả hai lựa chọn."
        } else {
            "Your offline Local vault files remain safely preserved either way."
        },
        TextStyle::new(11.0, FontWeight::Regular, p.muted).align(TextAlign::Center),
    );
    ui.set_layer(0);
}
