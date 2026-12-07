use crate::theme::{FS_LG, FS_MD, FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, svg,
};
use notoplus_domain::i18n::DesktopStrings;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavSection {
    AllDocs,
    Tasks,
    Diary,
    Templates,
    Trash,
    UserGuide,
    GoogleAuth,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TaskSubTab {
    Timeline,
    Board,
    Unplanned,
    Overdue,
    Recurring,
    Tags,
    Statistics,
}

pub(crate) fn svg_icon(path: &'static str, size_px: f32, color: gpui::Hsla) -> AnyElement {
    svg()
        .path(path)
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
        .into_any_element()
}

pub(crate) fn pill_chip(label: impl Into<SharedString>, p: NotoPalette) -> AnyElement {
    div()
        .px(px(8.))
        .py(px(3.))
        .rounded(px(999.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .text_size(px(FS_XS))
        .text_color(p.muted_fg)
        .child(label.into())
        .into_any_element()
}

pub(crate) type NavSelectFn = std::rc::Rc<dyn Fn(NavSection, &mut Window, &mut gpui::App)>;

#[derive(IntoElement)]
pub(crate) struct NavItemRow {
    id: &'static str,
    icon_path: &'static str,
    label: SharedString,
    selected: bool,
    palette: NotoPalette,
    section: NavSection,
    on_select: NavSelectFn,
}

impl NavItemRow {
    pub(crate) fn new(
        id: &'static str,
        icon_path: &'static str,
        label: &'static str,
        selected: bool,
        palette: NotoPalette,
        section: NavSection,
        on_select: NavSelectFn,
    ) -> Self {
        Self {
            id,
            icon_path,
            label: label.into(),
            selected,
            palette,
            section,
            on_select,
        }
    }
}

impl RenderOnce for NavItemRow {
    fn render(self, _window: &mut Window, _cx: &mut gpui::App) -> impl IntoElement {
        let p = self.palette;
        let bg = if self.selected {
            p.selected
        } else {
            gpui::transparent_black()
        };
        let fg = if self.selected {
            p.foreground
        } else {
            p.muted_fg
        };
        let section = self.section;
        let on_select = self.on_select;

        div()
            .id(self.id)
            .w_full()
            .h(px(34.))
            .px(px(10.))
            .rounded(px(8.))
            .flex()
            .items_center()
            .gap(px(10.))
            .bg(bg)
            .border_2()
            .border_color(if self.selected {
                p.ring
            } else {
                gpui::transparent_black()
            })
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover).text_color(p.foreground))
            .on_click(move |_, window, cx| on_select(section, window, cx))
            .child(svg_icon(self.icon_path, 16.0, fg))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .font_weight(if self.selected {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .text_color(fg)
                    .child(self.label),
            )
    }
}

fn build_sidebar_header(strings: &DesktopStrings, p: NotoPalette) -> AnyElement {
    div()
        .px(px(14.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(10.))
        .border_b_1()
        .border_color(p.border)
        .child(
            div()
                .size(px(32.))
                .rounded(px(8.))
                .bg(p.primary)
                .text_color(p.primary_fg)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_MD))
                .font_weight(gpui::FontWeight::BOLD)
                .child("N"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(FS_MD))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(p.foreground)
                        .child(strings.app_name),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(strings.local_first_badge),
                ),
        )
        .into_any_element()
}

fn build_sidebar_footer<V: 'static>(
    strings: &DesktopStrings,
    active: NavSection,
    p: NotoPalette,
    cb_rc: NavSelectFn,
    on_launch_widget: impl Fn(&mut Window, &mut Context<V>) + 'static,
    cx: &mut Context<V>,
) -> AnyElement {
    div()
        .p(px(10.))
        .border_t_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .id("btn-open-widget")
                .h(px(34.))
                .px(px(10.))
                .rounded(px(8.))
                .border_1()
                .border_color(p.border)
                .bg(p.card)
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |_, _, window, inner_cx| {
                    on_launch_widget(window, inner_cx);
                }))
                .child(svg_icon("icons/external-link.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.action_open_widget),
                ),
        )
        .child(NavItemRow::new(
            "nav-google-auth",
            "icons/brand-google.svg",
            strings.nav_google_account,
            active == NavSection::GoogleAuth,
            p,
            NavSection::GoogleAuth,
            cb_rc,
        ))
        .into_any_element()
}

fn build_sidebar_project_list<V: 'static>(
    projects: &[(String, String)],
    on_select_project: impl Fn(&str, &mut Context<V>) + 'static,
    p: NotoPalette,
    cx: &mut Context<V>,
) -> AnyElement {
    let cb = std::rc::Rc::new(on_select_project);
    let mut proj_list = div().flex().flex_col().gap(px(4.)).mt(px(4.));
    for (idx, (pid, name)) in projects.iter().take(6).enumerate() {
        let pid_click = pid.clone();
        let cb_item = std::rc::Rc::clone(&cb);
        proj_list = proj_list.child(
            div()
                .id(("proj-row", idx))
                .h(px(30.))
                .px(px(10.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |_, _, _, inner_cx| {
                    cb_item(&pid_click, inner_cx);
                }))
                .child(svg_icon("icons/folder.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(name.clone()),
                ),
        );
    }
    proj_list.into_any_element()
}

pub(crate) struct SidebarConfig<'a> {
    pub(crate) strings: &'a DesktopStrings,
    pub(crate) active: NavSection,
    pub(crate) p: NotoPalette,
    pub(crate) width_px: f32,
    pub(crate) projects: &'a [(String, String)],
}

pub(crate) fn build_sidebar<V: 'static>(
    cfg: &SidebarConfig<'_>,
    on_select: impl Fn(NavSection, &mut Window, &mut Context<V>) + 'static,
    on_select_project: impl Fn(&str, &mut Context<V>) + 'static,
    on_launch_widget: impl Fn(&mut Window, &mut Context<V>) + 'static,
    cx: &mut Context<V>,
) -> AnyElement {
    let strings = cfg.strings;
    let active = cfg.active;
    let p = cfg.p;
    let sidebar_width_px = cfg.width_px;
    let projects = cfg.projects;
    let cb_rc: NavSelectFn = {
        let view = cx.entity().downgrade();
        std::rc::Rc::new(move |sec, window, app| {
            let _ = view.update(app, |_this, inner_cx| on_select(sec, window, inner_cx));
        })
    };

    let primary_items = [
        (
            "nav-docs",
            "icons/file-text.svg",
            strings.nav_all_docs,
            NavSection::AllDocs,
        ),
        (
            "nav-tasks",
            "icons/timeline.svg",
            strings.nav_tasks,
            NavSection::Tasks,
        ),
        (
            "nav-diary",
            "icons/calendar.svg",
            strings.nav_diary,
            NavSection::Diary,
        ),
    ];
    let secondary_items = [
        (
            "nav-tpl",
            "icons/template.svg",
            strings.nav_templates,
            NavSection::Templates,
        ),
        (
            "nav-trash",
            "icons/trash.svg",
            strings.nav_trash,
            NavSection::Trash,
        ),
        (
            "nav-guide",
            "icons/book.svg",
            strings.nav_user_guide,
            NavSection::UserGuide,
        ),
    ];

    let footer = build_sidebar_footer(
        strings,
        active,
        p,
        std::rc::Rc::clone(&cb_rc),
        on_launch_widget,
        cx,
    );
    let proj_list = build_sidebar_project_list(projects, on_select_project, p, cx);

    div()
        .w(px(sidebar_width_px.clamp(180.0, 320.0)))
        .h_full()
        .flex()
        .flex_col()
        .bg(p.muted)
        .border_r_1()
        .border_color(p.border)
        .child(build_sidebar_header(strings, p))
        .child(
            div()
                .flex_1()
                .p(px(10.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(primary_items.map(|(id, icon, label, sec)| {
                    NavItemRow::new(
                        id,
                        icon,
                        label,
                        active == sec,
                        p,
                        sec,
                        std::rc::Rc::clone(&cb_rc),
                    )
                }))
                .child(div().h(px(1.)).my(px(6.)).bg(p.border))
                .children(secondary_items.map(|(id, icon, label, sec)| {
                    NavItemRow::new(
                        id,
                        icon,
                        label,
                        active == sec,
                        p,
                        sec,
                        std::rc::Rc::clone(&cb_rc),
                    )
                }))
                .child(div().h(px(1.)).my(px(6.)).bg(p.border))
                .child(
                    div()
                        .px(px(10.))
                        .pt(px(4.))
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.muted_fg)
                        .child(strings.workspace_label),
                )
                .child(proj_list),
        )
        .child(footer)
        .into_any_element()
}

pub(crate) fn heading_text(label: impl Into<SharedString>, p: NotoPalette) -> AnyElement {
    div()
        .text_size(px(FS_LG))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(p.foreground)
        .child(label.into())
        .into_any_element()
}
