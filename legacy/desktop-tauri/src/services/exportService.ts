/**
 * exportService.ts
 *
 * Converts BlockNote JSON content to Markdown, plain text, or HTML.
 * Designed to run purely in-memory — no native filesystem dependency.
 *
 * Usage:
 *   exportService.toMarkdown(blocks, noteTitle)  → string
 *   exportService.toPlainText(blocks)             → string
 *   exportService.downloadFile(content, fileName, mimeType) → triggers browser download
 */

// ─── Types ────────────────────────────────────────────────────────────────────
import { isTauri } from '@tauri-apps/api/core';

type Block = Record<string, unknown>;
type Inline = Record<string, unknown>;

// ─── Inline content → Markdown ───────────────────────────────────────────────

function formatStyledText(obj: Inline): string {
  let text = typeof obj.text === 'string' ? obj.text : '';
  const styles = (obj.styles as Record<string, unknown>) ?? {};
  if (styles.bold) text = `**${text}**`;
  if (styles.italic) text = `*${text}*`;
  if (styles.strike) text = `~~${text}~~`;
  if (styles.code) text = `\`${text}\``;
  return text;
}

function inlineToMarkdown(inline: unknown): string {
  if (!inline || typeof inline !== 'object') return '';
  const obj = inline as Inline;
  if (obj.type === 'text') return formatStyledText(obj);
  if (obj.type === 'wikiLink') {
    const props = (obj.props as Record<string, unknown>) ?? {};
    const title = typeof props.noteTitle === 'string' ? props.noteTitle : 'link';
    return `[[${title}]]`;
  }
  if (obj.type === 'link') {
    const href = typeof obj.href === 'string' ? obj.href : '#';
    const content = Array.isArray(obj.content) ? obj.content.map(inlineToMarkdown).join('') : href;
    return `[${content}](${href})`;
  }
  return Array.isArray(obj.content) ? obj.content.map(inlineToMarkdown).join('') : '';
}

function inlineListToMarkdown(content: unknown): string {
  if (!Array.isArray(content)) return '';
  return content.map(inlineToMarkdown).join('');
}

function tableBlockToMarkdown(props: Record<string, unknown>): string {
  const rows = Array.isArray(props.rows) ? (props.rows as unknown[][]) : [];
  if (rows.length === 0) return '';
  const headerRow = rows[0] as Block[];
  const headerCells = headerRow.map((cell) => inlineListToMarkdown((cell as Block).content));
  const separator = headerCells.map(() => '---');
  const bodyRows = rows.slice(1).map((row) => {
    const cells = (row as Block[]).map((cell) => inlineListToMarkdown((cell as Block).content));
    return `| ${cells.join(' | ')} |`;
  });
  return [`| ${headerCells.join(' | ')} |`, `| ${separator.join(' | ')} |`, ...bodyRows].join('\n');
}

function appendChildren(base: string, childText: string, childPrefix = '\n'): string {
  return childText ? `${base}${childPrefix}${childText}` : base;
}

// ─── Block → Markdown ────────────────────────────────────────────────────────

type BlockFormatter = (
  indent: string,
  text: string,
  childText: string,
  props: Record<string, unknown>,
) => string;

const BLOCK_FORMATTERS: Record<string, BlockFormatter> = {
  heading: (indent, text, childText, props) => {
    const level = typeof props.level === 'number' ? props.level : 1;
    return appendChildren(`${indent}${'#'.repeat(Math.min(level, 6))} ${text}`, childText);
  },
  paragraph: (indent, text, childText) => appendChildren(`${indent}${text}`, childText),
  bulletListItem: (indent, text, childText) => appendChildren(`${indent}- ${text}`, childText),
  numberedListItem: (indent, text, childText, props) => {
    const num = typeof props.start === 'number' ? props.start : 1;
    return appendChildren(`${indent}${num}. ${text}`, childText);
  },
  checkListItem: (indent, text, childText, props) =>
    appendChildren(`${indent}- [${props.checked === true ? 'x' : ' '}] ${text}`, childText),
  codeBlock: (indent, text, _childText, props) => {
    const lang = typeof props.language === 'string' ? props.language : '';
    return `${indent}\`\`\`${lang}\n${text}\n${indent}\`\`\``;
  },
  blockquote: (indent, text, childText) => appendChildren(`${indent}> ${text}`, childText, '\n> '),
  table: (_indent, _text, _childText, props) => tableBlockToMarkdown(props),
  image: (indent, _text, _childText, props) => {
    const url = typeof props.url === 'string' ? props.url : '';
    const alt = typeof props.caption === 'string' ? props.caption : 'image';
    return `${indent}![${alt}](${url})`;
  },
};

function blockToMarkdown(block: Block, depth = 0): string {
  const indent = '  '.repeat(depth);
  const type = block.type as string;
  const props = (block.props as Record<string, unknown>) ?? {};
  const text = inlineListToMarkdown(block.content);
  const children = Array.isArray(block.children) ? (block.children as Block[]) : [];
  const childText = children.map((c) => blockToMarkdown(c, depth + 1)).join('\n');
  const formatter = BLOCK_FORMATTERS[type];
  return formatter ? formatter(indent, text, childText, props) : text ? `${indent}${text}` : '';
}

// ─── Block → Plain text ───────────────────────────────────────────────────────

function inlineToPlainText(inline: unknown): string {
  if (!inline || typeof inline !== 'object') return '';
  const obj = inline as Inline;
  if (obj.type === 'text') return typeof obj.text === 'string' ? obj.text : '';
  if (obj.type === 'wikiLink') {
    const props = (obj.props as Record<string, unknown>) ?? {};
    return typeof props.noteTitle === 'string' ? props.noteTitle : '';
  }
  if (Array.isArray(obj.content)) return obj.content.map(inlineToPlainText).join('');
  return '';
}

function blockToPlainText(block: Block, depth = 0): string {
  const indent = '  '.repeat(depth);
  const content = block.content;
  const children = Array.isArray(block.children) ? (block.children as Block[]) : [];
  const text = Array.isArray(content) ? content.map(inlineToPlainText).join('') : '';
  const childText = children.map((c) => blockToPlainText(c, depth + 1)).join('\n');
  return `${indent}${text}${childText ? '\n' + childText : ''}`;
}

// ─── Service ─────────────────────────────────────────────────────────────────

export const exportService = {
  /**
   * Convert BlockNote JSON blocks to Markdown string.
   */
  toMarkdown(blocks: unknown[], title?: string): string {
    if (!Array.isArray(blocks)) return '';
    const body = (blocks as Block[])
      .map((b) => blockToMarkdown(b, 0))
      .filter(Boolean)
      .join('\n\n');
    return title ? `# ${title}\n\n${body}` : body;
  },

  /**
   * Convert BlockNote JSON blocks to plain text (no Markdown syntax).
   */
  toPlainText(blocks: unknown[]): string {
    if (!Array.isArray(blocks)) return '';
    return (blocks as Block[])
      .map((b) => blockToPlainText(b, 0))
      .filter(Boolean)
      .join('\n');
  },

  /**
   * Trigger a browser-native file download or a Tauri save dialog.
   */
  async downloadFile(content: string, fileName: string, mimeType: string): Promise<void> {
    if (isTauri()) {
      try {
        const { save } = await import('@tauri-apps/plugin-dialog');
        const { writeTextFile } = await import('@tauri-apps/plugin-fs');

        const filePath = await save({
          defaultPath: fileName,
          filters: [
            {
              name: mimeType === 'text/markdown' ? 'Markdown' : 'Text',
              extensions: [mimeType === 'text/markdown' ? 'md' : 'txt'],
            }
          ]
        });

        if (filePath) {
          await writeTextFile(filePath, content);
        } else {
          // User cancelled
          throw new Error('User cancelled save dialog');
        }
        return; // Success, don't fall back
      } catch (e) {
        // Tauri save failed or was cancelled
        if (e instanceof Error && e.message === 'User cancelled save dialog') {
          throw e; // Rethrow so the caller knows it was cancelled and doesn't show success toast
        }
        // If it failed for another reason, we could fall back, but usually we just want to throw
        throw e;
      }
    }

    // Fallback to browser download
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = fileName;
    a.click();
    URL.revokeObjectURL(url);
  },
};
