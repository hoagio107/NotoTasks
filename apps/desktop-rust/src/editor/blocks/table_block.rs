use crate::shell::NotoShell;
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};

pub(crate) fn render_table_block_card(
    block_idx: usize,
    headers: &[String],
    rows: &[Vec<String>],
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut table = div()
        .w_full()
        .rounded(px(8.))
        .border_1()
        .border_color(p.border)
        .bg(p.card)
        .overflow_hidden()
        .flex()
        .flex_col();

    let header_row = div()
        .w_full()
        .bg(p.muted)
        .border_b_1()
        .border_color(p.border)
        .flex()
        .children(headers.iter().map(|h| {
            div()
                .flex_1()
                .min_w(px(0.))
                .px(px(10.))
                .py(px(6.))
                .border_r_1()
                .border_color(p.border)
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.foreground)
                .child(h.clone())
        }));
    table = table.child(header_row);

    for row in rows {
        let mut r_div = div().w_full().border_b_1().border_color(p.border).flex();
        for col_idx in 0..headers.len().max(row.len()) {
            let cell = row.get(col_idx).map_or("", String::as_str);
            r_div = r_div.child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .px(px(10.))
                    .py(px(6.))
                    .border_r_1()
                    .border_color(p.border)
                    .text_size(px(FS_SM))
                    .text_color(p.foreground)
                    .child(if cell.is_empty() { " " } else { cell }.to_string()),
            );
        }
        table = table.child(r_div);
    }

    let footer = div()
        .w_full()
        .px(px(10.))
        .py(px(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .id(SharedString::from(format!("tbl-add-row-{block_idx}")))
                .px(px(8.))
                .py(px(2.))
                .rounded(px(4.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .text_size(px(FS_XS))
                .text_color(p.foreground)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.editor_append_table_row(block_idx, inner_cx);
                }))
                .child("+ Row"),
        )
        .child(
            div()
                .id(SharedString::from(format!("tbl-add-col-{block_idx}")))
                .px(px(8.))
                .py(px(2.))
                .rounded(px(4.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .text_size(px(FS_XS))
                .text_color(p.foreground)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.editor_append_table_col(block_idx, inner_cx);
                }))
                .child("+ Column"),
        );

    table.child(footer).into_any_element()
}
