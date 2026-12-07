import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { NotesState } from './types';
import { createTabsSlice } from './tabsSlice';
import { createGroupsSlice } from './groupsSlice';
import { createSidebarSlice } from './sidebarSlice';
import { createNotesSlice } from './notesSlice';
import { createUiSlice } from './uiSlice';
import { createLinksSlice } from './linksSlice';
import { createSessionSlice } from './sessionSlice';

export * from './types';

export const useNotesStore = create<NotesState>()(
  subscribeWithSelector((...a) => {
    const state = {
      ...createTabsSlice(...a),
      ...createGroupsSlice(...a),
      ...createSidebarSlice(...a),
      ...createNotesSlice(...a),
      ...createUiSlice(...a),
      ...createLinksSlice(...a),
      ...createSessionSlice(...a),
    };
    return state as NotesState;
  })
);
