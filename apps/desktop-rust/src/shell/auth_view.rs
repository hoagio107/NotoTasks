use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::shell::sync_view::render_sync_settings_section;
use crate::theme::{FS_LG, FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_auth::PublicGoogleAccount;
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::ProjectRecord;
use notoplus_sync::{GoogleTasksSyncConfig, SyncReport};

pub(crate) struct AuthViewProps<'a> {
    pub(crate) strings: &'a DesktopStrings,
    pub(crate) p: NotoPalette,
    pub(crate) vault_dir_display: &'a str,
    pub(crate) active_account: Option<&'a PublicGoogleAccount>,
    pub(crate) is_signing_in: bool,
    pub(crate) has_client_id: bool,
    pub(crate) status_note: Option<&'a str>,
    pub(crate) gtasks_config: &'a GoogleTasksSyncConfig,
    pub(crate) last_sync_report: Option<&'a SyncReport>,
    pub(crate) pending_dirty: u64,
    pub(crate) projects: &'a [ProjectRecord],
}

fn render_vault_picker_box(
    strings: &DesktopStrings,
    p: NotoPalette,
    vault_dir_display: &str,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .w_full()
        .p(px(14.))
        .rounded(px(10.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(
            div()
                .flex_1()
                .overflow_hidden()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.muted_fg)
                        .child(strings.auth_vault_dir_label),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(vault_dir_display.to_string()),
                ),
        )
        .child(
            div()
                .id("btn-choose-vault-dir")
                .h(px(32.))
                .px(px(12.))
                .rounded(px(8.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.pick_vault_directory_async(inner_cx);
                }))
                .child(svg_icon("icons/folder-open.svg", 15.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(p.foreground)
                        .child(strings.auth_choose_vault),
                ),
        )
        .into_any_element()
}

fn render_sign_in_controls(props: &AuthViewProps<'_>, cx: &mut Context<NotoShell>) -> AnyElement {
    let p = props.p;
    let strings = props.strings;

    let mut row = div().w_full().flex().items_center().gap(px(10.));
    if props.is_signing_in {
        row = row
            .child(
                div()
                    .flex_1()
                    .h(px(38.))
                    .px(px(14.))
                    .rounded(px(8.))
                    .bg(p.muted)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(svg_icon("icons/clock.svg", 16.0, p.muted_fg))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .text_color(p.foreground)
                            .child(strings.auth_waiting_browser),
                    ),
            )
            .child(
                div()
                    .id("btn-cancel-google-oauth")
                    .h(px(38.))
                    .px(px(14.))
                    .rounded(px(8.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.cancel_google_sign_in(inner_cx);
                    }))
                    .child(svg_icon("icons/x.svg", 15.0, p.foreground))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .text_color(p.foreground)
                            .child(strings.auth_cancel),
                    ),
            );
    } else {
        row = row.child(
            div()
                .id("btn-google-oauth-start")
                .h(px(38.))
                .px(px(16.))
                .rounded(px(8.))
                .bg(p.primary)
                .text_color(p.primary_fg)
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.start_google_sign_in(inner_cx);
                }))
                .child(svg_icon("icons/brand-google.svg", 16.0, p.primary_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(strings.action_sign_in_google),
                ),
        );
    }
    row.into_any_element()
}

pub(crate) fn build_auth_onboarding_gate(
    props: &AuthViewProps<'_>,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let p = props.p;
    let strings = props.strings;
    let mut card = div()
        .w_full()
        .max_w(px(580.))
        .p(px(28.))
        .rounded(px(12.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(36.))
                        .rounded(px(8.))
                        .bg(p.primary)
                        .text_color(p.primary_fg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(FS_LG))
                        .font_weight(gpui::FontWeight::BOLD)
                        .child("N"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(heading_text(strings.auth_gate_heading, p))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(pill_chip(strings.local_first_badge, p))
                                .child(pill_chip(strings.manual_sync_badge, p)),
                        ),
                ),
        )
        .child(
            div()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(strings.auth_gate_subtitle),
        )
        .child(render_vault_picker_box(
            strings,
            p,
            props.vault_dir_display,
            cx,
        ))
        .child(render_sign_in_controls(props, cx));

    if let Some(msg) = props.status_note.filter(|s| !s.is_empty()) {
        card = card.child(
            div()
                .p(px(10.))
                .rounded(px(8.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/alert-circle.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(msg.to_string()),
                ),
        );
    } else if !props.has_client_id {
        card = card.child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(strings.auth_missing_client_id),
        );
    }

    div()
        .flex_1()
        .size_full()
        .bg(p.bg)
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.))
        .child(card)
        .into_any_element()
}

fn render_active_account_banner(
    props: &AuthViewProps<'_>,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let p = props.p;
    let strings = props.strings;
    let email_text = props
        .active_account
        .map_or_else(|| "-".to_string(), |acc| acc.email.clone());
    let name_text = props
        .active_account
        .map_or_else(|| "-".to_string(), |acc| acc.name.clone());

    div()
        .p(px(14.))
        .rounded(px(10.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(svg_icon("icons/user-circle.svg", 22.0, p.foreground))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(p.foreground)
                                .child(format!("{name_text} ({email_text})")),
                        )
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.muted_fg)
                                .child(strings.auth_offline_ready),
                        ),
                ),
        )
        .child(
            div()
                .id("btn-google-sign-out")
                .h(px(32.))
                .px(px(12.))
                .rounded(px(8.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.sign_out_google(inner_cx);
                }))
                .child(svg_icon("icons/logout.svg", 14.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.auth_sign_out),
                ),
        )
        .into_any_element()
}

pub(crate) fn build_google_account_settings(
    props: &AuthViewProps<'_>,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let p = props.p;
    let strings = props.strings;

    let mut card = div()
        .w_full()
        .max_w(px(680.))
        .p(px(24.))
        .rounded(px(12.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(svg_icon("icons/brand-google.svg", 22.0, p.foreground))
                        .child(heading_text(strings.auth_google_only_title, p)),
                )
                .child(pill_chip(strings.manual_sync_badge, p)),
        )
        .child(render_active_account_banner(props, cx))
        .child(render_vault_picker_box(
            strings,
            p,
            props.vault_dir_display,
            cx,
        ))
        .child(render_sync_settings_section(
            props.gtasks_config,
            props.last_sync_report,
            props.active_account.and_then(|a| a.last_synced_at),
            props.pending_dirty,
            props.projects,
            strings,
            p,
            cx,
        ))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(strings.auth_sync_phase2_note),
        );

    if let Some(msg) = props.status_note.filter(|s| !s.is_empty()) {
        card = card.child(pill_chip(msg.to_string(), p));
    }

    card.into_any_element()
}
