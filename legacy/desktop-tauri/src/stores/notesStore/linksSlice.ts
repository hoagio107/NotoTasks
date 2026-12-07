import { type StateCreator } from 'zustand';
import { type NotesState } from './types';
import { type NoteMetadata } from '@/api/db';
import { linksIndexService } from '@/services/linksIndexService';

export const createLinksSlice: StateCreator<NotesState, [], [], Partial<NotesState>> = (set, get) => ({
  backlinks: [],

  loadBacklinks: async (noteId: string) => {
    const { index } = get();
    const allNotes = index?.notes ?? [];
    const backlinks = await linksIndexService.getBacklinksForNote(noteId, allNotes);
    set({ backlinks });
  },
});

// Re-export NoteMetadata for convenience in components
export type { NoteMetadata };
