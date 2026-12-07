import { generateId } from '@notoplus/core';
import { db } from '@/api/db';
import { linksIndexService } from '@/services/linksIndexService';
import { searchIndexService } from '@/services/searchIndexService';
import type { AppTab, NotesState } from './types';

export interface PendingNoteSaveEntry {
  timer: ReturnType<typeof setTimeout>;
  content: unknown;
  flush: () => Promise<void>;
}

export const METADATA_SAVE_COALESCE_MS = 1000;

export const pendingSavesByNoteId = new Map<string, PendingNoteSaveEntry>();
export const noteContentMemoryCache = new Map<string, unknown>();
const pendingMetadataByNoteId = new Map<string, unknown>();
let metadataFlushTimer: ReturnType<typeof setTimeout> | null = null;

type StoreGetter = () => NotesState;
type StoreSetter = (
  partial: Partial<NotesState> | ((state: NotesState) => Partial<NotesState>),
) => void;

export async function flushPendingMetadata(get: StoreGetter): Promise<void> {
  if (metadataFlushTimer !== null) {
    clearTimeout(metadataFlushTimer);
    metadataFlushTimer = null;
  }
  if (pendingMetadataByNoteId.size === 0) return;

  const entries = Array.from(pendingMetadataByNoteId.entries());
  pendingMetadataByNoteId.clear();

  const currentIndex = get().index;
  if (!currentIndex) return;

  await db.saveIndex(currentIndex);

  for (const [noteId, content] of entries) {
    const note = currentIndex.notes.find((n) => n.id === noteId);
    if (!note || note.isTrashed || note.isTemplate) continue;
    const blocks = Array.isArray(content) ? content : [];
    searchIndexService.updateNote(note, blocks);
    void linksIndexService.rebuildLinksForNote(noteId, blocks);
  }
}

export function scheduleMetadataFlush(
  noteId: string,
  content: unknown,
  get: StoreGetter,
): void {
  pendingMetadataByNoteId.set(noteId, content);
  if (metadataFlushTimer !== null) {
    clearTimeout(metadataFlushTimer);
  }
  metadataFlushTimer = setTimeout(() => {
    metadataFlushTimer = null;
    void flushPendingMetadata(get);
  }, METADATA_SAVE_COALESCE_MS);
}

export function cancelPendingNoteOperations(noteIds: Iterable<string>): void {
  for (const id of noteIds) {
    const pendingSave = pendingSavesByNoteId.get(id);
    if (pendingSave) {
      clearTimeout(pendingSave.timer);
      pendingSavesByNoteId.delete(id);
    }
    pendingMetadataByNoteId.delete(id);
    noteContentMemoryCache.delete(id);
  }
}

/**
 * Cancels pending saves, evicts memory cache, removes notes from search & link
 * indexes, and closes/retargets any open editor tabs referencing removed notes.
 */
export function cleanupRemovedNotes(
  get: StoreGetter,
  set: StoreSetter,
  removedNoteIds: Set<string>,
): void {
  if (removedNoteIds.size === 0) return;

  cancelPendingNoteOperations(removedNoteIds);

  for (const id of removedNoteIds) {
    searchIndexService.removeNote(id);
    void linksIndexService.removeNoteFromIndex(id);
  }

  const { tabs, activeTabId, activeNoteId, recentlyClosedTabs, clearTabSession } = get();
  const orphanedTabs = tabs.filter(
    (tab) => tab.type === 'editor' && tab.noteId && removedNoteIds.has(tab.noteId),
  );
  const filteredClosed = recentlyClosedTabs.filter(
    (tab) => !(tab.type === 'editor' && tab.noteId && removedNoteIds.has(tab.noteId)),
  );

  if (orphanedTabs.length === 0) {
    if (activeNoteId && removedNoteIds.has(activeNoteId)) {
      get().goHome();
    }
    if (filteredClosed.length !== recentlyClosedTabs.length) {
      set({ recentlyClosedTabs: filteredClosed });
    }
    return;
  }

  for (const tab of orphanedTabs) {
    clearTabSession(tab.id);
  }

  const survivingTabs = tabs.filter(
    (tab) => !(tab.type === 'editor' && tab.noteId && removedNoteIds.has(tab.noteId)),
  );
  const wasActiveTabOrphaned = orphanedTabs.some((tab) => tab.id === activeTabId);

  if (survivingTabs.length === 0) {
    const homeTab: AppTab = { id: generateId(), type: 'all-docs' };
    set({
      tabs: [homeTab],
      activeTabId: homeTab.id,
      currentView: 'all-docs',
      activeNoteId: null,
      activeNoteContent: null,
      recentlyClosedTabs: filteredClosed,
    });
    void get().syncGroupsToDb();
    return;
  }

  set({
    tabs: survivingTabs,
    recentlyClosedTabs: filteredClosed,
  });
  void get().syncGroupsToDb();

  if (wasActiveTabOrphaned || (activeNoteId && removedNoteIds.has(activeNoteId))) {
    const fallbackTab = survivingTabs[survivingTabs.length - 1];
    void get().switchTab(fallbackTab.id);
  }
}
