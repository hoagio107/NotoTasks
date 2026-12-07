import { generateId } from '@notoplus/core';
import { db, type IndexData, type NoteMetadata } from '@/api/db';
import { linksIndexService } from '@/services/linksIndexService';
import { searchIndexService } from '@/services/searchIndexService';
import { cleanupRemovedNotes, noteContentMemoryCache } from './notePersistenceState';
import { extractTagsFromJson, mergeNoteInlineTags } from './noteTagsUtils';
import type { NotesState } from './types';

type StoreGetter = () => NotesState;
type StoreSetter = (
  partial: Partial<NotesState> | ((state: NotesState) => Partial<NotesState>),
) => void;

/**
 * Unifies any legacy `index.templates` entries into `index.notes` (`isTemplate: true`,
 * `notebookId: 'templates'`) and migrates their disk files to one canonical path.
 */
export async function migrateLegacyTemplatesInIndex(idx: IndexData): Promise<boolean> {
  if (!Array.isArray(idx.templates) || idx.templates.length === 0) {
    idx.templates = [];
    return false;
  }

  for (const legacy of idx.templates) {
    const existing = idx.notes.find((n) => n.id === legacy.id);
    if (!existing) {
      const legacyContent = await db.getTemplateContent(legacy.id);
      await db.saveNoteContent(legacy.id, legacyContent ?? [], 'templates');
      idx.notes.push({
        ...legacy,
        notebookId: 'templates',
        isTemplate: true,
      });
    } else {
      existing.isTemplate = true;
      existing.notebookId = existing.notebookId || 'templates';
    }
    await db.deleteTemplateContent(legacy.id);
  }

  idx.templates = [];
  return true;
}

export function createTemplatesActions(
  set: StoreSetter,
  get: StoreGetter,
): Pick<
  NotesState,
  | 'createTemplate'
  | 'saveAsTemplate'
  | 'createNoteFromTemplate'
  | 'deleteTemplate'
  | 'updateTemplateTitle'
> {
  return {
    createTemplate: async (title = 'Untitled Template') => {
      if (!get().index) {
        await get().loadIndex();
      }
      const currentIndex = get().index;
      if (!currentIndex) throw new Error('Failed to load index');

      const now = Date.now();
      const newTemplate: NoteMetadata = {
        id: generateId(),
        notebookId: 'templates',
        title,
        createdAt: now,
        updatedAt: now,
        isTemplate: true,
      };

      currentIndex.notes.push(newTemplate);
      await db.saveNoteContent(newTemplate.id, [], 'templates');
      await db.saveIndex(currentIndex);
      noteContentMemoryCache.set(newTemplate.id, []);
      set({ index: { ...currentIndex, notes: [...currentIndex.notes] } });
      return newTemplate.id;
    },

    saveAsTemplate: async () => {
      await get().flushPendingNoteSaves();
      const { index, activeNoteContent } = get();
      const currentNote = get().activeNote();
      if (!index || !currentNote) return undefined;

      const sourceContent =
        activeNoteContent ??
        (await db.getNoteContent(currentNote.id, currentNote.notebookId)) ??
        [];
      const clonedContent: unknown = JSON.parse(JSON.stringify(sourceContent));
      const now = Date.now();

      const newTemplate: NoteMetadata = {
        id: generateId(),
        notebookId: 'templates',
        title: `${currentNote.title || 'Untitled Note'} (Template)`,
        createdAt: now,
        updatedAt: now,
        tags: [...(currentNote.tags ?? [])],
        inlineTags: [...(currentNote.inlineTags ?? [])],
        isTemplate: true,
      };

      index.notes.push(newTemplate);
      await db.saveNoteContent(newTemplate.id, clonedContent, 'templates');
      await db.saveIndex(index);
      noteContentMemoryCache.set(newTemplate.id, clonedContent);
      set({ index: { ...index, notes: [...index.notes] } });
      return newTemplate.id;
    },

    createNoteFromTemplate: async (notebookId: string, templateId: string, title = 'New Note') => {
      if (!get().index) {
        await get().loadIndex();
      }
      const currentIndex = get().index;
      if (!currentIndex) return '';

      const templateMeta = currentIndex.notes.find(
        (n) => n.id === templateId && n.isTemplate,
      );
      const rawContent =
        (await db.getNoteContent(templateId, templateMeta?.notebookId ?? 'templates')) ??
        (await db.getTemplateContent(templateId));

      if (!rawContent) {
        throw new Error('Template not found');
      }

      const clonedContent: unknown = JSON.parse(JSON.stringify(rawContent));
      const now = Date.now();
      const newNote: NoteMetadata = {
        id: generateId(),
        notebookId,
        title,
        createdAt: now,
        updatedAt: now,
        tags: templateMeta?.tags ? [...templateMeta.tags] : undefined,
        inlineTags: templateMeta?.inlineTags ? [...templateMeta.inlineTags] : undefined,
      };
      mergeNoteInlineTags(newNote, extractTagsFromJson(clonedContent));

      currentIndex.notes.push(newNote);
      await db.saveNoteContent(newNote.id, clonedContent, notebookId);
      await db.saveIndex(currentIndex);
      noteContentMemoryCache.set(newNote.id, clonedContent);

      const blocks = Array.isArray(clonedContent) ? clonedContent : [];
      searchIndexService.updateNote(newNote, blocks);
      void linksIndexService.rebuildLinksForNote(newNote.id, blocks);

      set({ index: { ...currentIndex, notes: [...currentIndex.notes] } });
      return newNote.id;
    },

    deleteTemplate: async (templateId: string) => {
      const { index } = get();
      if (!index) return;

      const templateMeta =
        index.notes.find((n) => n.id === templateId && n.isTemplate) ??
        index.templates?.find((t) => t.id === templateId);

      index.notes = index.notes.filter((n) => !(n.id === templateId && n.isTemplate));
      index.templates = (index.templates ?? []).filter((t) => t.id !== templateId);

      cleanupRemovedNotes(get, set, new Set([templateId]));
      await db.saveIndex(index);
      await db.deleteNoteContent(templateId, templateMeta?.notebookId ?? 'templates');
      await db.deleteTemplateContent(templateId);

      set({
        index: {
          ...index,
          notes: [...index.notes],
          templates: [...(index.templates ?? [])],
        },
      });
    },

    updateTemplateTitle: async (templateId: string, title: string) => {
      const { index } = get();
      if (!index) return;

      const templateInNotes = index.notes.find((n) => n.id === templateId && n.isTemplate);
      const templateInLegacy = index.templates?.find((t) => t.id === templateId);
      const target = templateInNotes ?? templateInLegacy;
      if (!target) return;

      target.title = title;
      target.updatedAt = Date.now();
      await db.saveIndex(index);
      set({
        index: {
          ...index,
          notes: [...index.notes],
          templates: [...(index.templates ?? [])],
        },
      });
    },
  };
}
