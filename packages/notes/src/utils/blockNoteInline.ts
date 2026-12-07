import type {
  BlockNoteInlineNode,
  BlockNoteInlineText,
  BlockNoteStyles,
} from '../types';

/**
 * Serialize BlockNote inline nodes to clean Obsidian-style editable inline syntax:
 * - bold: `**text**`
 * - italic: `*text*`
 * - strike: `~~text~~`
 * - inline code: `` `text` ``
 * - link: `[label](href)`
 * - wikiLink / mention: `[[title|noteId]]`
 * - hashtag: `#tag`
 */
function formatStyledText(text: string, styles?: BlockNoteStyles): string {
  if (!text || !styles) return text;
  let out = text;
  if (styles.code) return `\`${out}\``;
  if (styles.bold) out = `**${out}**`;
  if (styles.italic) out = `*${out}*`;
  if (styles.strike) out = `~~${out}~~`;
  return out;
}

function serializeCustomInline(node: Record<string, unknown>): string {
  const props = (node.props ?? {}) as Record<string, unknown>;
  const type = String(node.type ?? '');
  if (type === 'wikiLink' || type === 'mention') {
    const title = typeof props.title === 'string' && props.title ? props.title : 'Note';
    const noteId = typeof props.noteId === 'string' ? props.noteId : '';
    return noteId ? `[[${title}|${noteId}]]` : `[[${title}]]`;
  }
  if (type === 'hashtag') {
    const tag = typeof props.tag === 'string' ? props.tag.replace(/^#+/, '') : '';
    return tag ? `#${tag}` : '';
  }
  if (typeof props.text === 'string') return props.text;
  return '';
}

export function serializeInlineNodesToMarkup(nodes: BlockNoteInlineNode[]): string {
  const parts: string[] = [];
  for (const node of nodes) {
    if (!node || typeof node !== 'object') continue;
    if (node.type === 'text' && 'text' in node && typeof node.text === 'string') {
      parts.push(formatStyledText(node.text, (node as BlockNoteInlineText).styles));
    } else if (node.type === 'link' && 'href' in node && Array.isArray(node.content)) {
      const label = node.content.map((c) => c.text).join('') || String(node.href);
      parts.push(`[${label}](${String(node.href)})`);
    } else {
      parts.push(serializeCustomInline(node as unknown as Record<string, unknown>));
    }
  }
  return parts.join('');
}

export function extractInlinePlainText(nodes: BlockNoteInlineNode[]): string {
  const parts: string[] = [];
  for (const node of nodes) {
    if (!node || typeof node !== 'object') continue;
    if (node.type === 'text' && 'text' in node && typeof node.text === 'string') {
      parts.push(node.text);
    } else if (node.type === 'link' && Array.isArray((node as { content?: unknown }).content)) {
      const content = (node as { content: BlockNoteInlineText[] }).content;
      parts.push(content.map((c) => c.text).join(''));
    } else {
      const props = (node as { props?: Record<string, unknown> }).props ?? {};
      if ((node.type === 'wikiLink' || node.type === 'mention') && typeof props.title === 'string') {
        parts.push(props.title);
      } else if (node.type === 'hashtag' && typeof props.tag === 'string') {
        parts.push(`#${props.tag}`);
      }
    }
  }
  return parts.join('');
}

const INLINE_TOKEN_REGEX =
  /(\[\[([^\]|]+?)(?:\|([^\]]+))?\]\]|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|`([^`]+)`|\*\*([^*]+)\*\*|~~([^~]+)~~|\*([^*]+)\*|(?:^|(?<=\s))#([\p{L}\p{N}_-]+))/gu;

function pushPlainText(nodes: BlockNoteInlineNode[], text: string): void {
  if (!text) return;
  nodes.push({ type: 'text', text, styles: {} });
}

function buildTokenNode(match: RegExpExecArray): BlockNoteInlineNode | null {
  const [, , wikiTitle, wikiId, linkLabel, linkHref, codeTxt, boldTxt, strikeTxt, italicTxt, hashTag] =
    match;
  if (wikiTitle !== undefined) {
    return {
      type: 'wikiLink',
      props: { title: wikiTitle.trim(), noteId: (wikiId ?? '').trim() },
    };
  }
  if (linkLabel !== undefined && linkHref !== undefined) {
    return {
      type: 'link',
      href: linkHref,
      content: [{ type: 'text', text: linkLabel, styles: {} }],
    };
  }
  if (codeTxt !== undefined) return { type: 'text', text: codeTxt, styles: { code: true } };
  if (boldTxt !== undefined) return { type: 'text', text: boldTxt, styles: { bold: true } };
  if (strikeTxt !== undefined) return { type: 'text', text: strikeTxt, styles: { strike: true } };
  if (italicTxt !== undefined) return { type: 'text', text: italicTxt, styles: { italic: true } };
  if (hashTag !== undefined) return { type: 'hashtag', props: { tag: hashTag } };
  return null;
}

/**
 * Parse Obsidian-style inline syntax back into BlockNote inline content nodes.
 */
export function parseMarkupToInlineNodes(markup: string): BlockNoteInlineNode[] {
  if (!markup) return [];
  const nodes: BlockNoteInlineNode[] = [];
  INLINE_TOKEN_REGEX.lastIndex = 0;
  let cursor = 0;
  let match = INLINE_TOKEN_REGEX.exec(markup);

  while (match !== null) {
    if (match.index > cursor) {
      pushPlainText(nodes, markup.slice(cursor, match.index));
    }
    const tokenNode = buildTokenNode(match);
    if (tokenNode) nodes.push(tokenNode);
    cursor = match.index + match[0].length;
    match = INLINE_TOKEN_REGEX.exec(markup);
  }

  if (cursor < markup.length) {
    pushPlainText(nodes, markup.slice(cursor));
  }
  return nodes;
}
