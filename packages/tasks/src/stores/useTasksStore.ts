import { create } from 'zustand';
import { deduplicateTasksCollection, type NormalizedEntityTombstones } from '@notoplus/core';
import type { IStorageAdapter } from '../db/IStorageAdapter';
import type { Task, TasksData } from '../types';
import { parseVirtualTaskId } from '../utils/virtualOccurrences';
import { createTagAndBulkActions } from './bulkTagActionsSlice';
import { createProjectActionsSlice } from './projectActionsSlice';
import { buildCreatedTask } from './recurringSeriesQueries';
import {
  applyMetadataWithProjectCascade,
  applyTaskBatchSave,
  createEmptyTombstones,
  normalizeProjectsList,
  normalizeTombstones,
  recordDeletedTaskTombstones,
} from './storeBatchHelpers';
import { ensureTagsRegistryFromTasks } from './tagTransitions';
import {
  computeAutoSpawnedTasks,
  deleteTaskWithRecurrence,
  loadInitialViewPrefs,
  normalizeRecurringTasksIntegrity,
  toggleTaskWithRecurrence,
} from './taskTransitions';
import type { TasksState } from './types';
import { createViewPrefsActions } from './viewPrefsSlice';

type AfterSaveListener = (snapshot: TasksData) => void;

const afterSaveListeners = new Set<AfterSaveListener>();
let hasRegisteredExternalSync = false;
let activeInitStorage: IStorageAdapter | null = null;
let activeInitPromise: Promise<void> | null = null;
let saveQueue: Promise<void> = Promise.resolve();

function enqueueStorageWrite(taskFn: () => Promise<void>): Promise<void> {
  const next = saveQueue.then(taskFn, taskFn);
  saveQueue = next.catch((err) => {
    console.error('Failed to persist tasks snapshot', err);
  });
  return next;
}

function sanitizeLoadedTasks(
  rawTasks: Task[],
  rawTombstones: TasksData['tombstones'],
  now: number,
): { tasks: Task[]; tombstones: NormalizedEntityTombstones; didChange: boolean } {
  const baseTombs = normalizeTombstones(rawTombstones, now);
  const normalized = normalizeRecurringTasksIntegrity(rawTasks, now);
  const dedup = deduplicateTasksCollection(normalized.tasks, baseTombs.tasks, now);
  return {
    tasks: dedup.tasks,
    tombstones: { ...baseTombs, tasks: dedup.tombstones },
    didChange: normalized.didChange || dedup.didDeduplicate,
  };
}

const store = create<TasksState>((set, get) => ({
  tasks: [],
  projects: [],
  globalTags: [],
  tombstones: createEmptyTombstones(),
  isInitialized: false,
  activeTasksTab: 'timeline',
  selectedTaskId: null,
  editingBaseTaskId: null,
  searchQuery: '',
  showCompleted: true,
  showSubtasksInList: true,
  showTagsInList: true,
  showProjectsInList: true,
  showDescriptionsInList: true,
  isKanbanView: false,
  showLunarCalendar: true,
  groupByTimeBlock: false,
  blinkTrigger: 0,
  filterProjectIds: [],
  filterPriority: [],
  filterOverdue: false,
  filterTags: [],
  sortBy: 'default',
  boardActiveProjectId: undefined,
  storage: null,

  initStore: async (storage) => {
    if (activeInitPromise && activeInitStorage === storage) {
      return activeInitPromise;
    }
    activeInitStorage = storage;
    const runInit = async (): Promise<void> => {
      set({ storage });
      const loadedUpdates = await loadInitialViewPrefs(storage);
      if (Object.keys(loadedUpdates).length > 0) set(loadedUpdates);

      if (storage.setupSync && !hasRegisteredExternalSync) {
        hasRegisteredExternalSync = true;
        storage.setupSync(async () => {
          const now = Date.now();
          const data = await storage.getTasks();
          const cleaned = sanitizeLoadedTasks(data.tasks, data.tombstones, now);
          const syncedTags = ensureTagsRegistryFromTasks(data.tags ?? [], cleaned.tasks, now);
          set({
            tasks: cleaned.tasks,
            projects: normalizeProjectsList(data.projects, now),
            globalTags: syncedTags,
            tombstones: cleaned.tombstones,
          });
        });
      }
      await get().loadTasks();
    };
    activeInitPromise = runInit().finally(() => {
      activeInitPromise = null;
    });
    return activeInitPromise;
  },

  applyExternalTasksData: async (data: TasksData) => {
    const now = Date.now();
    const cleaned = sanitizeLoadedTasks(data.tasks, data.tombstones ?? get().tombstones, now);
    const mergedTags = ensureTagsRegistryFromTasks(
      data.tags ?? get().globalTags,
      cleaned.tasks,
      now,
    );
    const normalizedProjects = normalizeProjectsList(data.projects, now);
    const enriched: TasksData = {
      schemaVersion: 2,
      tasks: cleaned.tasks,
      projects: normalizedProjects,
      tags: mergedTags,
      tombstones: cleaned.tombstones,
      updatedAt: data.updatedAt ?? now,
    };
    const { storage } = get();
    if (storage) {
      await enqueueStorageWrite(() => storage.saveTasks(enriched));
    }
    set({
      tasks: cleaned.tasks,
      projects: normalizedProjects,
      globalTags: mergedTags,
      tombstones: cleaned.tombstones,
      isInitialized: true,
    });
    await get().autoSpawnMissedTasks();
  },

  loadTasks: async () => {
    const { storage } = get();
    if (!storage) return;
    const now = Date.now();
    const data = await storage.getTasks();
    const cleaned = sanitizeLoadedTasks(data.tasks, data.tombstones, now);
    const syncedTags = ensureTagsRegistryFromTasks(data.tags ?? [], cleaned.tasks, now);
    set({
      tasks: cleaned.tasks,
      projects: normalizeProjectsList(data.projects, now),
      globalTags: syncedTags,
      tombstones: cleaned.tombstones,
      isInitialized: true,
    });
    if (cleaned.didChange) {
      await get().saveAndEmit();
    }
    await get().autoSpawnMissedTasks();
  },

  addTask: async (title, options) => {
    if (!get().isInitialized) await get().loadTasks();
    const now = Date.now();
    const newTask = buildCreatedTask(title, options, now);
    const nextTasks = [...get().tasks, newTask];
    const nextTags = ensureTagsRegistryFromTasks(get().globalTags, [newTask], now);
    set({ tasks: nextTasks, globalTags: nextTags });
    await get().saveAndEmit();
    return newTask.id;
  },

  ...createProjectActionsSlice(set, get),

  toggleTask: async (id) => {
    if (!get().isInitialized) await get().loadTasks();
    const nextTasks = toggleTaskWithRecurrence(get().tasks, id, Date.now());
    if (!nextTasks) return;
    set({ tasks: nextTasks });
    await get().saveAndEmit();
  },

  updateTaskTitle: async (id, title) => {
    if (!get().isInitialized) await get().loadTasks();
    const realId = parseVirtualTaskId(id)?.sourceTaskId ?? id;
    set({
      tasks: get().tasks.map((t) => (t.id === realId ? { ...t, title, updatedAt: Date.now() } : t)),
    });
    await get().saveAndEmit();
  },

  updateTaskMetadata: async (id, metadata) => {
    if (!get().isInitialized) await get().loadTasks();
    const realId = parseVirtualTaskId(id)?.sourceTaskId ?? id;
    const now = Date.now();
    const nextTasks = applyMetadataWithProjectCascade(get().tasks, realId, metadata, now);
    const nextTags = metadata.tags
      ? ensureTagsRegistryFromTasks(get().globalTags, nextTasks, now)
      : get().globalTags;
    set({ tasks: nextTasks, globalTags: nextTags });
    await get().saveAndEmit();
  },

  updateTask: async (id, metadata) => {
    await get().updateTaskMetadata(id, metadata);
  },

  saveTaskWithSubtasks: async (id, metadata, subtaskOps) => {
    if (!get().isInitialized) await get().loadTasks();
    const realId = parseVirtualTaskId(id)?.sourceTaskId ?? id;
    const now = Date.now();
    const batch = applyTaskBatchSave(
      get().tasks,
      get().tombstones,
      realId,
      metadata,
      subtaskOps,
      now,
    );
    const nextTags = metadata.tags
      ? ensureTagsRegistryFromTasks(get().globalTags, batch.tasks, now)
      : get().globalTags;
    set({ tasks: batch.tasks, tombstones: batch.tombstones, globalTags: nextTags });
    await get().saveAndEmit();
  },

  deleteTask: async (id, scope) => {
    if (!get().isInitialized) await get().loadTasks();
    const now = Date.now();
    const prevTasks = get().tasks;
    const { tasks: nextTasks, removedIds } = deleteTaskWithRecurrence(prevTasks, id, scope, now);
    const realRemoved = Array.from(removedIds).filter((rid) => !parseVirtualTaskId(rid));
    const nextTombs = recordDeletedTaskTombstones(get().tombstones, prevTasks, realRemoved, now);
    const currentSelected = get().selectedTaskId;
    set({
      tasks: nextTasks,
      tombstones: nextTombs,
      selectedTaskId:
        currentSelected && removedIds.has(currentSelected) ? null : currentSelected,
    });
    await get().saveAndEmit();
  },

  selectTask: (id) => {
    const resolvedId = id ? (parseVirtualTaskId(id)?.sourceTaskId ?? id) : null;
    set({ selectedTaskId: resolvedId });
  },

  saveAndEmit: async () => {
    const { storage, tasks, projects, globalTags, tombstones } = get();
    if (!storage) return;
    const snapshot: TasksData = {
      schemaVersion: 2,
      tasks,
      projects,
      tags: globalTags,
      tombstones,
      updatedAt: Date.now(),
    };
    await enqueueStorageWrite(() => storage.saveTasks(snapshot));
    useTasksStore._onAfterSave?.();
    afterSaveListeners.forEach((listener) => {
      try {
        listener(snapshot);
      } catch (err) {
        console.error('After-save listener error', err);
      }
    });
  },

  ...createTagAndBulkActions(set, get),
  ...createViewPrefsActions(set, get),

  autoSpawnMissedTasks: async () => {
    if (!get().isInitialized) return;
    const nextTasks = computeAutoSpawnedTasks(get().tasks, Date.now());
    if (nextTasks) {
      set({ tasks: nextTasks });
      await get().saveAndEmit();
    }
  },
}));

export const useTasksStore = store as typeof store & {
  _onAfterSave?: () => void;
  subscribeAfterSave: (listener: AfterSaveListener) => () => void;
};

useTasksStore._onAfterSave = undefined;
useTasksStore.subscribeAfterSave = (listener: AfterSaveListener) => {
  afterSaveListeners.add(listener);
  return () => {
    afterSaveListeners.delete(listener);
  };
};
