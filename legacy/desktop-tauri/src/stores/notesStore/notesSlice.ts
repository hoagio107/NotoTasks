import type { StateCreator } from 'zustand';
import { generateId } from '@notoplus/core';
import { db, type FileNode, type NoteMetadata } from '@/api/db';
import { NOTE_SAVE_DEBOUNCE_MS } from '@/constants/timeout';
import { linksIndexService } from '@/services/linksIndexService';
import { searchIndexService } from '@/services/searchIndexService';
import { createNoteMutationActions } from './noteMutationActions';
import {
  cancelPendingNoteOperations,
  flushPendingMetadata,
  noteContentMemoryCache,
  pendingSavesByNoteId,
  scheduleMetadataFlush,
} from './notePersistenceState';
import { extractTagsFromJson, mergeNoteInlineTags } from './noteTagsUtils';
import { createTemplatesActions, migrateLegacyTemplatesInIndex } from './templatesActions';
import type { NotesState } from './types';

const TRASH_RETENTION_MS = 30 * 24 * 60 * 60 * 1000;

export const createNotesSlice: StateCreator<NotesState, [], [], Partial<NotesState>> = (
  set,
  get,
) => ({
  index: null,
  activeNoteContent: null,
  saveStatus: 'saved',
  lastSaved: null,
  isMarkdownEnabled: true,
  noteReloadNonce: 0,

  activeNote: () => {
    const { index, activeNoteId } = get();
    if (!index || !activeNoteId) return null;
    return (
      index.notes.find((n) => n.id === activeNoteId) ??
      index.templates?.find((n) => n.id === activeNoteId) ??
      null
    );
  },

  markActiveNoteSaving: () => {
    if (get().saveStatus !== 'saving') {
      set({ saveStatus: 'saving' });
    }
  },

  loadIndex: async () => {
    const idx = await db.getIndex();
    idx.templates ??= [];

    let hasIndexChanges = await migrateLegacyTemplatesInIndex(idx);
    const now = Date.now();

    const tree = await db.getFolderTree();
    const pathsByNoteId = new Map<string, string>();
    const collectPaths = (nodes: FileNode[]) => {
      for (const node of nodes) {
        if (node.isDir) {
          collectPaths(node.children ?? []);
        } else if (node.noteId) {
          const folderPath = node.path.includes('/')
            ? node.path.slice(0, node.path.lastIndexOf('/'))
            : 'default';
          pathsByNoteId.set(node.noteId, folderPath);
        }
      }
    };
    collectPaths(tree);

    const notesToKeep: NoteMetadata[] = [];
    for (const note of idx.notes) {
      if (note.isTrashed && now - (note.updatedAt || 0) > TRASH_RETENTION_MS) {
        await db.deleteNoteContent(note.id, note.notebookId);
        void linksIndexService.removeNoteFromIndex(note.id);
        hasIndexChanges = true;
      } else {
        const physicalFolder = pathsByNoteId.get(note.id);
        if (physicalFolder && !note.isTemplate && note.notebookId !== physicalFolder) {
          note.notebookId = physicalFolder;
          hasIndexChanges = true;
        }
        notesToKeep.push(note);
      }
    }

    if (hasIndexChanges) {
      idx.notes = notesToKeep;
      await db.saveIndex(idx);
    }

    set({ index: idx });

    searchIndexService
      .buildIndex(idx.notes, (noteId, notebookId) => db.getNoteContent(noteId, notebookId))
      .catch((err) => {
        console.warn('[notesSlice] Background search index build failed:', err);
      });
  },

  createNote: async (notebookId: string, title = 'Untitled Note') => {
    if (!get().index) await get().loadIndex();
    const index = get().index;
    if (!index) return '';

    const now = Date.now();
    const newNote: NoteMetadata = {
      id: generateId(),
      notebookId,
      title,
      createdAt: now,
      updatedAt: now,
    };

    index.notes.push(newNote);
    await db.saveNoteContent(newNote.id, [], notebookId);
    await db.saveIndex(index);
    noteContentMemoryCache.set(newNote.id, []);
    searchIndexService.updateNote(newNote, []);
    set({ index: { ...index, notes: [...index.notes] } });
    return newNote.id;
  },

  createDailyNote: async () => {
    if (!get().index) await get().loadIndex();
    const index = get().index;
    if (!index) return '';

    const today = new Date();
    const pad = (n: number) => String(n).padStart(2, '0');
    const dateTitle = `${today.getFullYear()}-${pad(today.getMonth() + 1)}-${pad(today.getDate())}`;

    const existing = index.notes.find(
      (n) => n.title === dateTitle && !n.isTrashed && !n.isTemplate,
    );
    if (existing) {
      await get().openNote(existing.id);
      return existing.id;
    }

    const notebookId = index.notebooks[0]?.id ?? 'default';
    const now = Date.now();
    const newNote: NoteMetadata = {
      id: generateId(),
      notebookId,
      title: dateTitle,
      createdAt: now,
      updatedAt: now,
      tags: ['daily'],
    };

    index.notes.push(newNote);
    await db.saveNoteContent(newNote.id, [], notebookId);
    await db.saveIndex(index);
    noteContentMemoryCache.set(newNote.id, []);
    searchIndexService.updateNote(newNote, []);
    set({ index: { ...index, notes: [...index.notes] } });
    await get().openNote(newNote.id);
    return newNote.id;
  },

  openNote: async (noteId: string, preferredTabId?: string) => {
    await get().flushPendingNoteSaves();

    const { index, tabs } = get();
    if (!index) return;
    const note = index.notes.find((n) => n.id === noteId);
    const legacyTemplate = index.templates?.find((t) => t.id === noteId);
    const targetMeta = note ?? legacyTemplate;
    if (!targetMeta) return;

    let content = noteContentMemoryCache.get(noteId);
    if (content === undefined) {
      content = legacyTemplate
        ? await db.getTemplateContent(noteId)
        : await db.getNoteContent(noteId, note?.notebookId);
      noteContentMemoryCache.set(noteId, content);
    }

    let resolvedTabs = tabs;
    let resolvedTabId = preferredTabId;
    if (!resolvedTabId) {
      const existingTab = tabs.find((t) => t.noteId === noteId);
      if (existingTab) {
        resolvedTabId = existingTab.id;
      } else {
        resolvedTabId = generateId();
        resolvedTabs = [...tabs, { id: resolvedTabId, type: 'editor', noteId }];
      }
    }

    set((state) => ({
      tabs: resolvedTabs,
      activeTabId: resolvedTabId,
      activeNoteContent: content,
      activeNoteId: noteId,
      currentView: 'editor',
      isReadOnly: Boolean(targetMeta.isLocked),
      saveStatus: 'saved',
      contentRevision: state.contentRevision + 1,
    }));

    const { loadBacklinks } = get();
    if (loadBacklinks) {
      loadBacklinks(noteId).catch((err) => {
        console.warn('[notesSlice] Background backlinks load failed:', err);
      });
    }
  },

  flushPendingNoteSaves: async () => {
    if (pendingSavesByNoteId.size > 0) {
      const entries = Array.from(pendingSavesByNoteId.values());
      pendingSavesByNoteId.clear();
      for (const entry of entries) {
        clearTimeout(entry.timer);
        await entry.flush();
      }
    }
    await flushPendingMetadata(get);
  },

  saveActiveNoteContent: (content: unknown) => {
    const targetNoteId = get().activeNoteId;
    if (!targetNoteId) return;

    noteContentMemoryCache.set(targetNoteId, content);
    set((state) => ({
      saveStatus: 'saving',
      activeNoteContent: state.activeNoteId === targetNoteId ? content : state.activeNoteContent,
      contentRevision: state.contentRevision + 1,
    }));

    const existingPending = pendingSavesByNoteId.get(targetNoteId);
    if (existingPending) {
      clearTimeout(existingPending.timer);
    }

    const persistToDisk = async () => {
      try {
        const currentIndex = get().index;
        if (currentIndex) {
          const note = currentIndex.notes.find((n) => n.id === targetNoteId);
          const legacyTemplate = currentIndex.templates?.find((n) => n.id === targetNoteId);

          if (note) {
            await db.saveNoteContent(targetNoteId, content, note.notebookId);
            note.updatedAt = Date.now();
            mergeNoteInlineTags(note, extractTagsFromJson(content));
            scheduleMetadataFlush(targetNoteId, content, get);
          } else if (legacyTemplate) {
            await db.saveTemplateContent(targetNoteId, content);
            legacyTemplate.updatedAt = Date.now();
            await db.saveIndex(currentIndex);
          }
        }
        if (pendingSavesByNoteId.size === 0) {
          set({ saveStatus: 'saved', lastSaved: Date.now() });
        }
      } catch (error) {
        console.error('Failed to save note:', error);
        set({ saveStatus: 'error' });
      }
    };

    const timer = setTimeout(() => {
      pendingSavesByNoteId.delete(targetNoteId);
      void persistToDisk();
    }, NOTE_SAVE_DEBOUNCE_MS);

    pendingSavesByNoteId.set(targetNoteId, {
      timer,
      content,
      flush: persistToDisk,
    });
  },

  reloadNoteFromDisk: async (noteId: string) => {
    cancelPendingNoteOperations([noteId]);

    const freshIndex = await db.getIndex();
    await migrateLegacyTemplatesInIndex(freshIndex);

    const note = freshIndex.notes.find((n) => n.id === noteId);
    const freshContent = await db.getNoteContent(noteId, note?.notebookId);
    noteContentMemoryCache.set(noteId, freshContent);

    if (note) {
      note.updatedAt = Date.now();
      mergeNoteInlineTags(note, extractTagsFromJson(freshContent));
      await db.saveIndex(freshIndex);
      if (!note.isTrashed && !note.isTemplate) {
        const blocks = Array.isArray(freshContent) ? freshContent : [];
        searchIndexService.updateNote(note, blocks);
        void linksIndexService.rebuildLinksForNote(noteId, blocks);
      }
    }

    set((state) => ({
      index: freshIndex,
      activeNoteContent: state.activeNoteId === noteId ? freshContent : state.activeNoteContent,
      saveStatus: 'saved',
      lastSaved: Date.now(),
      contentRevision: state.contentRevision + 1,
      noteReloadNonce: state.noteReloadNonce + 1,
    }));
  },

  ...createNoteMutationActions(set, get),
  ...createTemplatesActions(set, get),
});
