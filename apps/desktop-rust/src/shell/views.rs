use crate::shell::NotoShell;
use crate::shell::auth_view::{AuthViewProps, build_google_account_settings};
use crate::shell::sidebar::{NavSection, heading_text, pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use crate::views::diary::render_diary_view;
use crate::views::notes::render_notes_workspace;
use crate::views::notes::templates_trash::{render_templates_view, render_trash_view};
use crate::views::user_guide::render_user_guide_view;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::{SearchHit, VaultSummary};

type OpenAuthFn = std::rc::Rc<dyn Fn(&mut Window, &mut gpui::App)>;

pub(crate) struct WorkspaceViewSummary<'a> {
    pub(crate) section: NavSection,
    pub(crate) timeline_today_count: i32,
    pub(crate) inbox_count: i32,
    pub(crate) vault_summary: &'a VaultSummary,
    pub(crate) search_query: &'a str,
    pub(crate) search_hits: &'a [SearchHit],
    pub(crate) status_note: Option<&'a str>,
}

pub(crate) fn build_main_content(
    shell: &NotoShell,
    summary: &WorkspaceViewSummary<'_>,
    auth_props: &AuthViewProps<'_>,
    on_open_auth: impl Fn(&mut Window, &mut gpui::App) + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let auth_cb = std::rc::Rc::new(on_open_auth);
    let strings = auth_props.strings;
    let p = auth_props.p;

    match summary.section {
        NavSection::AllDocs => div()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .bg(p.bg)
            .p(px(16.))
            .child(render_notes_workspace(shell, p, cx))
            .into_any_element(),
        NavSection::Diary => div()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .bg(p.bg)
            .p(px(16.))
            .child(render_diary_view(shell, p, cx))
            .into_any_element(),
        _ => {
            let body: AnyElement = match summary.section {
                NavSection::Templates => render_templates_view(shell, p, cx),
                NavSection::Trash => render_trash_view(shell, p, cx),
                NavSection::UserGuide => render_user_guide_view(shell.locale, p),
                NavSection::GoogleAuth => build_google_account_settings(auth_props, cx),
                _ => build_welcome_card(strings, summary, p, auth_cb),
            };
            div()
                .id("main-content-scroll")
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .overflow_y_scroll()
                .bg(p.bg)
                .p(px(24.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(body)
                .into_any_element()
        }
    }
}

fn build_welcome_card(
    strings: &DesktopStrings,
    summary: &WorkspaceViewSummary<'_>,
    p: NotoPalette,
    on_open_auth: OpenAuthFn,
) -> AnyElement {
    let vs = summary.vault_summary;
    let mut root = div()
        .w_full()
        .max_w(px(780.))
        .flex()
        .flex_col()
        .gap(px(14.));

    let overview_card = div()
        .w_full()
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
                .child(heading_text(strings.empty_docs_title, p))
                .child(pill_chip(strings.phase_badge, p)),
        )
        .child(div().text_size(px(FS_SM)).text_color(p.muted_fg).child(
            if vs.vault_dir.is_empty() {
                strings.empty_docs_subtitle.to_string()
            } else {
                format!("{}: {}", strings.auth_vault_dir_label, vs.vault_dir)
            },
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(pill_chip(
                    format!("{}: {}", strings.stat_notes_label, vs.total_notes),
                    p,
                ))
                .child(pill_chip(
                    format!("{}: {}", strings.stat_folders_label, vs.total_folders),
                    p,
                ))
                .child(pill_chip(
                    format!("{}: {}", strings.stat_diary_label, vs.diary_entries),
                    p,
                ))
                .child(pill_chip(
                    format!("{}: {}", strings.stat_trash_label, vs.trashed_notes),
                    p,
                ))
                .child(pill_chip(
                    format!(
                        "{}: {}",
                        strings.stat_tasks_label, summary.timeline_today_count
                    ),
                    p,
                ))
                .child(pill_chip(
                    format!("{}: {}", strings.stat_inbox_label, summary.inbox_count),
                    p,
                )),
        )
        .when_some_status(summary.status_note, p)
        .child(
            div().pt(px(4.)).flex().items_center().gap(px(10.)).child(
                div()
                    .id("btn-open-vault-settings")
                    .h(px(34.))
                    .px(px(12.))
                    .rounded(px(8.))
                    .bg(p.muted)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .on_click(move |_, window, cx| on_open_auth(window, cx))
                    .child(svg_icon("icons/folder-open.svg", 15.0, p.foreground))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(p.foreground)
                            .child(strings.auth_choose_vault),
                    ),
            ),
        );

    root = root.child(overview_card);

    if !summary.search_query.trim().is_empty() {
        root = root.child(render_fts_results_box(strings, summary.search_hits, p));
    }

    root.into_any_element()
}

fn render_fts_results_box(
    strings: &DesktopStrings,
    search_hits: &[SearchHit],
    p: NotoPalette,
) -> AnyElement {
    let mut hits_box = div()
        .w_full()
        .p(px(18.))
        .rounded(px(12.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.));

    if search_hits.is_empty() {
        return hits_box
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.muted_fg)
                    .child(strings.vault_search_empty),
            )
            .into_any_element();
    }

    for (idx, hit) in search_hits.iter().take(6).enumerate() {
        hits_box = hits_box.child(
            div()
                .id(("fts-hit", idx))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(8.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(p.foreground)
                                .child(hit.title.clone()),
                        )
                        .child(pill_chip(hit.folder.clone(), p)),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(hit.snippet.clone()),
                ),
        );
    }
    hits_box.into_any_element()
}

trait DivStatusExt {
    fn when_some_status(self, note: Option<&str>, p: NotoPalette) -> Self;
}

impl DivStatusExt for gpui::Div {
    fn when_some_status(self, note: Option<&str>, p: NotoPalette) -> Self {
        match note {
            Some(msg) if !msg.is_empty() => self.child(
                div()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(p.muted)
                    .border_1()
                    .border_color(p.border)
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(msg.to_string()),
            ),
            _ => self,
        }
    }
}
