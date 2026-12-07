import { useMemo } from 'react';
import { create } from 'zustand';
import {
  countActiveTaskFilters,
  filterAndSortTasks,
  useTasksStore,
  type SortOption,
  type Task,
  type TaskFilterSortCriteria,
} from '@notoplus/tasks';

export type TaskFilterScope =
  | 'today'
  | 'inbox'
  | 'calendar'
  | 'overdue'
  | `project:${string}`;

export interface ScopedTaskFilterEntry {
  searchQuery: string;
  filterOverdue: boolean;
  filterPriority: string[];
  filterProjectIds: string[];
  filterTags: string[];
  sortBy: SortOption;
}

const DEFAULT_SCOPED_FILTER: ScopedTaskFilterEntry = {
  searchQuery: '',
  filterOverdue: false,
  filterPriority: [],
  filterProjectIds: [],
  filterTags: [],
  sortBy: 'default',
};

interface ScopedTaskFiltersState {
  byScope: Record<string, ScopedTaskFilterEntry>;
  patchScope: (scope: TaskFilterScope, patch: Partial<ScopedTaskFilterEntry>) => void;
  clearScope: (scope: TaskFilterScope) => void;
}

export const useScopedTaskFiltersStore = create<ScopedTaskFiltersState>((set) => ({
  byScope: {},
  patchScope: (scope, patch) =>
    set((state) => {
      const prev = state.byScope[scope] ?? DEFAULT_SCOPED_FILTER;
      return {
        byScope: {
          ...state.byScope,
          [scope]: { ...prev, ...patch },
        },
      };
    }),
  clearScope: (scope) =>
    set((state) => ({
      byScope: {
        ...state.byScope,
        [scope]: { ...DEFAULT_SCOPED_FILTER },
      },
    })),
}));

export function useScopedTaskFilterControls(scope: TaskFilterScope) {
  const entry = useScopedTaskFiltersStore((s) => s.byScope[scope] ?? DEFAULT_SCOPED_FILTER);
  const patchScope = useScopedTaskFiltersStore((s) => s.patchScope);
  const clearScope = useScopedTaskFiltersStore((s) => s.clearScope);

  return {
    ...entry,
    setSearchQuery: (searchQuery: string) => patchScope(scope, { searchQuery }),
    setFilterOverdue: (filterOverdue: boolean) => patchScope(scope, { filterOverdue }),
    setFilterPriority: (filterPriority: string[]) => patchScope(scope, { filterPriority }),
    setFilterProjectIds: (filterProjectIds: string[]) => patchScope(scope, { filterProjectIds }),
    setFilterTags: (filterTags: string[]) => patchScope(scope, { filterTags }),
    setSortBy: (sortBy: SortOption) => patchScope(scope, { sortBy }),
    clearTaskFilters: () =>
      patchScope(scope, {
        filterOverdue: false,
        filterPriority: [],
        filterProjectIds: [],
        filterTags: [],
      }),
    resetScopeAll: () => clearScope(scope),
  };
}

export interface TaskFilterSortOptions extends Partial<TaskFilterSortCriteria> {
  scope?: TaskFilterScope;
}

export function useTaskFilterSort(
  sourceTasks: Task[],
  options?: TaskFilterSortOptions,
) {
  const scope = options?.scope ?? 'today';
  const entry = useScopedTaskFiltersStore((s) => s.byScope[scope] ?? DEFAULT_SCOPED_FILTER);
  const showCompleted = useTasksStore((s) => s.showCompleted);

  const criteria: TaskFilterSortCriteria = useMemo(() => {
    const { scope: _omittedScope, ...criteriaOverrides } = options ?? {};
    return {
      searchQuery: entry.searchQuery,
      showCompleted,
      filterOverdue: entry.filterOverdue,
      filterPriority: entry.filterPriority,
      filterProjectIds: entry.filterProjectIds,
      filterTags: entry.filterTags,
      sortBy: entry.sortBy,
      ...criteriaOverrides,
    };
  }, [entry, showCompleted, options]);

  const filteredTasks = useMemo(
    () => filterAndSortTasks(sourceTasks, criteria),
    [sourceTasks, criteria],
  );

  const activeFilterCount = useMemo(
    () =>
      countActiveTaskFilters({
        filterOverdue: entry.filterOverdue,
        filterPriority: entry.filterPriority,
        filterProjectIds: entry.filterProjectIds,
        filterTags: entry.filterTags,
      }),
    [entry.filterOverdue, entry.filterPriority, entry.filterProjectIds, entry.filterTags],
  );

  return {
    filteredTasks,
    searchQuery: entry.searchQuery,
    sortBy: entry.sortBy,
    showCompleted,
    activeFilterCount,
    hasSearchOrFilter: Boolean(entry.searchQuery.trim()) || activeFilterCount > 0,
  };
}

export function useSubtasksByParentId(allTasks: Task[]): Map<string, Task[]> {
  return useMemo(() => {
    const byParent = new Map<string, Task[]>();
    for (const task of allTasks) {
      if (!task.parentId || task.cancelled) continue;
      const bucket = byParent.get(task.parentId);
      if (bucket) {
        bucket.push(task);
      } else {
        byParent.set(task.parentId, [task]);
      }
    }
    for (const bucket of byParent.values()) {
      bucket.sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
    }
    return byParent;
  }, [allTasks]);
}
