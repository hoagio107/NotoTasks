use crate::export::{export_clean_markdown, export_safe_html};
use crate::markdown_codec::{document_to_markdown, markdown_to_document};
use crate::math_svg::render_latex_to_svg;
use crate::model::{
    AttachmentKind, BlockDocument, BlockKind, BlockNode, CalloutTone, InlineSpan,
    parse_inline_markup, spans_to_plain_text,
};
use crate::outline::{extract_backlink_targets, extract_tags, extract_toc};
use crate::transactions::{EditorHistory, EditorTransaction, detect_markdown_shortcut};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn transactions_shortcut_split_and_merge() -> TestResult {
    let mut history = EditorHistory::new(BlockDocument {
        blocks: vec![BlockNode {
            id: "b1".to_string(),
            kind: BlockKind::paragraph("- [ ] Initial **task**"),
            indent: 0,
        }],
    });

    let raw = history.document().blocks[0].kind.editable_text();
    let (kind, prefix_len) = detect_markdown_shortcut(&raw).ok_or("shortcut not detected")?;
    history.apply(EditorTransaction::ConvertBlockKind {
        block_id: "b1".to_string(),
        target_kind: kind,
        stripped_prefix_len: prefix_len,
    })?;
    assert!(matches!(
        history.document().blocks[0].kind,
        BlockKind::CheckItem { checked: false, .. }
    ));

    let b2_id = history.apply(EditorTransaction::SplitBlock {
        block_id: "b1".to_string(),
        byte_offset: 8,
        new_block_id: Some("b2".to_string()),
    })?;
    assert_eq!(b2_id, "b2");
    assert_eq!(history.document().blocks.len(), 2);

    let merged_focus = history.apply(EditorTransaction::MergeWithPrevious {
        block_id: "b2".to_string(),
    })?;
    assert_eq!(merged_focus, "b1");
    assert_eq!(history.document().blocks.len(), 1);
    Ok(())
}

#[test]
fn transactions_move_and_undo_redo_roundtrip() -> TestResult {
    let mut history = EditorHistory::new(BlockDocument {
        blocks: vec![
            BlockNode {
                id: "b1".to_string(),
                kind: BlockKind::paragraph("First"),
                indent: 0,
            },
            BlockNode {
                id: "b2".to_string(),
                kind: BlockKind::paragraph("Second"),
                indent: 0,
            },
        ],
    });

    history.apply(EditorTransaction::MoveBlock {
        from_index: 1,
        to_index: 0,
        new_indent: Some(2),
    })?;
    assert_eq!(history.document().blocks[0].id, "b2");
    assert_eq!(history.document().blocks[0].indent, 2);

    assert!(history.undo().is_some());
    assert_eq!(history.document().blocks[0].id, "b1");
    assert!(history.redo().is_some());
    assert_eq!(history.document().blocks[0].id, "b2");
    assert_eq!(history.document().blocks[0].indent, 2);
    Ok(())
}

#[test]
fn lossless_markdown_codec_preserves_tables_callouts_math_raw_custom_and_crlf() {
    let doc = BlockDocument {
        blocks: vec![
            BlockNode::new(BlockKind::Heading {
                level: 1,
                spans: parse_inline_markup("Kế hoạch [[Rust Core]] #Học_Tập"),
            }),
            BlockNode::new(BlockKind::Callout {
                tone: CalloutTone::Warning,
                title: "Lưu ý".to_string(),
                spans: parse_inline_markup("Giữ nguyên `#tag` và [[Backlink|Bí danh]]"),
            }),
            BlockNode::new(BlockKind::Table {
                headers: vec!["Cột A".to_string(), "Cột B".to_string()],
                rows: vec![vec!["1".to_string(), "2".to_string()]],
            }),
            BlockNode::new(BlockKind::Math {
                latex: "\\frac{a+b}{c}".to_string(),
            }),
            BlockNode::new(BlockKind::Attachment {
                rel_path: "attachments/demo.png".to_string(),
                alt: "Preview".to_string(),
                kind: AttachmentKind::Image,
            }),
            BlockNode::new(BlockKind::RawCustom {
                tag: "mermaid".to_string(),
                payload: "{\"code\":\"graph TD; A-->B;\"}".to_string(),
            }),
            BlockNode::new(BlockKind::Divider),
        ],
    };

    let md = document_to_markdown(&doc);
    let crlf_md = format!("\u{feff}{}", md.replace('\n', "\r\n"));
    let parsed = markdown_to_document(&crlf_md);

    assert!(
        parsed
            .blocks
            .iter()
            .any(|b| matches!(&b.kind, BlockKind::Heading { level: 1, .. }))
    );
    assert!(parsed.blocks.iter().any(|b| matches!(
        &b.kind,
        BlockKind::Callout {
            tone: CalloutTone::Warning,
            ..
        }
    )));
    assert!(parsed.blocks.iter().any(|b| matches!(
        &b.kind,
        BlockKind::Table { headers, rows } if headers.len() == 2 && rows.len() == 1
    )));
    assert!(parsed.blocks.iter().any(|b| matches!(
        &b.kind,
        BlockKind::Math { latex } if latex == "\\frac{a+b}{c}"
    )));
    assert!(parsed.blocks.iter().any(|b| matches!(
        &b.kind,
        BlockKind::Attachment {
            kind: AttachmentKind::Image,
            ..
        }
    )));
    assert!(parsed.blocks.iter().any(|b| matches!(
        &b.kind,
        BlockKind::RawCustom { tag, payload } if tag == "mermaid" && payload.contains("graph TD")
    )));
    assert!(
        parsed
            .blocks
            .iter()
            .any(|b| matches!(b.kind, BlockKind::Divider))
    );

    let toc = extract_toc(&parsed);
    assert_eq!(toc.len(), 1);
    assert_eq!(toc[0].level, 1);

    let links = extract_backlink_targets(&parsed);
    assert!(links.iter().any(|(t, _)| t == "Rust Core"));
    assert!(
        links
            .iter()
            .any(|(t, a)| t == "Backlink" && a.as_deref() == Some("Bí danh"))
    );

    let tags = extract_tags(&parsed);
    assert_eq!(tags, vec!["Học_Tập".to_string()]);
}

#[test]
fn math_svg_renders_deterministically_and_html_export_blocks_xss() {
    let svg1 = render_latex_to_svg("\\frac{x^2 + 1}{\\alpha}");
    let svg2 = render_latex_to_svg("  \\frac{x^2 + 1}{\\alpha}  ");
    assert_eq!(svg1, svg2);
    assert!(svg1.contains("<svg") && svg1.contains("<line") && svg1.contains("α"));

    let doc = BlockDocument {
        blocks: vec![BlockNode::new(BlockKind::Paragraph {
            spans: vec![
                InlineSpan::Text("<script>alert(1)</script>".to_string()),
                InlineSpan::Link {
                    url: "javascript:alert(2)".to_string(),
                    text: "click".to_string(),
                },
            ],
        })],
    };
    let md = export_clean_markdown("Title", &doc);
    assert!(md.starts_with("# Title"));
    let html = export_safe_html("<img src=x onerror=alert(1)>", &doc);
    assert!(!html.contains("<script>"));
    assert!(!html.contains("javascript:"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
}

#[test]
fn markdown_preserves_nested_lists_multiline_quotes_empty_checks_and_file_attachments() {
    let md = "\
- Parent item
  - Nested child

- [ ] 

> [!TIP] Multi
> Line one
> Line two

> Quote A
> Quote B

[spec.pdf](attachments/spec.pdf)

[Docs](https://example.com)
";
    let doc = markdown_to_document(md);
    assert!(doc.blocks.iter().any(|b| {
        b.indent == 0
            && matches!(&b.kind, BlockKind::BulletItem { spans } if spans_to_plain_text(spans) == "Parent item")
    }));
    assert!(doc.blocks.iter().any(|b| {
        b.indent == 1
            && matches!(&b.kind, BlockKind::BulletItem { spans } if spans_to_plain_text(spans) == "Nested child")
    }));
    assert!(doc.blocks.iter().any(|b| {
        matches!(&b.kind, BlockKind::CheckItem { checked: false, spans } if spans.is_empty())
    }));
    assert!(doc.blocks.iter().any(|b| {
        matches!(
            &b.kind,
            BlockKind::Attachment {
                rel_path,
                kind: AttachmentKind::File,
                ..
            } if rel_path == "attachments/spec.pdf"
        )
    }));
    assert!(doc.blocks.iter().any(|b| {
        matches!(&b.kind, BlockKind::Paragraph { spans } if spans.iter().any(|s| matches!(s, InlineSpan::Link { url, .. } if url == "https://example.com")))
    }));

    // Multi-line callout & quote survive serialization -> re-parse cleanly.
    let serialized = document_to_markdown(&doc);
    let reparsed = markdown_to_document(&serialized);
    assert!(reparsed.blocks.iter().any(|b| {
        matches!(&b.kind, BlockKind::Callout { spans, .. } if spans_to_plain_text(spans).contains("Line two"))
    }));
    assert!(reparsed.blocks.iter().any(|b| {
        matches!(&b.kind, BlockKind::Quote { spans } if spans_to_plain_text(spans).contains("Quote B"))
    }));
}

#[test]
fn history_coalesces_consecutive_text_typing_and_restores_focus_block_id() {
    let mut history = EditorHistory::new(BlockDocument {
        blocks: vec![
            BlockNode::new(BlockKind::paragraph("First")),
            BlockNode::new(BlockKind::paragraph("Second")),
        ],
    });
    let second_id = history.document().blocks[1].id.clone();

    assert!(
        history
            .apply_coalesced_text_update(second_id.clone(), BlockKind::paragraph("Second A"))
            .is_ok()
    );
    assert!(
        history
            .apply_coalesced_text_update(second_id.clone(), BlockKind::paragraph("Second AB"))
            .is_ok()
    );
    assert!(
        history
            .apply_coalesced_text_update(second_id.clone(), BlockKind::paragraph("Second ABC"))
            .is_ok()
    );
    assert_eq!(
        history.document().blocks[1].kind.editable_text(),
        "Second ABC"
    );

    // All 3 consecutive keystrokes undo in one step and focus stays on block 1 or restores cleanly.
    let undo_focus = history.undo();
    assert!(undo_focus.is_some());
    assert_eq!(history.document().blocks[1].kind.editable_text(), "Second");
    assert!(!history.can_undo());

    let redo_focus = history.redo();
    assert_eq!(redo_focus.as_deref(), Some(second_id.as_str()));
    assert_eq!(
        history.document().blocks[1].kind.editable_text(),
        "Second ABC"
    );
}

#[test]
fn stress_test_600_blocks_roundtrip_outline_tags_and_undo_redo() -> TestResult {
    let mut blocks = Vec::with_capacity(600);
    for idx in 0..600_usize {
        let node = match idx % 6 {
            0 => BlockNode::new(BlockKind::Heading {
                level: u8::try_from((idx / 6) % 3 + 1).unwrap_or(1),
                spans: parse_inline_markup(&format!("Section {idx} #stress")),
            }),
            1 => BlockNode::new(BlockKind::CheckItem {
                checked: idx % 12 == 1,
                spans: parse_inline_markup(&format!("Checklist task {idx} [[Ref {idx}]]")),
            }),
            2 => BlockNode::new(BlockKind::BulletItem {
                spans: parse_inline_markup(&format!("Bullet item {idx}")),
            }),
            3 => BlockNode::new(BlockKind::Code {
                language: "rust".to_string(),
                content: format!("let x_{idx} = {idx};"),
            }),
            4 => BlockNode::new(BlockKind::Math {
                latex: format!("x_{idx} + \\alpha"),
            }),
            _ => BlockNode::new(BlockKind::paragraph(&format!("Paragraph body {idx}"))),
        };
        blocks.push(node);
    }

    let doc = BlockDocument { blocks };
    assert_eq!(doc.blocks.len(), 600);
    let md = document_to_markdown(&doc);
    let reparsed = markdown_to_document(&md);
    assert_eq!(reparsed.blocks.len(), 600);
    assert_eq!(extract_toc(&reparsed).len(), 100);
    assert_eq!(extract_tags(&reparsed), vec!["stress".to_string()]);

    let mut history = EditorHistory::new(reparsed);
    let target_id = history.document().blocks[550].id.clone();
    let _ = history.apply(EditorTransaction::UpdateBlock {
        block_id: target_id.clone(),
        kind: BlockKind::paragraph("Edited tail block 550"),
        indent: Some(2),
    })?;
    assert_eq!(history.document().blocks[550].indent, 2);
    let undo_id = history.undo();
    assert_eq!(undo_id.as_deref(), Some(target_id.as_str()));
    assert_eq!(history.document().blocks[550].indent, 0);
    let redo_id = history.redo();
    assert_eq!(redo_id.as_deref(), Some(target_id.as_str()));
    assert_eq!(history.document().blocks[550].indent, 2);
    Ok(())
}
