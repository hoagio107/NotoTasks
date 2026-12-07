import React from 'react';
import {
  Sigma,
  BarChart2,
  Presentation,
  Workflow,
  QrCode,
  Barcode,
  LayoutPanelLeft,
} from 'lucide-react';
import { createReactInlineContentSpec } from '@blocknote/react';

const LANGUAGE_PATTERNS: ReadonlyArray<{ lang: string; pattern: RegExp }> = [
  { lang: 'html', pattern: /^\s*(?:<!doctype html>|<html|<div|<body)/i },
  { lang: 'xml', pattern: /^\s*<\?xml/i },
  { lang: 'css', pattern: /^\s*[.#a-z][\w-]*\s*\{[^}]*\}/i },
  {
    lang: 'python',
    pattern: /^\s*(?:def|class)\s+\w+\s*\(|^\s*import\s+[a-z_]+|^\s*from\s+[a-z_]+\s+import/m,
  },
  {
    lang: 'bash',
    pattern:
      /^\s*#!\/(?:usr\/)?bin\/(?:env\s+)?(?:bash|sh)|^\s*(?:npm|pnpm|yarn|cargo)\s+(?:run|install|add|dev|build)/,
  },
  { lang: 'typescript', pattern: /^\s*(?:interface\s+\w+\s*\{|type\s+\w+\s*=|import\s+type\s+)/ },
  {
    lang: 'javascript',
    pattern:
      /^\s*(?:const|let|var)\s+\w+\s*=\s*(?:async\s+)?(?:function|\()|^\s*function\s+\w+\s*\(|^\s*import\s+.*from\s+['"]/m,
  },
  { lang: 'markdown', pattern: /^\s*(?:#+\s+\w+|\[.+\]\(http|\*\*.*\*\*)/ },
];

export function guessLanguage(text: string): string | undefined {
  if (!text || text.length < 10) return undefined;
  if (/^\s*\{\s*"[\w-]+"\s*:/i.test(text) || /^\s*\[\s*\{\s*"/.test(text)) {
    try {
      JSON.parse(text);
      return 'json';
    } catch {
      return undefined;
    }
  }
  const matched = LANGUAGE_PATTERNS.find((entry) => entry.pattern.test(text));
  return matched?.lang;
}

export function sanitizeContent(content: unknown) {
  if (!Array.isArray(content) || content.length === 0) return undefined;

  const isSlate = content.some(
    (block) =>
      block &&
      typeof block === 'object' &&
      'children' in block &&
      ((block as { type?: string }).type === 'p' || !('id' in block)),
  );

  if (!isSlate) return content;

  return content.map((rawBlock) => {
    const block = rawBlock as {
      type?: string;
      children?: Array<{ text?: string; bold?: boolean }>;
    };
    if (block.type === 'p' || block.type === 'paragraph') {
      return {
        type: 'paragraph',
        content: Array.isArray(block.children)
          ? block.children.map((child) => ({
              type: 'text',
              text: child.text ?? '',
              styles: child.bold ? { bold: true } : {},
            }))
          : [],
      };
    }
    return { type: 'paragraph', content: [] };
  });
}

export const MentionInlineContent = createReactInlineContentSpec(
  {
    type: 'mention',
    propSchema: {
      noteId: { default: '' },
      title: { default: 'Untitled' },
    },
    content: 'none',
  },
  {
    render: (props) => {
      const { noteId, title } = props.inlineContent.props;
      return (
        <mark
          data-mention-id={noteId}
          onClick={(e) => {
            if (!noteId) return;
            e.preventDefault();
            e.stopPropagation();
            window.dispatchEvent(
              new CustomEvent('noto:open-note', { detail: { noteId } }),
            );
          }}
          className="mention-badge inline-flex items-center gap-0.5 px-1.5 rounded text-sm font-medium bg-primary/10 text-primary cursor-pointer select-none no-underline"
        >
          @{title}
        </mark>
      );
    },
  },
);

export const HashtagInlineContent = createReactInlineContentSpec(
  {
    type: 'hashtag',
    propSchema: {
      tag: { default: '' },
    },
    content: 'none',
  },
  {
    render: (props) => (
      <mark
        data-hashtag={props.inlineContent.props.tag}
        className="hashtag-badge inline-flex items-center px-1.5 rounded text-sm font-medium bg-secondary text-secondary-foreground cursor-pointer select-none"
      >
        #{props.inlineContent.props.tag}
      </mark>
    ),
  },
);

export function buildCustomSlashMenuItems(insertSlashCustomBlock: (type: string) => void) {
  return [
    {
      title: 'Math Formula',
      subtext: 'Insert a LaTeX math formula.',
      aliases: ['math', 'latex', 'equation'],
      group: 'Media',
      icon: React.createElement(Sigma, { size: '18' }),
      onItemClick: () => insertSlashCustomBlock('math'),
    },
    {
      title: 'Chart',
      subtext: 'Insert a data chart.',
      aliases: ['chart', 'graph', 'plot'],
      group: 'Media',
      icon: React.createElement(BarChart2, { size: '18' }),
      onItemClick: () => insertSlashCustomBlock('chart'),
    },
    {
      title: 'Whiteboard',
      subtext: 'Insert a drawing whiteboard.',
      aliases: ['whiteboard', 'drawing', 'tldraw'],
      group: 'Media',
      icon: React.createElement(Presentation, { size: '18' }),
      onItemClick: () => insertSlashCustomBlock('whiteboard'),
    },
    {
      title: 'Mermaid Diagram',
      subtext: 'Create a Mermaid diagram.',
      aliases: ['mermaid', 'diagram', 'flowchart'],
      group: 'Media',
      icon: React.createElement(Workflow, { size: '18' }),
      onItemClick: () => insertSlashCustomBlock('mermaid'),
    },
    {
      title: 'QR Code',
      subtext: 'Generate a QR code.',
      aliases: ['qr', 'qrcode'],
      group: 'Media',
      icon: React.createElement(QrCode, { size: '18' }),
      onItemClick: () => insertSlashCustomBlock('qr'),
    },
    {
      title: 'Barcode',
      subtext: 'Generate a barcode.',
      aliases: ['barcode'],
      group: 'Media',
      icon: React.createElement(Barcode, { size: '18' }),
      onItemClick: () => insertSlashCustomBlock('barcode'),
    },
    {
      title: 'Card',
      subtext: 'Insert a stylized card block.',
      aliases: ['card', 'panel'],
      group: 'Formatting',
      icon: React.createElement(LayoutPanelLeft, { size: '18' }),
      onItemClick: () => insertSlashCustomBlock('card'),
    },
  ];
}
