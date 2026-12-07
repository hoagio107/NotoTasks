import {
  applyBulkCompleteTasks,
  applyBulkDeleteTasksWithRemoved,
  applyBulkMoveToProject,
  applyBulkPriorityUpdate,
  DEFAULT_TAG_COLOR,
  removeTagAcrossData,
  renameTagAcrossData,
  upsertGlobalTagInList,
} from './tagTransitions';
import { recordDeletedTaskTombstones, recordTombstoneIds } from './storeBatchHelpers';
import type { TasksState } from './types';

type SetFn = (partial: Partial<TasksState>) => void;
type GetFn = () => TasksState;

export function createTagAndBulkActions(
  set: SetFn,
  get: GetFn,
): Pick<
  TasksState,
  | 'upsertGlobalTag'
  | 'updateGlobalTag'
  | 'removeTagFromAllTasks'
  | 'renameTagInAllTasks'
  | 'bulkCompleteTasks'
  | 'bulkMoveTasksToProject'
  | 'bulkUpdatePriority'
  | 'bulkDeleteTasks'
> {
  return {
    upsertGlobalTag: async (name, color = DEFAULT_TAG_COLOR) => {
      if (!get().isInitialized) await get().loadTasks();
      if (!name.trim()) return null;
      const { nextTags, tag } = upsertGlobalTagInList(get().globalTags, name, color, Date.now());
      set({ globalTags: nextTags });
      await get().saveAndEmit();
      return tag;
    },

    updateGlobalTag: async (id, updates) => {
      if (!get().isInitialized) await get().loadTasks();
      const existing = get().globalTags.find((g) => g.id === id);
      if (!existing) return;
      const now = Date.now();
      let nextTasks = get().tasks;
      let nextTags = get().globalTags.map((g) =>
        g.id === id ? { ...g, ...(updates.color ? { color: updates.color } : {}), updatedAt: now } : g,
      );
      let nextTombs = get().tombstones;
      if (updates.name && updates.name.trim() && updates.name.trim() !== existing.name) {
        const renamed = renameTagAcrossData(nextTasks, nextTags, existing.name, updates.name, now);
        nextTasks = renamed.tasks;
        nextTags = renamed.globalTags;
        nextTombs = recordTombstoneIds(nextTombs, 'tags', renamed.removedTagIds, now);
      }
      set({ tasks: nextTasks, globalTags: nextTags, tombstones: nextTombs });
      await get().saveAndEmit();
    },

    removeTagFromAllTasks: async (tagToRemove) => {
      if (!get().isInitialized) await get().loadTasks();
      const now = Date.now();
      const next = removeTagAcrossData(get().tasks, get().globalTags, tagToRemove, now);
      const nextTombs = recordTombstoneIds(get().tombstones, 'tags', next.removedTagIds, now);
      set({
        tasks: next.tasks,
        globalTags: next.globalTags,
        tombstones: nextTombs,
        filterTags: get().filterTags.filter((t) => t.toLowerCase() !== next.resolvedLowerName),
      });
      await get().saveAndEmit();
    },

    renameTagInAllTasks: async (oldTag, newTag) => {
      if (!get().isInitialized) await get().loadTasks();
      const now = Date.now();
      const next = renameTagAcrossData(get().tasks, get().globalTags, oldTag, newTag, now);
      const nextTombs = recordTombstoneIds(get().tombstones, 'tags', next.removedTagIds, now);
      set({ tasks: next.tasks, globalTags: next.globalTags, tombstones: nextTombs });
      await get().saveAndEmit();
    },

    bulkCompleteTasks: async (taskIds, shouldComplete = true) => {
      if (!get().isInitialized) await get().loadTasks();
      set({ tasks: applyBulkCompleteTasks(get().tasks, taskIds, shouldComplete, Date.now()) });
      await get().saveAndEmit();
    },

    bulkMoveTasksToProject: async (taskIds, projectId) => {
      if (!get().isInitialized) await get().loadTasks();
      set({ tasks: applyBulkMoveToProject(get().tasks, taskIds, projectId, Date.now()) });
      await get().saveAndEmit();
    },

    bulkUpdatePriority: async (taskIds, priority) => {
      if (!get().isInitialized) await get().loadTasks();
      set({ tasks: applyBulkPriorityUpdate(get().tasks, taskIds, priority, Date.now()) });
      await get().saveAndEmit();
    },

    bulkDeleteTasks: async (taskIds) => {
      if (!get().isInitialized) await get().loadTasks();
      const now = Date.now();
      const prevTasks = get().tasks;
      const { tasks: nextTasks, removedIds } = applyBulkDeleteTasksWithRemoved(
        prevTasks,
        taskIds,
        now,
      );
      const nextTombs = recordDeletedTaskTombstones(get().tombstones, prevTasks, removedIds, now);
      const currentSelected = get().selectedTaskId;
      set({
        tasks: nextTasks,
        tombstones: nextTombs,
        selectedTaskId:
          currentSelected && removedIds.has(currentSelected) ? null : currentSelected,
      });
      await get().saveAndEmit();
    },
  };
}
