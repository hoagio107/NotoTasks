import AsyncStorage from '@react-native-async-storage/async-storage';
import {
  setWidgetStorageAdapter,
  waitForWidgetHydration,
  type EntityTombstones,
} from '@notoplus/core';
import type { GlobalTag, IStorageAdapter, Project, Task, TasksData } from '@notoplus/tasks';
import type { ILocaleStorageAdapter } from '@/i18n';

const TASKS_KEY = 'notoplus_tasks_data';

function isTasksData(value: unknown): value is TasksData {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as { tasks?: unknown; projects?: unknown };
  return Array.isArray(candidate.tasks) && Array.isArray(candidate.projects);
}

export function normalizeTasksData(raw: unknown): TasksData {
  if (!isTasksData(raw)) {
    return { tasks: [], projects: [], tags: [] };
  }
  const rawRecord = raw as {
    schemaVersion?: unknown;
    tasks: unknown[];
    projects: unknown[];
    tags?: unknown;
    tombstones?: unknown;
    updatedAt?: unknown;
  };
  return {
    schemaVersion: typeof rawRecord.schemaVersion === 'number' ? rawRecord.schemaVersion : undefined,
    tasks: rawRecord.tasks as Task[],
    projects: rawRecord.projects as Project[],
    tags: Array.isArray(rawRecord.tags) ? (rawRecord.tags as GlobalTag[]) : undefined,
    tombstones:
      typeof rawRecord.tombstones === 'object' && rawRecord.tombstones !== null
        ? (rawRecord.tombstones as EntityTombstones)
        : undefined,
    updatedAt: typeof rawRecord.updatedAt === 'number' ? rawRecord.updatedAt : undefined,
  };
}

export const mobileStorageAdapter: IStorageAdapter = {
  async getTasks(): Promise<TasksData> {
    try {
      const content = await AsyncStorage.getItem(TASKS_KEY);
      if (content) {
        const parsed: unknown = JSON.parse(content);
        return normalizeTasksData(parsed);
      }
    } catch (err) {
      console.error('Failed to parse tasks data from AsyncStorage', err);
    }
    return { tasks: [], projects: [], tags: [] };
  },

  async saveTasks(data: TasksData): Promise<void> {
    try {
      await AsyncStorage.setItem(TASKS_KEY, JSON.stringify(data));
    } catch (err) {
      console.error('Failed to save tasks data to AsyncStorage', err);
      throw err;
    }
  },

  async getItem(key: string): Promise<string | null> {
    try {
      return await AsyncStorage.getItem(key);
    } catch (err) {
      console.error(`Failed to read AsyncStorage item "${key}"`, err);
      return null;
    }
  },

  async setItem(key: string, value: string): Promise<void> {
    try {
      await AsyncStorage.setItem(key, value);
    } catch (err) {
      console.error(`Failed to write AsyncStorage item "${key}"`, err);
    }
  },

  async removeItem(key: string): Promise<void> {
    try {
      await AsyncStorage.removeItem(key);
    } catch (err) {
      console.error(`Failed to remove AsyncStorage item "${key}"`, err);
    }
  },
};

export const mobileLocaleStorageAdapter: ILocaleStorageAdapter = {
  getItem: (key) => mobileStorageAdapter.getItem(key),
  setItem: (key, value) => mobileStorageAdapter.setItem(key, value),
};

const widgetAdapterPromise = setWidgetStorageAdapter({
  getItem: (name) => mobileStorageAdapter.getItem(name),
  setItem: (name, value) => mobileStorageAdapter.setItem(name, value),
  removeItem: (name) => mobileStorageAdapter.removeItem(name),
});

export async function ensureMobileWidgetHydrated(): Promise<void> {
  await widgetAdapterPromise;
  await waitForWidgetHydration();
}
