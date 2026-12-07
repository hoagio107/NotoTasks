import type { StateCreator } from 'zustand';
import type { NotesState, TabViewportSession } from './types';

/**
 * Fast non-reactive scroll cache keyed by `tabId`.
 * Avoids triggering Zustand subscribers on 60fps wheel/trackpad scroll events
 * while preserving exact pixel scroll offsets across tab switches & OS window focus.
 */
const tabScrollOffsetCache = new Map<string, number>();

export const createSessionSlice: StateCreator<NotesState, [], [], Partial<NotesState>> = (set, get) => ({
  tabSessions: {},
  contentRevision: 0,

  getTabScrollTop: (tabId: string): number => {
    if (!tabId) return 0;
    const fastValue = tabScrollOffsetCache.get(tabId);
    if (fastValue !== undefined) return fastValue;
    return get().tabSessions[tabId]?.scrollTop ?? 0;
  },

  setTabScrollTop: (tabId: string, scrollTop: number): void => {
    if (!tabId) return;
    const normalized = Math.max(0, Math.round(scrollTop));
    tabScrollOffsetCache.set(tabId, normalized);
  },

  commitTabSession: (tabId: string, patch: Partial<TabViewportSession>): void => {
    if (!tabId) return;
    const prev = get().tabSessions[tabId];
    const currentScroll = patch.scrollTop !== undefined
      ? Math.max(0, Math.round(patch.scrollTop))
      : (tabScrollOffsetCache.get(tabId) ?? prev?.scrollTop ?? 0);

    tabScrollOffsetCache.set(tabId, currentScroll);
    const nextSession: TabViewportSession = {
      scrollTop: currentScroll,
      activeHeadingId: patch.activeHeadingId !== undefined ? patch.activeHeadingId : (prev?.activeHeadingId ?? null),
      updatedAt: Date.now(),
    };

    set((state) => ({
      tabSessions: {
        ...state.tabSessions,
        [tabId]: nextSession,
      },
    }));
  },

  clearTabSession: (tabId: string): void => {
    if (!tabId) return;
    tabScrollOffsetCache.delete(tabId);
    set((state) => {
      if (!(tabId in state.tabSessions)) return state;
      const nextSessions = { ...state.tabSessions };
      delete nextSessions[tabId];
      return { tabSessions: nextSessions };
    });
  },
});

