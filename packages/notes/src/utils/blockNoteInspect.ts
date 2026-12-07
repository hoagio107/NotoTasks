import { generateId } from '@notoplus/core';
import type { BlockNoteBlock, NoteHeadingOutline } from '../types';
import { extractInlinePlainText } from './blockNoteInline';

const LINK_NODE_TYPES = new Set(['mention', 'wikiLink', 'card']);
const CHILD_COLLECTION_KEYS = ['rows', 'cells', 'children', 'inlineContent'] as const;

export function clampHeadingLevel(raw: unknown): 1 | 2 | 3 {
  const num = Number(raw ?? 1);
  if (num === 2) return 2;
  return num >= 3 ? 3 : 1;
}

function collectNodeTextToken(obj: Record<string, unknown>, parts: string[]): void {
  if (typeof obj.text === 'string' && obj.text) {
    parts.push(obj.text);
  }
  if (typeof obj.props !== 'object' || obj.props === null) return;
  const props = obj.props as Record<string, unknown>;
  if ((obj.type === 'wikiLink' || obj.type === 'mention') && typeof props.title === 'string') {
    parts.push(props.title);
  } else if (obj.type === 'hashtag' && typeof props.tag === 'string') {
    parts.push(`#${props.tag}`);
  } else if (obj.type === 'math' && typeof props.latex === 'string') {
    parts.push(props.latex);
  } else if (obj.type === 'mermaid' && typeof props.code === 'string') {
    parts.push(props.code);
  }
}

export function extractPlainTextFromBlocks(blocks: unknown[]): string {
  const parts: string[] = [];
  function walk(node: unknown): void {
    if (!node || typeof node !== 'object') return;
    if (Array.isArray(node)) {
      for (const child of node) walk(child);
      return;
    }
    const obj = node as Record<string, unknown>;
    collectNodeTextToken(obj, parts);
    if (obj.content && typeof obj.content === 'object') walk(obj.content);
    for (const key of CHILD_COLLECTION_KEYS) {
      if (Array.isArray(obj[key])) walk(obj[key]);
    }
  }
  for (const block of blocks) walk(block);
  return parts.join(' ').replace(/\s+/g, ' ').trim();
}

export function extractOutgoingLinksFromBlocks(blocks: unknown[]): string[] {
  const ids = new Set<string>();
  function walk(node: unknown): void {
    if (!node || typeof node !== 'object') return;
    if (Array.isArray(node)) {
      for (const child of node) walk(child);
      return;
    }
    const obj = node as Record<string, unknown>;
    if (LINK_NODE_TYPES.has(String(obj.type)) && typeof obj.props === 'object' && obj.props !== null) {
      const noteId = (obj.props as Record<string, unknown>).noteId;
      if (typeof noteId === 'string' && noteId.trim()) ids.add(noteId.trim());
    }
    if (obj.content && typeof obj.content === 'object') walk(obj.content);
    for (const key of CHILD_COLLECTION_KEYS) {
      if (Array.isArray(obj[key])) walk(obj[key]);
    }
  }
  for (const block of blocks) walk(block);
  return Array.from(ids);
}

export function extractInlineTagsFromBlocks(blocks: unknown[]): string[] {
  const tags = new Set<string>();
  function walk(node: unknown): void {
    if (!node || typeof node !== 'object') return;
    if (Array.isArray(node)) {
      for (const child of node) walk(child);
      return;
    }
    const obj = node as Record<string, unknown>;
    if (obj.type === 'hashtag' && typeof obj.props === 'object' && obj.props !== null) {
      const tag = (obj.props as Record<string, unknown>).tag;
      if (typeof tag === 'string' && tag.trim()) tags.add(tag.trim().replace(/^#+/, ''));
    }
    if (obj.content && typeof obj.content === 'object') walk(obj.content);
    for (const key of CHILD_COLLECTION_KEYS) {
      if (Array.isArray(obj[key])) walk(obj[key]);
    }
  }
  for (const block of blocks) walk(block);
  return Array.from(tags);
}

export function extractOutlineHeadings(blocks: BlockNoteBlock[]): NoteHeadingOutline[] {
  const headings: NoteHeadingOutline[] = [];
  let flatIdx = 0;

  function pushIfHeading(block: BlockNoteBlock): void {
    if (block.type !== 'heading' || !Array.isArray(block.content)) return;
    const text = extractInlinePlainText(block.content).trim();
    if (!text) return;
    headings.push({
      id: block.id || generateId(),
      level: clampHeadingLevel(block.props?.level),
      text,
      blockIndex: flatIdx,
    });
  }

  function walk(list: BlockNoteBlock[]): void {
    for (const block of list) {
      pushIfHeading(block);
      flatIdx += 1;
      if (Array.isArray(block.children) && block.children.length > 0) {
        walk(block.children);
      }
    }
  }

  walk(blocks);
  return headings;
}

export function countWordsAndChars(blocks: unknown[]): { words: number; chars: number } {
  const plain = extractPlainTextFromBlocks(blocks);
  if (!plain) return { words: 0, chars: 0 };
  const words = plain.split(/\s+/).filter(Boolean).length;
  return { words, chars: plain.length };
}
