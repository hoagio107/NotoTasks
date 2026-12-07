import { generateId } from '@notoplus/core';
import type {
  BlockNoteBlock,
  BlockNoteInlineNode,
  MobileBlockItem,
  MobileBlockKind,
} from '../types';
import {
  parseMarkupToInlineNodes,
  serializeInlineNodesToMarkup,
} from './blockNoteInline';
import {
  clampHeadingLevel,
  extractPlainTextFromBlocks,
} from './blockNoteInspect';

export {
  countWordsAndChars,
  extractInlineTagsFromBlocks,
  extractOutgoingLinksFromBlocks,
  extractOutlineHeadings,
  extractPlainTextFromBlocks,
} from './blockNoteInspect';

const EDITABLE_TEXT_TYPES = new Set([
  'paragraph',
  'heading',
  'bulletListItem',
  'numberedListItem',
  'checkListItem',
  'quote',
  'codeBlock',
]);

const PRESERVED_PROP_KEYS: Record<string, string> = {
  math: 'latex',
  card: 'title',
  qr: 'data',
  barcode: 'value',
};

function summarizePreservedBlock(block: BlockNoteBlock): string {
  const props = block.props ?? {};
  const directKey = PRESERVED_PROP_KEYS[block.type];
  if (directKey && typeof props[directKey] === 'string') {
    return String(props[directKey]);
  }
  if (block.type === 'mermaid' && typeof props.code === 'string') {
    return props.code.split('\n')[0] ?? 'Mermaid';
  }
  if (block.type === 'table' && block.content && typeof block.content === 'object') {
    const rows = (block.content as { rows?: unknown[] }).rows;
    return `${Array.isArray(rows) ? rows.length : 0} rows`;
  }
  return extractPlainTextFromBlocks([block]).slice(0, 120);
}

function mapEditableTextBlock(
  block: BlockNoteBlock,
  id: string,
  indentLevel: number,
): MobileBlockItem {
  const props = block.props ?? {};
  const inlineNodes = Array.isArray(block.content) ? block.content : [];
  return {
    id,
    kind: block.type as MobileBlockKind,
    text: serializeInlineNodesToMarkup(inlineNodes),
    inlineNodes,
    headingLevel: block.type === 'heading' ? clampHeadingLevel(props.level) : undefined,
    isChecked: block.type === 'checkListItem' ? Boolean(props.checked) : undefined,
    language: block.type === 'codeBlock' ? String(props.language ?? 'text') : undefined,
    indentLevel,
    rawBlock: block,
  };
}

function mapSingleBlockToMobile(block: BlockNoteBlock, indentLevel: number): MobileBlockItem {
  const id = block.id || generateId();
  const props = block.props ?? {};

  if (block.type === 'image') {
    const caption = typeof props.caption === 'string' ? props.caption : '';
    return {
      id,
      kind: 'image',
      text: caption,
      inlineNodes: [],
      imageUrl: typeof props.url === 'string' ? props.url : '',
      caption,
      indentLevel,
      rawBlock: block,
    };
  }
  if (block.type === 'divider' || block.type === 'separator') {
    return { id, kind: 'divider', text: '', inlineNodes: [], indentLevel, rawBlock: block };
  }
  if (EDITABLE_TEXT_TYPES.has(block.type)) {
    return mapEditableTextBlock(block, id, indentLevel);
  }
  return {
    id,
    kind: 'preserved',
    text: '',
    inlineNodes: [],
    indentLevel,
    preservedType: block.type,
    preservedSummary: summarizePreservedBlock(block),
    rawBlock: block,
  };
}

export function blockNoteToMobileBlocks(rawBlocks: unknown): MobileBlockItem[] {
  const blocks = Array.isArray(rawBlocks) ? (rawBlocks as BlockNoteBlock[]) : [];
  const items: MobileBlockItem[] = [];

  function walk(list: BlockNoteBlock[], depth: number): void {
    for (const block of list) {
      if (!block || typeof block !== 'object') continue;
      const mapped = mapSingleBlockToMobile(block, depth);
      items.push(mapped);
      if (
        mapped.kind !== 'preserved' &&
        Array.isArray(block.children) &&
        block.children.length > 0
      ) {
        walk(block.children, Math.min(depth + 1, 4));
      }
    }
  }

  walk(blocks, 0);
  if (items.length === 0) items.push(createEmptyMobileBlock());
  return items;
}

function buildInlineContentForItem(item: MobileBlockItem): BlockNoteInlineNode[] {
  if (item.kind === 'codeBlock') {
    return item.text ? [{ type: 'text', text: item.text, styles: {} }] : [];
  }
  if (item.isDirty || item.inlineNodes.length === 0) {
    return parseMarkupToInlineNodes(item.text);
  }
  return item.inlineNodes;
}

function buildBlockNoteFromMobileItem(item: MobileBlockItem): BlockNoteBlock {
  if (item.kind === 'preserved' && item.rawBlock) return item.rawBlock;
  const baseProps: Record<string, unknown> = { ...(item.rawBlock?.props ?? {}) };

  if (item.kind === 'image') {
    return {
      id: item.id,
      type: 'image',
      props: { ...baseProps, url: item.imageUrl ?? '', caption: item.caption ?? item.text },
      children: [],
    };
  }
  if (item.kind === 'divider') {
    return { id: item.id, type: 'divider', props: baseProps, children: [] };
  }

  if (item.kind === 'heading') baseProps.level = item.headingLevel ?? 1;
  if (item.kind === 'checkListItem') baseProps.checked = Boolean(item.isChecked);
  if (item.kind === 'codeBlock') baseProps.language = item.language ?? 'text';

  return {
    id: item.id,
    type: item.kind,
    props: { backgroundColor: 'default', textColor: 'default', textAlignment: 'left', ...baseProps },
    content: buildInlineContentForItem(item),
    children: [],
  };
}

export function mobileBlocksToBlockNote(items: MobileBlockItem[]): BlockNoteBlock[] {
  const roots: BlockNoteBlock[] = [];
  const stack: Array<{ block: BlockNoteBlock; level: number }> = [];

  for (const item of items) {
    const block = buildBlockNoteFromMobileItem(item);
    const level = Math.max(0, item.indentLevel);

    while (stack.length > 0 && stack[stack.length - 1].level >= level) {
      stack.pop();
    }

    if (stack.length === 0) {
      roots.push(block);
    } else {
      const parent = stack[stack.length - 1].block;
      parent.children = [...(parent.children ?? []), block];
    }

    if (item.kind !== 'preserved') stack.push({ block, level });
  }

  return roots.length > 0 ? roots : [createEmptyBlockNoteParagraph()];
}

export function createEmptyBlockNoteParagraph(): BlockNoteBlock {
  return {
    id: generateId(),
    type: 'paragraph',
    props: { backgroundColor: 'default', textColor: 'default', textAlignment: 'left' },
    content: [],
    children: [],
  };
}

export function createEmptyMobileBlock(
  kind: MobileBlockKind = 'paragraph',
  indentLevel = 0,
): MobileBlockItem {
  return {
    id: generateId(),
    kind,
    text: '',
    inlineNodes: [],
    indentLevel,
    isChecked: kind === 'checkListItem' ? false : undefined,
    headingLevel: kind === 'heading' ? 1 : undefined,
    language: kind === 'codeBlock' ? 'text' : undefined,
    isDirty: true,
  };
}
