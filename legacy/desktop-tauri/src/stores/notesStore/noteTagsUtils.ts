import type { NoteMetadata } from '@/api/db';

function normalizeTagValue(raw: string): string {
  return raw.trim().replace(/^#+/, '').trim();
}

/**
 * Recursively walk BlockNote blocks, nested children, inline content,
 * and table rows/cells to extract inline `#hashtag` tags (plus legacy `tagBlock`).
 */
const TAG_CHILD_KEYS = ['rows', 'cells', 'children', 'inlineContent'] as const;

function readRawTagFromNode(obj: Record<string, unknown>): string | null {
  if (obj.type === 'hashtag' && typeof obj.props === 'object' && obj.props !== null) {
    const tag = (obj.props as Record<string, unknown>).tag;
    return typeof tag === 'string' ? tag : null;
  }
  if (obj.type === 'tagBlock' && typeof obj.attrs === 'object' && obj.attrs !== null) {
    const label = (obj.attrs as Record<string, unknown>).label;
    return typeof label === 'string' ? label : null;
  }
  return null;
}

export function extractTagsFromJson(node: unknown): string[] {
  const tags = new Set<string>();

  function traverse(current: unknown): void {
    if (!current || typeof current !== 'object') return;
    if (Array.isArray(current)) {
      for (const child of current) traverse(child);
      return;
    }

    const obj = current as Record<string, unknown>;
    const rawTag = readRawTagFromNode(obj);
    if (rawTag) {
      const cleaned = normalizeTagValue(rawTag);
      if (cleaned) tags.add(cleaned);
    }

    if (obj.content && typeof obj.content === 'object') {
      traverse(obj.content);
    }
    for (const key of TAG_CHILD_KEYS) {
      if (Array.isArray(obj[key])) traverse(obj[key]);
    }
  }

  traverse(node);
  return Array.from(tags);
}

/**
 * Merge newly extracted inline `#hashtag`s into `note.tags` without wiping
 * manual tags added via `SidebarInfoTab`.
 */
export function mergeNoteInlineTags(note: NoteMetadata, nextInlineTags: string[]): void {
  const previousInlineSet = new Set(note.inlineTags ?? []);
  const preservedManualTags = (note.tags ?? []).filter((tag) => !previousInlineSet.has(tag));
  note.inlineTags = nextInlineTags;
  note.tags = Array.from(new Set([...preservedManualTags, ...nextInlineTags]));
}

/**
 * Apply manual tag edits from `SidebarInfoTab`, keeping `inlineTags` in sync
 * if the user explicitly removed an inline tag from the tag list.
 */
export function applyManualTagsUpdate(note: NoteMetadata, nextTags: string[]): void {
  const deduped = Array.from(
    new Set(nextTags.map(normalizeTagValue).filter(Boolean)),
  );
  const nextSet = new Set(deduped);
  note.tags = deduped;
  if (note.inlineTags) {
    note.inlineTags = note.inlineTags.filter((tag) => nextSet.has(tag));
  }
}
