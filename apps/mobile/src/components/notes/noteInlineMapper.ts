import {
  parseMarkupToInlineNodes,
  type BlockNoteInlineNode,
  type BlockNoteInlineText,
  type MobileBlockItem,
} from '@notoplus/notes';
import type { RichInlineSegment } from '@/components/ui';

function mapCustomNodeToSegment(
  node: Record<string, unknown>,
  key: string,
): RichInlineSegment | null {
  const type = String(node.type ?? '');
  const props = (node.props ?? {}) as Record<string, unknown>;
  if (type === 'wikiLink' || type === 'mention') {
    const title = typeof props.title === 'string' && props.title ? props.title : 'Note';
    const noteId = typeof props.noteId === 'string' ? props.noteId : '';
    return { key, kind: 'wikiLink', text: title, noteId };
  }
  if (type === 'hashtag') {
    const tag = typeof props.tag === 'string' ? props.tag.replace(/^#+/, '') : '';
    return tag ? { key, kind: 'hashtag', text: `#${tag}`, tag } : null;
  }
  if (typeof props.text === 'string' && props.text) {
    return { key, kind: 'text', text: props.text };
  }
  return null;
}

function mapSingleInlineNode(
  node: BlockNoteInlineNode,
  key: string,
): RichInlineSegment | null {
  if (!node || typeof node !== 'object') return null;
  if (node.type === 'text' && 'text' in node && typeof node.text === 'string') {
    const textNode = node as BlockNoteInlineText;
    return {
      key,
      kind: 'text',
      text: textNode.text,
      isBold: Boolean(textNode.styles?.bold),
      isItalic: Boolean(textNode.styles?.italic),
      isUnderline: Boolean(textNode.styles?.underline),
      isStrike: Boolean(textNode.styles?.strike),
      isCode: Boolean(textNode.styles?.code),
    };
  }
  if (node.type === 'link' && 'href' in node && Array.isArray(node.content)) {
    const label = node.content.map((c) => c.text).join('') || String(node.href);
    return { key, kind: 'link', text: label, href: String(node.href) };
  }
  return mapCustomNodeToSegment(node as unknown as Record<string, unknown>, key);
}

export function blockItemToRichSegments(item: MobileBlockItem): RichInlineSegment[] {
  const nodes: BlockNoteInlineNode[] =
    item.isDirty || item.inlineNodes.length === 0
      ? parseMarkupToInlineNodes(item.text)
      : item.inlineNodes;

  const segments: RichInlineSegment[] = [];
  nodes.forEach((node, idx) => {
    const seg = mapSingleInlineNode(node, `${item.id}-${idx}`);
    if (seg) segments.push(seg);
  });
  return segments;
}

export function collectAllFolderPaths(
  tree: ReadonlyArray<{ path: string; isDir: boolean; children?: ReadonlyArray<{ path: string; isDir: boolean; children?: unknown[] }> }>,
): string[] {
  const out: string[] = [];
  function walk(nodes: ReadonlyArray<{ path: string; isDir: boolean; children?: unknown[] }>): void {
    for (const node of nodes) {
      if (node.isDir) {
        out.push(node.path);
        if (Array.isArray(node.children)) {
          walk(node.children as ReadonlyArray<{ path: string; isDir: boolean; children?: unknown[] }>);
        }
      }
    }
  }
  walk(tree as ReadonlyArray<{ path: string; isDir: boolean; children?: unknown[] }>);
  return out;
}
