use crate::editor::BlockEditorState;
use crate::shell::NotoShell;
use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::models::LocaleMode;
use notoplus_editor_core::{AttachmentKind, BlockKind, CalloutTone};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SlashCommandKind {
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    BulletList,
    OrderedList,
    CheckItem,
    Quote,
    Callout,
    Code,
    Table,
    Math,
    Attachment,
    Divider,
}

#[derive(Clone, Copy)]
pub(crate) struct SlashCommandSpec {
    pub(crate) kind: SlashCommandKind,
    pub(crate) icon: &'static str,
    pub(crate) title_vi: &'static str,
    pub(crate) title_en: &'static str,
    pub(crate) hint: &'static str,
    pub(crate) keywords: &'static str,
}

const SLASH_SPECS: &[SlashCommandSpec] = &[
    SlashCommandSpec {
        kind: SlashCommandKind::Paragraph,
        icon: "icons/file-text.svg",
        title_vi: "Đoạn văn bản",
        title_en: "Paragraph",
        hint: "Text",
        keywords: "text paragraph van ban doan",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Heading1,
        icon: "icons/file-text.svg",
        title_vi: "Tiêu đề 1 (H1)",
        title_en: "Heading 1",
        hint: "#",
        keywords: "h1 heading tieu de 1",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Heading2,
        icon: "icons/file-text.svg",
        title_vi: "Tiêu đề 2 (H2)",
        title_en: "Heading 2",
        hint: "##",
        keywords: "h2 heading tieu de 2",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Heading3,
        icon: "icons/file-text.svg",
        title_vi: "Tiêu đề 3 (H3)",
        title_en: "Heading 3",
        hint: "###",
        keywords: "h3 heading tieu de 3",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::BulletList,
        icon: "icons/list.svg",
        title_vi: "Danh sách gạch đầu dòng",
        title_en: "Bullet List",
        hint: "- ",
        keywords: "bullet list ul danh sach gach dau dong",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::OrderedList,
        icon: "icons/list.svg",
        title_vi: "Danh sách đánh số",
        title_en: "Ordered List",
        hint: "1. ",
        keywords: "ordered number list ol danh sach so",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::CheckItem,
        icon: "icons/check.svg",
        title_vi: "Hộp kiểm việc (Todo)",
        title_en: "Checklist / Todo",
        hint: "- [ ] ",
        keywords: "todo check checkbox viec can lam",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Quote,
        icon: "icons/chevron-right.svg",
        title_vi: "Trích dẫn",
        title_en: "Blockquote",
        hint: "> ",
        keywords: "quote blockquote trich dan",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Callout,
        icon: "icons/alert-circle.svg",
        title_vi: "Khung chú ý (Callout)",
        title_en: "Callout Box",
        hint: "[!INFO]",
        keywords: "callout info tip warn chu y",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Code,
        icon: "icons/code.svg",
        title_vi: "Khối mã (Code)",
        title_en: "Code Block",
        hint: "```",
        keywords: "code rust python ma nguon",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Table,
        icon: "icons/table.svg",
        title_vi: "Bảng dữ liệu",
        title_en: "Table",
        hint: "| A | B |",
        keywords: "table bang cot hang",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Math,
        icon: "icons/math.svg",
        title_vi: "Công thức Toán (LaTeX)",
        title_en: "Math Formula (LaTeX)",
        hint: "$$",
        keywords: "math latex toan cong thuc svg",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Attachment,
        icon: "icons/paperclip.svg",
        title_vi: "Tệp / Ảnh đính kèm",
        title_en: "Attachment / Image",
        hint: "File",
        keywords: "attach image file audio dinh kem anh",
    },
    SlashCommandSpec {
        kind: SlashCommandKind::Divider,
        icon: "icons/minus.svg",
        title_vi: "Đường phân cách",
        title_en: "Divider Line",
        hint: "---",
        keywords: "divider hr line duong ke phan cach",
    },
];

pub(crate) fn filtered_slash_commands(query: &str) -> Vec<&'static SlashCommandSpec> {
    let q = query.trim().to_lowercase();
    SLASH_SPECS
        .iter()
        .filter(|spec| {
            q.is_empty()
                || spec.keywords.contains(&q)
                || spec.title_en.to_lowercase().contains(&q)
                || spec.title_vi.to_lowercase().contains(&q)
        })
        .collect()
}

pub(crate) fn target_block_kind(cmd: SlashCommandKind) -> BlockKind {
    match cmd {
        SlashCommandKind::Paragraph => BlockKind::paragraph(""),
        SlashCommandKind::Heading1 => BlockKind::Heading {
            level: 1,
            spans: Vec::new(),
        },
        SlashCommandKind::Heading2 => BlockKind::Heading {
            level: 2,
            spans: Vec::new(),
        },
        SlashCommandKind::Heading3 => BlockKind::Heading {
            level: 3,
            spans: Vec::new(),
        },
        SlashCommandKind::BulletList => BlockKind::BulletItem { spans: Vec::new() },
        SlashCommandKind::OrderedList => BlockKind::OrderedItem {
            index: 1,
            spans: Vec::new(),
        },
        SlashCommandKind::CheckItem => BlockKind::CheckItem {
            checked: false,
            spans: Vec::new(),
        },
        SlashCommandKind::Quote => BlockKind::Quote { spans: Vec::new() },
        SlashCommandKind::Callout => BlockKind::Callout {
            tone: CalloutTone::Info,
            title: "Note".to_string(),
            spans: notoplus_editor_core::parse_inline_markup("Callout details..."),
        },
        SlashCommandKind::Code => BlockKind::Code {
            language: "rust".to_string(),
            content: "fn main() {\n    println!(\"NotoPlus\");\n}".to_string(),
        },
        SlashCommandKind::Table => BlockKind::Table {
            headers: vec!["Column 1".to_string(), "Column 2".to_string()],
            rows: vec![vec!["Value A".to_string(), "Value B".to_string()]],
        },
        SlashCommandKind::Math => BlockKind::Math {
            latex: "\\frac{a^2 + b^2}{c}".to_string(),
        },
        SlashCommandKind::Attachment => BlockKind::Attachment {
            rel_path: "attachments/sample.png".to_string(),
            alt: "Attachment".to_string(),
            kind: AttachmentKind::File,
        },
        SlashCommandKind::Divider => BlockKind::Divider,
    }
}

pub(crate) fn render_slash_menu(
    editor: &BlockEditorState,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !editor.slash_open {
        return None;
    }
    let items = filtered_slash_commands(&editor.slash_filter);
    let mut panel = div()
        .id("editor-slash-menu")
        .w(px(300.))
        .max_h(px(280.))
        .overflow_y_scroll()
        .p(px(6.))
        .rounded(px(10.))
        .bg(p.card)
        .border_1()
        .border_color(p.ring)
        .flex()
        .flex_col()
        .gap(px(2.));

    for (idx, spec) in items.iter().enumerate() {
        let is_sel = idx == editor.slash_selected;
        let kind = spec.kind;
        let label = match locale {
            LocaleMode::Vi => spec.title_vi,
            LocaleMode::En => spec.title_en,
        };
        panel = panel.child(
            div()
                .id(SharedString::from(format!("slash-item-{idx}")))
                .w_full()
                .px(px(8.))
                .py(px(6.))
                .rounded(px(6.))
                .bg(if is_sel {
                    p.selected
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, window, inner_cx| {
                    this.editor_apply_slash_command(kind, window, inner_cx);
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon(spec.icon, 14.0, p.muted_fg))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(label),
                        ),
                )
                .child(pill_chip(spec.hint, p)),
        );
    }

    if items.is_empty() {
        panel = panel.child(
            div()
                .p(px(10.))
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child("No matching blocks."),
        );
    }
    Some(panel.into_any_element())
}
