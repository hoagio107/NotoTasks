import { type StateCreator } from 'zustand';
import { type NotesState, type AppTab } from './types';

export const createTabsSlice: StateCreator<NotesState, [], [], Partial<NotesState>> = (set, get) => ({
  tabs: [{ id: 'home', type: 'all-docs' }],
  activeTabId: 'home',
  currentView: 'all-docs',
  filterMode: 'all',
  selectedFolderPath: null,
  recentlyClosedTabs: [],
  activeNoteId: null,

  setCurrentView: (view) => set({ currentView: view }),

  switchTab: async (tabId: string) => {
    const tab = get().tabs.find(t => t.id === tabId);
    if (!tab) return;

    await get().flushPendingNoteSaves();

    if (tab.type === 'all-docs') {
      set({
        activeTabId: tabId,
        currentView: 'all-docs',
        filterMode: 'all',
        selectedFolderPath: null,
        activeNoteId: null,
        activeNoteContent: null,
      });
    } else if (tab.type === 'editor' && tab.noteId) {
      await get().openNote(tab.noteId, tabId);
    } else if (tab.type === 'tasks') {
      set({
        activeTabId: tabId,
        currentView: 'tasks',
        filterMode: 'all',
        selectedFolderPath: null,
        activeNoteId: null,
        activeNoteContent: null,
      });
    } else if (tab.type === 'diary') {
      set({
        activeTabId: tabId,
        currentView: 'diary',
        filterMode: 'all',
        selectedFolderPath: null,
        activeNoteId: null,
        activeNoteContent: null,
      });
    }
  },

  closeTab: (tabId: string) => {
    void get().flushPendingNoteSaves();
    get().clearTabSession(tabId);
    const { tabs, activeTabId, recentlyClosedTabs } = get();
    const index = tabs.findIndex(t => t.id === tabId);
    if (index === -1) return;
    
    const closedTab = { ...tabs[index], closedAt: Date.now() };
    const newTabs = [...tabs];
    newTabs.splice(index, 1);
    
    set({ 
      tabs: newTabs,
      recentlyClosedTabs: [closedTab, ...recentlyClosedTabs].slice(0, 20)
    });
    
    get().syncGroupsToDb();
    
    if (newTabs.length === 0) {
      get().goHome();
    } else if (activeTabId === tabId) {
      const nextTab = newTabs[Math.max(0, index - 1)];
      get().switchTab(nextTab.id);
    }
  },

  closeOtherTabs: (keepTabId: string) => {
    const tabsToRemove = get().tabs.filter(t => t.id !== keepTabId);
    tabsToRemove.forEach(t => get().closeTab(t.id));
  },

  closeAllTabs: () => {
    if (get().tabs.length === 1 && get().tabs[0].type === 'all-docs') return;
    const allTabs = [...get().tabs];
    allTabs.forEach(t => get().closeTab(t.id));
  },

  openNewHomeTab: () => {
    const newHomeTab: AppTab = { id: crypto.randomUUID(), type: 'all-docs' };
    set({
      tabs: [...get().tabs, newHomeTab],
      activeTabId: newHomeTab.id,
      currentView: 'all-docs',
      filterMode: 'all',
      selectedFolderPath: null,
      activeNoteId: null
    });
  },

  goHome: () => {
    const { tabs } = get();
    let homeTab = tabs.find(t => t.type === 'all-docs');
    const newTabs = [...tabs];
    
    if (!homeTab) {
      homeTab = { id: crypto.randomUUID(), type: 'all-docs' };
      newTabs.push(homeTab);
    }
    
    set({
      tabs: newTabs,
      activeTabId: homeTab.id,
      currentView: 'all-docs',
      filterMode: 'all',
      selectedFolderPath: null,
      activeNoteId: null
    });
  },

  goTemplates: () => {
    const { tabs } = get();
    let homeTab = tabs.find(t => t.type === 'all-docs');
    const newTabs = [...tabs];
    
    if (!homeTab) {
      homeTab = { id: crypto.randomUUID(), type: 'all-docs' };
      newTabs.push(homeTab);
    }
    
    set({
      tabs: newTabs,
      activeTabId: homeTab.id,
      currentView: 'all-docs',
      filterMode: 'templates',
      selectedFolderPath: null,
      activeNoteId: null
    });
  },

  goStarred: () => {
    const { tabs } = get();
    let homeTab = tabs.find(t => t.type === 'all-docs');
    const newTabs = [...tabs];
    
    if (!homeTab) {
      homeTab = { id: crypto.randomUUID(), type: 'all-docs' };
      newTabs.push(homeTab);
    }
    
    set({
      tabs: newTabs,
      activeTabId: homeTab.id,
      currentView: 'all-docs',
      filterMode: 'starred',
      selectedFolderPath: null,
      activeNoteId: null
    });
  },

  goTrash: () => {
    const { tabs } = get();
    let homeTab = tabs.find(t => t.type === 'all-docs');
    const newTabs = [...tabs];
    
    if (!homeTab) {
      homeTab = { id: crypto.randomUUID(), type: 'all-docs' };
      newTabs.push(homeTab);
    }
    
    set({
      tabs: newTabs,
      activeTabId: homeTab.id,
      currentView: 'all-docs',
      filterMode: 'trash',
      selectedFolderPath: null,
      activeNoteId: null
    });
  },

  openFolder: (path: string) => {
    const { tabs } = get();
    let homeTab = tabs.find(t => t.type === 'all-docs');
    const newTabs = [...tabs];
    
    if (!homeTab) {
      homeTab = { id: crypto.randomUUID(), type: 'all-docs' };
      newTabs.push(homeTab);
    }
    
    set({
      tabs: newTabs,
      activeTabId: homeTab.id,
      currentView: 'all-docs',
      filterMode: 'folder',
      selectedFolderPath: path,
      activeNoteId: null
    });
  },

  goTasks: () => {
    const { tabs } = get();
    let tasksTab = tabs.find(t => t.type === 'tasks');
    const newTabs = [...tabs];
    
    if (!tasksTab) {
      tasksTab = { id: crypto.randomUUID(), type: 'tasks' };
      newTabs.push(tasksTab);
    }
    
    set({
      tabs: newTabs,
      activeTabId: tasksTab.id,
      currentView: 'tasks',
      filterMode: 'all',
      selectedFolderPath: null,
      activeNoteId: null
    });
  },

  pinTab: (tabId: string) => {
    set(state => ({
      tabs: state.tabs.map(t => t.id === tabId ? { ...t, isPinned: true } : t)
    }));
  },

  unpinTab: (tabId: string) => {
    set(state => ({
      tabs: state.tabs.map(t => t.id === tabId ? { ...t, isPinned: false } : t)
    }));
  },

  restoreTab: (tab: AppTab) => {
    const { tabs, recentlyClosedTabs } = get();
    const restoredTab = { ...tab, id: crypto.randomUUID() }; 
    set({
      tabs: [...tabs, restoredTab],
      recentlyClosedTabs: recentlyClosedTabs.filter(t => t.id !== tab.id)
    });
    get().switchTab(restoredTab.id);
  },

  moveTab: (activeId: string, overId: string, newGroupId?: string) => {
    const { tabs } = get();
    const oldIndex = tabs.findIndex(t => t.id === activeId);
    let newIndex = tabs.findIndex(t => t.id === overId);
    
    let targetGroupId = tabs[newIndex]?.groupId;

    // Handle dropping over a group pill
    if (newIndex === -1 && String(overId).startsWith('group-')) {
       targetGroupId = String(overId).replace('group-', '');
       newIndex = tabs.findIndex(t => t.groupId === targetGroupId); 
    }

    if (oldIndex === -1 || newIndex === -1) return;
    
    // Determine the new group ID before moving, based on the original array's target item
    if (newGroupId !== undefined) targetGroupId = newGroupId;
    
    const newTabs = [...tabs];
    const [movedTab] = newTabs.splice(oldIndex, 1);
    
    movedTab.groupId = targetGroupId;
    
    newTabs.splice(newIndex, 0, movedTab);
    
    set({ tabs: newTabs });
  }
});
