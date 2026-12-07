use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::theme::{FS_LG, FS_SM, NotoPalette};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::LocaleMode;

fn guide_card(
    icon: &'static str,
    title: &str,
    body: &str,
    badge: &str,
    p: NotoPalette,
) -> AnyElement {
    div()
        .w_full()
        .min_w(px(0.))
        .p(px(14.))
        .rounded(px(10.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(svg_icon(icon, 16.0, p.foreground))
                        .child(heading_text(title.to_string(), p)),
                )
                .child(pill_chip(badge.to_string(), p)),
        )
        .child(
            div()
                .w_full()
                .min_w(px(0.))
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(body.to_string()),
        )
        .into_any_element()
}

pub(crate) fn render_user_guide_view(locale: LocaleMode, p: NotoPalette) -> AnyElement {
    let strings = desktop_strings_for(locale);
    let sections: &[(&str, &str, &str, &str)] = match locale {
        LocaleMode::Vi => &[
            (
                "icons/file-text.svg",
                "Block Editor E4 & Markdown thuần Rust",
                "Gõ '/' ở đầu khối để mở Slash Menu (Tiêu đề, Checklist, Bảng, Code, Công thức Toán LaTeX SVG, Tệp đính kèm). Kéo biểu tượng 6 chấm để sắp xếp lại thứ tự khối.",
                "Ctrl+Z / Ctrl+Y",
            ),
            (
                "icons/search.svg",
                "Tìm kiếm FTS5 Tiếng Việt & Backlinks",
                "Mục lục TOC (H1–H3) và Backlinks [[Tên ghi chú]] cập nhật tức thì ở thanh Inspector bên phải. Tìm kiếm FTS5 hỗ trợ bỏ dấu tiếng Việt.",
                "Ctrl+K",
            ),
            (
                "icons/lock.svg",
                "Nhật ký riêng tư với Argon2id PIN",
                "Mỗi trang nhật ký được lưu thành Markdown tại diary/<id>.md, hiển thị đồng thời Dương lịch + Âm lịch Việt Nam và được khóa bằng mã PIN băm Argon2id cục bộ.",
                "Local Privacy",
            ),
            (
                "icons/refresh.svg",
                "Lưu trữ Local-First & Đồng bộ thủ công",
                "Tất cả thay đổi được ghi nguyên tử xuống Local Vault. Hệ thống chỉ đồng bộ Google Drive & Google Tasks khi bạn nhấn Đồng bộ hoặc Ctrl + Shift + S.",
                "Ctrl+Shift+S",
            ),
        ],
        LocaleMode::En => &[
            (
                "icons/file-text.svg",
                "Pure-Rust Block Editor E4 & Markdown",
                "Type '/' at the start of any block for the Slash Menu (Headings, Checklists, Tables, Code, LaTeX SVG Math, Attachments). Drag the grip handle to reorder blocks.",
                "Ctrl+Z / Ctrl+Y",
            ),
            (
                "icons/search.svg",
                "SQLite FTS5 Search & Live Backlinks",
                "Live TOC (H1–H3) and incoming [[WikiLink]] backlinks appear in the right inspector. Full-text search matches Vietnamese with or without diacritics.",
                "Ctrl+K",
            ),
            (
                "icons/lock.svg",
                "Private Diary Protected by Argon2id PIN",
                "Diary entries are saved atomically in diary/<id>.md with Solar + Vietnamese Lunar dates and locked behind a salted Argon2id local PIN.",
                "Local Privacy",
            ),
            (
                "icons/refresh.svg",
                "Local-First Storage & Manual Sync",
                "Notes, tasks, and attachments stay offline-first on disk. Google Drive and Google Tasks sync only when triggered manually via Sync Now or Ctrl + Shift + S.",
                "Ctrl+Shift+S",
            ),
        ],
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(FS_LG + 2.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(p.foreground)
                        .child(strings.guide_heading),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.muted_fg)
                        .child(strings.guide_subtitle),
                ),
        )
        .children(
            sections
                .iter()
                .map(|(icon, title, body, badge)| guide_card(icon, title, body, badge, p)),
        )
        .into_any_element()
}
