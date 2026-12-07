import type { StateCreator } from 'zustand';
import { generateId } from '@notoplus/core';
import { db, type NoteMetadata } from '@/api/db';
import { linksIndexService } from '@/services/linksIndexService';
import { searchIndexService } from '@/services/searchIndexService';
import { cleanupRemovedNotes, noteContentMemoryCache } from './notePersistenceState';
import { applyManualTagsUpdate } from './noteTagsUtils';
import type { NotesState } from './types';

type SetFn = Parameters<StateCreator<NotesState, [], [], Partial<NotesState>>>[0];
type GetFn = Parameters<StateCreator<NotesState, [], [], Partial<NotesState>>>[1];

export function createNoteMutationActions(set: SetFn, get: GetFn): Partial<NotesState> {
  return {
    updateNoteTitle: async (noteId: string, title: string) => {
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note) return;

      note.title = title;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      searchIndexService.syncNoteMetadata(note);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    updateNoteCoverImage: async (noteId: string, imageId?: string | null) => {
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note) return;

      note.coverImage = imageId || undefined;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    toggleLockActiveNote: async () => {
      const { index, activeNoteId } = get();
      if (!index || !activeNoteId) return;
      const note = index.notes.find((n) => n.id === activeNoteId);
      if (!note) return;

      note.isLocked = !note.isLocked;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      set({
        isReadOnly: Boolean(note.isLocked),
        index: { ...index, notes: [...index.notes] },
      });
    },

    duplicateActiveNote: async (destinationPath?: string) => {
      await get().flushPendingNoteSaves();
      const { index, activeNoteId } = get();
      if (!index || !activeNoteId) return;
      const note = index.notes.find((n) => n.id === activeNoteId);
      if (!note) return;

      const sourceContent = await db.getNoteContent(activeNoteId, note.notebookId);
      const clonedContent: unknown = sourceContent
        ? JSON.parse(JSON.stringify(sourceContent))
        : [];
      const now = Date.now();
      const targetNotebookId = destinationPath !== undefined ? destinationPath : note.notebookId;
      const newNote: NoteMetadata = {
        ...note,
        id: generateId(),
        title: `${note.title} (Copy)`,
        notebookId: targetNotebookId,
        tags: note.tags ? [...note.tags] : undefined,
        inlineTags: note.inlineTags ? [...note.inlineTags] : undefined,
        createdAt: now,
        updatedAt: now,
      };

      index.notes.push(newNote);
      await db.saveNoteContent(newNote.id, clonedContent, targetNotebookId);
      await db.saveIndex(index);
      noteContentMemoryCache.set(newNote.id, clonedContent);

      if (!newNote.isTemplate && !newNote.isTrashed) {
        const blocks = Array.isArray(clonedContent) ? clonedContent : [];
        searchIndexService.updateNote(newNote, blocks);
        void linksIndexService.rebuildLinksForNote(newNote.id, blocks);
      }

      set({ index: { ...index, notes: [...index.notes] } });
      await get().openNote(newNote.id);
    },

    checkIfNoteHasLinks: async (noteId: string) => {
      try {
        const index = await db.getLinksIndex();
        return (index[noteId]?.incoming?.length ?? 0) > 0;
      } catch (err) {
        console.warn('[notesSlice] Failed to inspect incoming links:', err);
        return false;
      }
    },

    trashActiveNote: async () => {
      const { index, activeNoteId } = get();
      if (!index || !activeNoteId) return;
      const note = index.notes.find((n) => n.id === activeNoteId);
      if (!note) return;

      note.isTrashed = true;
      note.updatedAt = Date.now();
      cleanupRemovedNotes(get, set, new Set([activeNoteId]));
      await db.saveIndex(index);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    deleteNote: async (noteId: string) => {
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note) return;

      const previousNotebookId = note.notebookId;
      const wasAlreadyTrashed = Boolean(note.isTrashed);
      if (wasAlreadyTrashed) {
        index.notes = index.notes.filter((n) => n.id !== noteId);
      } else {
        note.isTrashed = true;
        note.updatedAt = Date.now();
      }

      cleanupRemovedNotes(get, set, new Set([noteId]));
      await db.saveIndex(index);
      if (wasAlreadyTrashed) {
        await db.deleteNoteContent(noteId, previousNotebookId);
      }
      set({ index: { ...index, notes: [...index.notes] } });
    },

    restoreNote: async (noteId: string) => {
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note?.isTrashed) return;

      note.isTrashed = false;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      set({ index: { ...index, notes: [...index.notes] } });

      if (!note.isTemplate) {
        try {
          const content = await db.getNoteContent(note.id, note.notebookId);
          const blocks = Array.isArray(content) ? content : [];
          searchIndexService.updateNote(note, blocks);
          void linksIndexService.rebuildLinksForNote(note.id, blocks);
        } catch (err) {
          console.warn(`[notesSlice] Failed to re-index restored note ${noteId}:`, err);
        }
      }
    },

    toggleStarActiveNote: async () => {
      const { index, activeNoteId } = get();
      if (!index || !activeNoteId) return;
      const note = index.notes.find((n) => n.id === activeNoteId);
      if (!note) return;

      note.isFavorite = !note.isFavorite;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    toggleTemplateActiveNote: async () => {
      const { index, activeNoteId } = get();
      if (!index || !activeNoteId) return;
      const note = index.notes.find((n) => n.id === activeNoteId);
      if (!note) return;

      note.isTemplate = !note.isTemplate;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      searchIndexService.syncNoteMetadata(note);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    toggleNoteFavorite: async (noteId: string, isFavorite: boolean) => {
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note) return;

      note.isFavorite = isFavorite;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    moveActiveNote: async (newNotebookId: string) => {
      const { activeNoteId } = get();
      if (!activeNoteId) return;
      await get().moveNoteToFolder(activeNoteId, newNotebookId);
    },

    updateNoteTags: async (noteId: string, tags: string[]) => {
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note) return;

      applyManualTagsUpdate(note, tags);
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      searchIndexService.syncNoteMetadata(note);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    moveNoteToFolder: async (noteId: string, newNotebookId: string) => {
      await get().flushPendingNoteSaves();
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note) return;

      await db.moveNoteFile(noteId, note.notebookId || 'default', newNotebookId);
      note.notebookId = newNotebookId;
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      searchIndexService.syncNoteMetadata(note);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    updateNotebookId: async (oldPath: string, newPath: string) => {
      const { index } = get();
      if (!index) return;
      let isChanged = false;
      for (const note of index.notes) {
        if (note.notebookId === oldPath) {
          note.notebookId = newPath;
          searchIndexService.syncNoteMetadata(note);
          isChanged = true;
        } else if (note.notebookId?.startsWith(`${oldPath}/`)) {
          note.notebookId = note.notebookId.replace(`${oldPath}/`, `${newPath}/`);
          searchIndexService.syncNoteMetadata(note);
          isChanged = true;
        }
      }
      if (isChanged) {
        await db.saveIndex(index);
        set({ index: { ...index, notes: [...index.notes] } });
      }
    },

    updateNoteBulletStyles: async (styles: string[]) => {
      const { index, activeNoteId } = get();
      if (!index || !activeNoteId) return;
      const note = index.notes.find((n) => n.id === activeNoteId);
      if (!note) return;

      note.bulletLevelStyles = [...styles];
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      set({ index: { ...index, notes: [...index.notes] } });
    },

    updateNoteMetadata: async (noteId: string, metadata: Partial<NoteMetadata>) => {
      const { index } = get();
      if (!index) return;
      const note = index.notes.find((n) => n.id === noteId);
      if (!note) return;

      Object.assign(note, metadata);
      note.updatedAt = Date.now();
      await db.saveIndex(index);
      searchIndexService.syncNoteMetadata(note);
      set({ index: { ...index, notes: [...index.notes] } });
    },
  };
}
