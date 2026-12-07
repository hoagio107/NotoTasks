import { type StateCreator } from 'zustand';
import { type NotesState, type TabGroup, type AppTab } from './types';
import { db } from '@/api/db';

export const createGroupsSlice: StateCreator<NotesState, [], [], Partial<NotesState>> = (set, get) => ({
  groups: [],
  savedGroups: [],

  loadSavedGroups: async () => {
    const saved = await db.getSavedTabGroups();
    set({ savedGroups: saved });
  },

  syncGroupsToDb: async () => {
    const state = get();
    let updatedSavedGroups = [...state.savedGroups];
    let hasChanged = false;

    state.groups.forEach((g) => {
      const groupTabs = state.tabs.filter((t) => t.groupId === g.id);
      const existingIndex = updatedSavedGroups.findIndex((sg) => sg.id === g.id);
      if (existingIndex >= 0) {
        updatedSavedGroups[existingIndex] = {
          ...updatedSavedGroups[existingIndex],
          name: g.name,
          color: g.color,
          tabs: groupTabs,
          updatedAt: Date.now(),
        };
      } else {
        updatedSavedGroups.push({
          id: g.id,
          name: g.name,
          color: g.color,
          tabs: groupTabs,
          updatedAt: Date.now(),
        });
      }
      hasChanged = true;
    });

    const initialLen = updatedSavedGroups.length;
    updatedSavedGroups = updatedSavedGroups.filter((sg) => sg.tabs.length > 0);
    if (updatedSavedGroups.length !== initialLen) {
      hasChanged = true;
    }

    if (hasChanged) {
      set({ savedGroups: updatedSavedGroups });
      
      const emptyGroupIds = state.groups.filter(g => state.tabs.filter(t => t.groupId === g.id).length === 0).map(g => g.id);
      if (emptyGroupIds.length > 0) {
        set(s => ({
          groups: s.groups.filter(g => !emptyGroupIds.includes(g.id))
        }));
      }

      await db.saveSavedTabGroups(updatedSavedGroups);
    }
  },

  createGroup: (name: string, color: string) => {
    const newGroup: TabGroup = { id: crypto.randomUUID(), name, color };
    set(state => ({
      groups: [...state.groups, newGroup]
    }));
    return newGroup.id;
  },

  addTabToGroup: (tabId: string, groupId: string) => {
    set(state => ({
      tabs: state.tabs.map(t => t.id === tabId ? { ...t, groupId } : t)
    }));
    get().syncGroupsToDb();
  },

  removeTabFromGroup: (tabId: string) => {
    set(state => ({
      tabs: state.tabs.map(t => t.id === tabId ? { ...t, groupId: undefined } : t)
    }));
    get().syncGroupsToDb();
  },

  updateGroup: (groupId: string, updates: Partial<TabGroup>) => {
    set(state => ({
      groups: state.groups.map(g => g.id === groupId ? { ...g, ...updates } : g)
    }));
    get().syncGroupsToDb();
  },

  deleteGroup: (groupId: string) => {
    set(state => {
      const newSavedGroups = state.savedGroups.filter(g => g.id !== groupId);
      db.saveSavedTabGroups(newSavedGroups);
      return {
        groups: state.groups.filter(g => g.id !== groupId),
        tabs: state.tabs.map((t: AppTab) => t.groupId === groupId ? { ...t, groupId: undefined } : t),
        savedGroups: newSavedGroups
      };
    });
  },

  destroyGroup: (groupId: string) => {
    set(state => {
      const newSavedGroups = state.savedGroups.filter(g => g.id !== groupId);
      db.saveSavedTabGroups(newSavedGroups);
      return {
        groups: state.groups.filter(g => g.id !== groupId),
        tabs: state.tabs.filter((t: AppTab) => t.groupId !== groupId),
        savedGroups: newSavedGroups
      };
    });
  },

  closeGroup: (groupId: string) => {
    get().syncGroupsToDb().then(() => {
      set((state: NotesState) => ({
        groups: state.groups.filter((g: TabGroup) => g.id !== groupId),
        tabs: state.tabs.filter((t: AppTab) => t.groupId !== groupId)
      }));
    });
  },

  openSavedGroup: (groupId: string) => {
    set((state: NotesState): Partial<NotesState> => {
      const saved = state.savedGroups.find((g) => g.id === groupId);
      if (!saved) return state;
      
      const existingTabIds = new Set(state.tabs.map((t: AppTab) => t.id));
      const tabsToAdd = (saved.tabs as AppTab[]).filter((t: AppTab) => !existingTabIds.has(t.id));
      
      const isGroupOpen = state.groups.some((g: TabGroup) => g.id === groupId);
      
      if (isGroupOpen) {
        return {
          groups: state.groups.map((g: TabGroup) => g.id === groupId ? { ...g, isCollapsed: false } : g),
          tabs: [...state.tabs, ...tabsToAdd]
        };
      } else {
        const newGroup: TabGroup = { id: saved.id, name: saved.name, color: saved.color, isCollapsed: false };
        return {
          groups: [...state.groups, newGroup],
          tabs: [...state.tabs, ...tabsToAdd]
        };
      }
    });
  },

  toggleGroupCollapse: (groupId: string) => {
    set(state => ({
      groups: state.groups.map(g => g.id === groupId ? { ...g, isCollapsed: !g.isCollapsed } : g)
    }));
  },

  moveGroup: (groupId: string, overId: string) => {
    const { tabs } = get();
    const groupTabs = tabs.filter(t => t.groupId === groupId);
    if (groupTabs.length === 0) return;
    
    const newTabs = tabs.filter(t => t.groupId !== groupId);
    const insertIndex = newTabs.findIndex(t => t.id === overId || t.groupId === overId.replace('group-', ''));
    
    if (insertIndex === -1) return;
    
    newTabs.splice(insertIndex, 0, ...groupTabs);
    
    set({ tabs: newTabs });
  }
});
