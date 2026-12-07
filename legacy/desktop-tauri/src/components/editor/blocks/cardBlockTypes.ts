import { convertFileSrc } from '@tauri-apps/api/core';
import { db } from '@/api/db';

export type CardStyle =
  | 'vertical-small'
  | 'horizontal-small'
  | 'horizontal-medium'
  | 'horizontal-large'
  | 'featured';

export const CARD_STYLES: { value: CardStyle; label: string }[] = [
  { value: 'vertical-small', label: 'Compact Vertical' },
  { value: 'horizontal-small', label: 'Small Horizontal' },
  { value: 'horizontal-medium', label: 'Medium Horizontal' },
  { value: 'horizontal-large', label: 'Large Horizontal' },
  { value: 'featured', label: 'Featured 3D' },
];

export function extractTextFromBlocks(blocks: Record<string, unknown>[]): string {
  let text = '';
  for (const block of blocks) {
    if (Array.isArray(block.content)) {
      text +=
        block.content
          .map((item: unknown) => {
            if (item && typeof item === 'object' && 'text' in item && typeof item.text === 'string') {
              return item.text;
            }
            return '';
          })
          .join('') + ' ';
    }
    if (Array.isArray(block.children)) {
      text += extractTextFromBlocks(block.children as Record<string, unknown>[]) + ' ';
    }
  }
  return text.trim();
}

interface PreviewNodeRecord {
  type?: unknown;
  text?: unknown;
  props?: Record<string, unknown>;
  content?: unknown;
  children?: unknown;
}

function collectInlineNodeText(rec: PreviewNodeRecord, parts: string[]): void {
  if (rec.type === 'text' && typeof rec.text === 'string') {
    parts.push(rec.text);
    return;
  }
  if (rec.type === 'mention' && typeof rec.props?.title === 'string') {
    parts.push(`@${rec.props.title}`);
    return;
  }
  if (rec.type === 'hashtag' && typeof rec.props?.tag === 'string') {
    parts.push(`#${rec.props.tag}`);
  }
}

function walkTableRows(content: Record<string, unknown>, parts: string[]): void {
  if (!Array.isArray(content.rows)) return;
  for (const row of content.rows) {
    const cells = row && typeof row === 'object' ? (row as { cells?: unknown }).cells : undefined;
    if (Array.isArray(cells)) {
      walkNodeForPreview(cells, parts);
    }
  }
}

function walkNodeContent(content: unknown, parts: string[]): void {
  if (typeof content === 'string') {
    parts.push(content);
    return;
  }
  if (Array.isArray(content)) {
    walkNodeForPreview(content, parts);
    return;
  }
  if (content && typeof content === 'object' && 'rows' in content) {
    walkTableRows(content as Record<string, unknown>, parts);
  }
}

function walkNodeForPreview(node: unknown, parts: string[]): void {
  if (!node || typeof node !== 'object') return;
  if (Array.isArray(node)) {
    for (const child of node) {
      walkNodeForPreview(child, parts);
    }
    return;
  }

  const rec = node as PreviewNodeRecord;
  collectInlineNodeText(rec, parts);
  walkNodeContent(rec.content, parts);
  if (Array.isArray(rec.children)) {
    walkNodeForPreview(rec.children, parts);
  }
}

export function extractPreviewSnippet(fullContent: unknown): string {
  if (typeof fullContent === 'string') {
    return fullContent.replace(/<[^>]*>?/gm, '').trim().slice(0, 200) || 'No content';
  }
  const blocks = Array.isArray(fullContent)
    ? fullContent
    : fullContent && typeof fullContent === 'object' && 'content' in fullContent
      ? (fullContent as { content?: unknown }).content
      : null;

  if (!Array.isArray(blocks)) {
    return 'No content';
  }

  const parts: string[] = [];
  walkNodeForPreview(blocks, parts);
  return parts.join(' ').replace(/\s+/g, ' ').trim().slice(0, 200) || 'No content';
}

export async function resolveCardCoverImageUrl(coverImage?: string): Promise<string | null> {
  if (!coverImage) return null;
  if (
    coverImage.startsWith('http://') ||
    coverImage.startsWith('https://') ||
    coverImage.startsWith('data:') ||
    coverImage.startsWith('asset:') ||
    coverImage.startsWith('blob:')
  ) {
    return coverImage;
  }
  if (coverImage.startsWith('media-')) {
    const mediaUrl = await db.getMediaUrl(coverImage);
    return mediaUrl ?? null;
  }
  return convertFileSrc(coverImage);
}
