import { db, type LinksIndex, type NoteMetadata } from '../api/db';

export interface WikiLinkData {
  noteId: string;
  title: string;
}

/**
 * Recursively walk BlockNote JSON blocks, nested children, inline content,
 * and table rows/cells to collect all outgoing note IDs from `mention`,
 * `wikiLink`, and `card` nodes.
 */
const LINK_NODE_TYPES = new Set(['mention', 'wikiLink', 'card']);
const CHILD_COLLECTION_KEYS = ['rows', 'cells', 'children', 'inlineContent'] as const;

function getLinkedNoteId(obj: Record<string, unknown>): string | null {
  if (!LINK_NODE_TYPES.has(String(obj.type)) || typeof obj.props !== 'object' || obj.props === null) {
    return null;
  }
  const noteId = (obj.props as Record<string, unknown>).noteId;
  return typeof noteId === 'string' && noteId.trim() ? noteId.trim() : null;
}

function extractOutgoingNoteIdsFromBlocks(blocks: unknown[]): string[] {
  const ids: string[] = [];

  function walk(node: unknown): void {
    if (!node || typeof node !== 'object') return;
    if (Array.isArray(node)) {
      for (const child of node) walk(child);
      return;
    }

    const obj = node as Record<string, unknown>;
    const linkedId = getLinkedNoteId(obj);
    if (linkedId) ids.push(linkedId);

    if (obj.content && typeof obj.content === 'object') {
      walk(obj.content);
    }
    for (const key of CHILD_COLLECTION_KEYS) {
      if (Array.isArray(obj[key])) walk(obj[key]);
    }
  }

  for (const block of blocks) walk(block);
  return [...new Set(ids)];
}

export const linksIndexService = {
  extractOutgoingLinks(blocks: unknown[]): string[] {
    return extractOutgoingNoteIdsFromBlocks(blocks);
  },

  async rebuildLinksForNote(noteId: string, blocks: unknown[]): Promise<void> {
    try {
      const index = await db.getLinksIndex();
      const newOutgoing = extractOutgoingNoteIdsFromBlocks(blocks).filter((id) => id !== noteId);
      const oldOutgoing = index[noteId]?.outgoing ?? [];

      const removed = oldOutgoing.filter((id) => !newOutgoing.includes(id));
      for (const targetId of removed) {
        if (index[targetId]) {
          index[targetId].incoming = index[targetId].incoming.filter((id) => id !== noteId);
        }
      }

      const added = newOutgoing.filter((id) => !oldOutgoing.includes(id));
      for (const targetId of added) {
        if (!index[targetId]) {
          index[targetId] = { outgoing: [], incoming: [] };
        }
        if (!index[targetId].incoming.includes(noteId)) {
          index[targetId].incoming.push(noteId);
        }
      }

      index[noteId] = {
        outgoing: newOutgoing,
        incoming: index[noteId]?.incoming ?? [],
      };

      await db.saveLinksIndex(index);
    } catch (err) {
      console.warn(`[linksIndexService] Failed to rebuild links for ${noteId}:`, err);
    }
  },

  async removeNoteFromIndex(noteId: string): Promise<void> {
    try {
      const index = await db.getLinksIndex();
      const outgoing = index[noteId]?.outgoing ?? [];

      for (const targetId of outgoing) {
        if (index[targetId]) {
          index[targetId].incoming = index[targetId].incoming.filter((id) => id !== noteId);
        }
      }

      for (const entry of Object.values(index)) {
        entry.incoming = entry.incoming.filter((id) => id !== noteId);
        entry.outgoing = entry.outgoing.filter((id) => id !== noteId);
      }

      delete index[noteId];
      await db.saveLinksIndex(index);
    } catch (err) {
      console.warn(`[linksIndexService] Failed to remove ${noteId} from links index:`, err);
    }
  },

  async getBacklinksForNote(noteId: string, allNotes: NoteMetadata[]): Promise<NoteMetadata[]> {
    try {
      const index = await db.getLinksIndex();
      const incomingIds = index[noteId]?.incoming ?? [];
      return allNotes.filter(
        (note) => incomingIds.includes(note.id) && !note.isTrashed && !note.isTemplate,
      );
    } catch (err) {
      console.warn(`[linksIndexService] Failed to load backlinks for ${noteId}:`, err);
      return [];
    }
  },

  async getFullIndex(): Promise<LinksIndex> {
    return db.getLinksIndex();
  },
};
