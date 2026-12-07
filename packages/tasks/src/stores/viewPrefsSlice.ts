import type { IStorageAdapter } from '../db/IStorageAdapter';
import { parseVirtualTaskId } from '../utils/virtualOccurrences';
import type { TasksState } from './types';

function persistPref(storage: IStorageAdapter | null, key: string, raw: string): void {
  if (!storage) return;
  storage.setItem(key, raw).catch((err) => {
    console.warn(`Failed to persist view preference "${key}"`, err);
  });
}

type SetStateFn = (
  partial:
    | Partial<TasksState>
    | ((state: TasksState) => Partial<TasksState>),
) => void;

type GetStateFn = () => TasksState;

export function createViewPrefsActions(set: SetStateFn, get: GetStateFn) {
  return {
    clearTaskFilters: () =>
      set({
        filterProjectIds: [],
        filterPriority: [],
        filterOverdue: false,
        filterTags: [],
      }),
    setSearchQuery: (q: string) => set({ searchQuery: q }),
    setActiveTasksTab: (tab: TasksState['activeTasksTab']) => {
      set({ activeTasksTab: tab });
      persistPref(get().storage, 'notoplus_view_activeTab', tab);
    },
    setSelectedTaskId: (id: string | null) =>
      set({ selectedTaskId: id ? (parseVirtualTaskId(id)?.sourceTaskId ?? id) : null }),
    setEditingBaseTaskId: (id: string | null) => set({ editingBaseTaskId: id }),
    setShowCompleted: (val: boolean) => {
      set({ showCompleted: val });
      persistPref(get().storage, 'notoplus_view_showCompleted', JSON.stringify(val));
    },
    setShowSubtasksInList: (val: boolean) => {
      set({ showSubtasksInList: val });
      persistPref(get().storage, 'notoplus_view_showSubtasksInList', JSON.stringify(val));
    },
    setShowTagsInList: (val: boolean) => {
      set({ showTagsInList: val });
      persistPref(get().storage, 'notoplus_view_showTagsInList', JSON.stringify(val));
    },
    setShowProjectsInList: (val: boolean) => {
      set({ showProjectsInList: val });
      persistPref(get().storage, 'notoplus_view_showProjectsInList', JSON.stringify(val));
    },
    setShowDescriptionsInList: (val: boolean) => {
      set({ showDescriptionsInList: val });
      persistPref(get().storage, 'notoplus_view_showDescriptionsInList', JSON.stringify(val));
    },
    setIsKanbanView: (val: boolean) => {
      set({ isKanbanView: val });
      persistPref(get().storage, 'notoplus_view_isKanbanView', JSON.stringify(val));
    },
    setGroupByTimeBlock: (val: boolean) => {
      set({ groupByTimeBlock: val });
      persistPref(get().storage, 'notoplus_view_groupByTimeBlock', JSON.stringify(val));
    },
    setShowLunarCalendar: (val: boolean) => {
      set({ showLunarCalendar: val });
      persistPref(get().storage, 'notoplus_view_showLunarCalendar', JSON.stringify(val));
    },
    triggerBlink: () => set((state) => ({ blinkTrigger: state.blinkTrigger + 1 })),
    setFilterProjectIds: (val: string[]) => set({ filterProjectIds: val }),
    setFilterPriority: (val: string[]) => set({ filterPriority: val }),
    setFilterOverdue: (val: boolean) => set({ filterOverdue: val }),
    setFilterTags: (val: string[]) => set({ filterTags: val }),
    setSortBy: (val: TasksState['sortBy']) => set({ sortBy: val }),
    setBoardActiveProjectId: (id: string | undefined) => set({ boardActiveProjectId: id }),
  };
}

