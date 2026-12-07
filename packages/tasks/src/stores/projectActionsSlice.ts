import { generateId } from '@notoplus/core';
import type { Project } from '../types';
import { parseVirtualTaskId } from '../utils/virtualOccurrences';
import { deleteProjectWithCascade, recordDeletedTaskTombstones } from './storeBatchHelpers';
import { applyArchiveProject } from './tagTransitions';
import {
  cancelTaskWithRecurrence,
  cloneTaskTree,
  splitRecurringSeriesWithRemoved,
} from './taskTransitions';
import type { TasksState } from './types';

type SetFn = (partial: Partial<TasksState>) => void;
type GetFn = () => TasksState;

export function createProjectActionsSlice(
  set: SetFn,
  get: GetFn,
): Pick<
  TasksState,
  | 'addProject'
  | 'updateProject'
  | 'archiveProject'
  | 'deleteProject'
  | 'reorderProjects'
  | 'reorderTasksForSubset'
  | 'cancelTask'
  | 'duplicateTask'
  | 'splitRecurringTask'
> {
  return {
    addProject: async (name, colorClass, icon) => {
      if (!get().isInitialized) await get().loadTasks();
      if (!name.trim()) return null;
      const now = Date.now();
      const newProject: Project = {
        id: generateId(),
        name: name.trim(),
        colorClass,
        icon,
        status: 'active',
        createdAt: now,
        updatedAt: now,
        order: get().projects.length,
      };
      set({ projects: [...get().projects, newProject] });
      await get().saveAndEmit();
      return newProject;
    },

    updateProject: async (id, metadata) => {
      if (!get().isInitialized) await get().loadTasks();
      const now = Date.now();
      set({
        projects: get().projects.map((p) => (p.id === id ? { ...p, ...metadata, updatedAt: now } : p)),
      });
      await get().saveAndEmit();
    },

    archiveProject: async (id, shouldCompletePendingTasks = false) => {
      if (!get().isInitialized) await get().loadTasks();
      set(
        applyArchiveProject(
          get().projects,
          get().tasks,
          id,
          shouldCompletePendingTasks,
          Date.now(),
        ),
      );
      await get().saveAndEmit();
    },

    deleteProject: async (id) => {
      if (!get().isInitialized) await get().loadTasks();
      const now = Date.now();
      const res = deleteProjectWithCascade(
        get().projects,
        get().tasks,
        get().tombstones,
        id,
        now,
      );
      const currentSelected = get().selectedTaskId;
      set({
        projects: res.projects,
        tasks: res.tasks,
        tombstones: res.tombstones,
        selectedTaskId:
          currentSelected && res.removedTaskIds.has(currentSelected) ? null : currentSelected,
        boardActiveProjectId:
          get().boardActiveProjectId === id ? undefined : get().boardActiveProjectId,
      });
      await get().saveAndEmit();
    },

    reorderProjects: async (projectId, targetIndex) => {
      if (!get().isInitialized) await get().loadTasks();
      const projects = [...get().projects];
      const idx = projects.findIndex((p) => p.id === projectId);
      if (idx === -1) return;
      const [project] = projects.splice(idx, 1);
      projects.splice(targetIndex, 0, project);
      const now = Date.now();
      const ordered = projects.map((p, index) =>
        p.order !== index ? { ...p, order: index, updatedAt: now } : p,
      );
      set({ projects: ordered });
      await get().saveAndEmit();
    },

    reorderTasksForSubset: async (taskIdsInOrder) => {
      if (!get().isInitialized) await get().loadTasks();
      const tasks = [...get().tasks];
      let isUpdated = false;
      const now = Date.now();
      taskIdsInOrder.forEach((id, index) => {
        const taskIndex = tasks.findIndex((t) => t.id === id);
        if (taskIndex !== -1 && tasks[taskIndex].order !== index) {
          tasks[taskIndex] = { ...tasks[taskIndex], order: index, updatedAt: now };
          isUpdated = true;
        }
      });
      if (isUpdated) {
        set({ tasks });
        await get().saveAndEmit();
      }
    },

    cancelTask: async (id) => {
      if (!get().isInitialized) await get().loadTasks();
      const nextTasks = cancelTaskWithRecurrence(get().tasks, id, Date.now());
      if (!nextTasks) return;
      set({ tasks: nextTasks });
      await get().saveAndEmit();
    },

    duplicateTask: async (id) => {
      if (!get().isInitialized) await get().loadTasks();
      const realId = parseVirtualTaskId(id)?.sourceTaskId ?? id;
      const cloned = cloneTaskTree(get().tasks, realId, Date.now());
      if (cloned.length === 0) return null;
      set({ tasks: [...get().tasks, ...cloned] });
      await get().saveAndEmit();
      return cloned[0].id;
    },

    splitRecurringTask: async (taskId) => {
      if (!get().isInitialized) await get().loadTasks();
      const realId = parseVirtualTaskId(taskId)?.sourceTaskId ?? taskId;
      const now = Date.now();
      const prevTasks = get().tasks;
      const splitRes = splitRecurringSeriesWithRemoved(prevTasks, realId, now);
      if (!splitRes) return null;
      const nextTombs = recordDeletedTaskTombstones(
        get().tombstones,
        prevTasks,
        splitRes.removedIds,
        now,
      );
      set({ tasks: splitRes.tasks, tombstones: nextTombs });
      await get().saveAndEmit();
      return realId;
    },
  };
}
