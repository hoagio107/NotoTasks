/**
 * searchIndexService.ts
 *
 * Manages a Fuse.js full-text search index over all live notes.
 */
import Fuse, { type IFuseOptions, type FuseResultMatch } from 'fuse.js';
import type { NoteMetadata } from '../api/db';

export interface SearchDocument {
  id: string;
  title: string;
  plainText: string;
  tags: string[];
  notebookId: string;
  updatedAt: number;
}

export interface SearchResult {
  item: SearchDocument;
  score: number;
  matches?: readonly FuseResultMatch[];
}

const SEARCH_CHILD_KEYS = ['rows', 'cells', 'children', 'inlineContent'] as const;

function collectNodeTextToken(obj: Record<string, unknown>, parts: string[]): void {
  if (typeof obj.text === 'string' && obj.text) {
    parts.push(obj.text);
  }
  if (typeof obj.props !== 'object' || obj.props === null) return;
  const props = obj.props as Record<string, unknown>;
  if ((obj.type === 'wikiLink' || obj.type === 'mention') && typeof props.title === 'string' && props.title) {
    parts.push(props.title);
  } else if (obj.type === 'hashtag' && typeof props.tag === 'string' && props.tag) {
    parts.push(`#${props.tag}`);
  }
}

function extractTextFromBlocks(blocks: unknown[]): string {
  const parts: string[] = [];

  function walk(node: unknown): void {
    if (!node || typeof node !== 'object') return;
    if (Array.isArray(node)) {
      for (const child of node) walk(child);
      return;
    }

    const obj = node as Record<string, unknown>;
    collectNodeTextToken(obj, parts);

    if (obj.content && typeof obj.content === 'object') {
      walk(obj.content);
    }
    for (const key of SEARCH_CHILD_KEYS) {
      if (Array.isArray(obj[key])) walk(obj[key]);
    }
  }

  for (const block of blocks) walk(block);
  return parts.join(' ').replace(/\s+/g, ' ').trim();
}

const FUSE_OPTIONS: IFuseOptions<SearchDocument> = {
  keys: [
    { name: 'title', weight: 3 },
    { name: 'tags', weight: 2 },
    { name: 'plainText', weight: 1 },
  ],
  includeScore: true,
  includeMatches: true,
  threshold: 0.35,
  minMatchCharLength: 1,
  useExtendedSearch: false,
  ignoreLocation: true,
  ignoreDiacritics: true,
};

class SearchIndexService {
  private documents: Map<string, SearchDocument> = new Map();
  private fuse: Fuse<SearchDocument> = new Fuse([], FUSE_OPTIONS);

  private rebuildFuse(): void {
    this.fuse = new Fuse(Array.from(this.documents.values()), FUSE_OPTIONS);
  }

  async buildIndex(
    notes: NoteMetadata[],
    loadContent: (noteId: string, notebookId?: string) => Promise<unknown>,
  ): Promise<void> {
    this.documents.clear();

    const liveNotes = notes.filter((n) => !n.isTrashed && !n.isTemplate);
    const chunks: NoteMetadata[][] = [];
    for (let i = 0; i < liveNotes.length; i += 10) {
      chunks.push(liveNotes.slice(i, i + 10));
    }

    for (const chunk of chunks) {
      await Promise.all(
        chunk.map(async (note) => {
          try {
            const content = await loadContent(note.id, note.notebookId);
            const blocks = Array.isArray(content) ? content : [];
            this.documents.set(note.id, {
              id: note.id,
              title: note.title || 'Untitled',
              plainText: extractTextFromBlocks(blocks),
              tags: note.tags ?? [],
              notebookId: note.notebookId,
              updatedAt: note.updatedAt,
            });
          } catch (err) {
            console.warn(`[searchIndexService] Skipping note ${note.id} during index build:`, err);
          }
        }),
      );
    }

    this.rebuildFuse();
  }

  updateNote(note: NoteMetadata, blocks: unknown[]): void {
    if (note.isTrashed || note.isTemplate) {
      this.removeNote(note.id);
      return;
    }

    this.documents.set(note.id, {
      id: note.id,
      title: note.title || 'Untitled',
      plainText: extractTextFromBlocks(blocks),
      tags: note.tags ?? [],
      notebookId: note.notebookId,
      updatedAt: note.updatedAt,
    });
    this.rebuildFuse();
  }

  syncNoteMetadata(note: NoteMetadata): void {
    if (note.isTrashed || note.isTemplate) {
      this.removeNote(note.id);
      return;
    }
    const existing = this.documents.get(note.id);
    this.documents.set(note.id, {
      id: note.id,
      title: note.title || 'Untitled',
      plainText: existing?.plainText ?? '',
      tags: note.tags ?? [],
      notebookId: note.notebookId,
      updatedAt: note.updatedAt,
    });
    this.rebuildFuse();
  }

  removeNote(noteId: string): void {
    if (this.documents.delete(noteId)) {
      this.rebuildFuse();
    }
  }

  search(query: string, limit = 20): SearchResult[] {
    if (!query.trim()) {
      const recent = Array.from(this.documents.values())
        .sort((a, b) => b.updatedAt - a.updatedAt)
        .slice(0, limit);
      return recent.map((item) => ({ item, score: 0 }));
    }

    return this.fuse.search(query, { limit }).map((r) => ({
      item: r.item,
      score: r.score ?? 0,
      matches: r.matches,
    }));
  }

  get isReady(): boolean {
    return this.documents.size > 0;
  }

  get size(): number {
    return this.documents.size;
  }
}

export const searchIndexService = new SearchIndexService();
