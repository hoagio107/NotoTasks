use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, pill_chip, svg_icon};
use crate::shell::tasks_state::CommandPaletteState;
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_platform::launch_widget_app;

#[derive(Clone)]
pub(crate) enum PaletteTarget {
    SyncNow,
    JumpSection(NavSection),
    LaunchWidget,
    OpenTask(String),
    OpenNote(String),
}

pub(crate) struct PaletteEntry {
    pub(crate) target: PaletteTarget,
    pub(crate) icon: &'static str,
    pub(crate) title: String,
    pub(crate) badge: String,
}

pub(crate) fn collect_palette_entries(shell: &NotoShell) -> Vec<PaletteEntry> {
    let strings = desktop_strings_for(shell.locale);
    let q = shell.tasks_ui.command_query.trim().to_lowercase();
    let mut entries = Vec::new();

    for (target, icon, title, badge) in [
        (
            PaletteTarget::SyncNow,
            "icons/refresh.svg",
            strings.action_sync_now,
            "Ctrl+Shift+S",
        ),
        (
            PaletteTarget::JumpSection(NavSection::Tasks),
            "icons/timeline.svg",
            strings.nav_tasks,
            "Tab",
        ),
        (
            PaletteTarget::JumpSection(NavSection::AllDocs),
            "icons/file-text.svg",
            strings.nav_all_docs,
            "Tab",
        ),
        (
            PaletteTarget::JumpSection(NavSection::Diary),
            "icons/calendar.svg",
            strings.nav_diary,
            "Tab",
        ),
        (
            PaletteTarget::LaunchWidget,
            "icons/external-link.svg",
            strings.action_open_widget,
            "App",
        ),
    ] {
        if q.is_empty() || title.to_lowercase().contains(&q) {
            entries.push(PaletteEntry {
                target,
                icon,
                title: title.to_string(),
                badge: badge.to_string(),
            });
        }
    }

    for task in shell
        .snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.is_cancelled()
                && (q.is_empty() || t.title.to_lowercase().contains(&q))
        })
        .take(5)
    {
        entries.push(PaletteEntry {
            target: PaletteTarget::OpenTask(task.id.clone()),
            icon: "icons/check.svg",
            title: task.title.clone(),
            badge: strings.nav_tasks.to_string(),
        });
    }

    for hit in shell.search_hits.iter().take(5) {
        entries.push(PaletteEntry {
            target: PaletteTarget::OpenNote(hit.note_id.clone()),
            icon: "icons/file-text.svg",
            title: hit.title.clone(),
            badge: hit.folder.clone(),
        });
    }
    entries
}

pub(crate) fn execute_palette_target(
    shell: &mut NotoShell,
    target: PaletteTarget,
    cx: &mut Context<NotoShell>,
) {
    shell.tasks_ui.command_palette = CommandPaletteState::Closed;
    match target {
        PaletteTarget::SyncNow => shell.trigger_manual_sync(cx),
        PaletteTarget::JumpSection(sec) => shell.jump_to_section(sec, cx),
        PaletteTarget::LaunchWidget => {
            cx.spawn(async move |sh, async_cx| {
                let res = async_cx
                    .background_executor()
                    .spawn(async move { launch_widget_app() })
                    .await;
                if let Err(err) = res {
                    let _ = sh.update(async_cx, |s, c| {
                        s.status_note = Some(err.to_string());
                        c.notify();
                    });
                }
            })
            .detach();
            cx.notify();
        }
        PaletteTarget::OpenTask(id) => {
            shell.active_section = NavSection::Tasks;
            shell.select_task(Some(id), cx);
        }
        PaletteTarget::OpenNote(note_id) => {
            shell.open_note_by_id(&note_id, cx);
        }
    }
}

fn palette_row(
    idx: usize,
    entry: PaletteEntry,
    is_selected: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let target = entry.target;
    div()
        .id(SharedString::from(format!("cmd-entry-{idx}")))
        .w_full()
        .px(px(10.))
        .py(px(8.))
        .rounded(px(8.))
        .bg(if is_selected {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if is_selected {
            p.ring
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            execute_palette_target(this, target.clone(), inner_cx);
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon(entry.icon, 15.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(entry.title),
                ),
        )
        .child(pill_chip(entry.badge, p))
        .into_any_element()
}

pub(crate) fn render_command_palette_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let entries = collect_palette_entries(shell);
    let selected_idx = shell
        .tasks_ui
        .command_selected_idx
        .min(entries.len().saturating_sub(1));

    let mut list = div().flex().flex_col().gap(px(4.));
    if entries.is_empty() {
        list = list.child(
            div()
                .p(px(12.))
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(strings.cmd_palette_empty),
        );
    } else {
        for (idx, entry) in entries.into_iter().enumerate() {
            list = list.child(palette_row(idx, entry, idx == selected_idx, p, cx));
        }
    }

    div()
        .id("cmd-palette-backdrop")
        .absolute()
        .inset_0()
        .flex()
        .items_start()
        .justify_center()
        .pt(px(88.))
        .bg(gpui::black().opacity(0.45))
        .on_click(cx.listener(|this, _, _, inner_cx| {
            this.tasks_ui.command_palette = CommandPaletteState::Closed;
            inner_cx.notify();
        }))
        .child(
            div()
                .id("cmd-palette-modal")
                .w(px(560.))
                .max_h(px(520.))
                .p(px(14.))
                .rounded(px(12.))
                .bg(p.popover)
                .border_1()
                .border_color(p.border)
                .flex()
                .flex_col()
                .gap(px(10.))
                .on_click(|_, _, inner_cx| inner_cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(svg_icon("icons/command.svg", 15.0, p.foreground))
                                .child(
                                    div()
                                        .text_size(px(FS_SM))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(p.foreground)
                                        .child(strings.cmd_palette_title),
                                ),
                        )
                        .child(
                            div()
                                .id("cmd-palette-close")
                                .size(px(24.))
                                .rounded(px(6.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(p.hover))
                                .on_click(cx.listener(|this, _, _, inner_cx| {
                                    this.tasks_ui.command_palette = CommandPaletteState::Closed;
                                    inner_cx.notify();
                                }))
                                .child(svg_icon("icons/x.svg", 14.0, p.muted_fg)),
                        ),
                )
                .child(
                    Input::new(&shell.tasks_ui.command_palette_input)
                        .prefix(svg_icon("icons/search.svg", 14.0, p.muted_fg))
                        .cleanable(true),
                )
                .child(
                    div()
                        .id("cmd-palette-scroll")
                        .overflow_y_scroll()
                        .child(list),
                ),
        )
        .into_any_element()
}
