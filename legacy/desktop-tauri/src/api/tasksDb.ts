import { readTextFile, rename } from '@tauri-apps/plugin-fs';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { join } from '@tauri-apps/api/path';
import { emit, listen } from '@tauri-apps/api/event';
import { generateId } from '@notoplus/core';
import type { GlobalTag, IStorageAdapter, TasksData } from '@notoplus/tasks';
import { atomicWriteTextFile, ensureDbDirs, exists } from './db/helpers';

const WINDOW_SYNC_ID = generateId();
let hasRegisteredSyncListener = false;

interface TasksChangedPayload {
  senderId?: string;
  updatedAt?: number;
}

function isRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === 'object' && val !== null && !Array.isArray(val);
}

function parseLegacyTags(raw: unknown): GlobalTag[] {
  if (!Array.isArray(raw)) return [];
  const result: GlobalTag[] = [];
  for (const item of raw) {
    if (!isRecord(item) || typeof item.name !== 'string' || !item.name.trim()) continue;
    const now = Date.now();
    result.push({
      id: typeof item.id === 'string' && item.id ? item.id : generateId(),
      name: item.name.trim(),
      color: typeof item.color === 'string' && item.color ? item.color : '#3b82f6',
      createdAt: typeof item.createdAt === 'number' ? item.createdAt : now,
      updatedAt: typeof item.updatedAt === 'number' ? item.updatedAt : now,
    });
  }
  return result;
}

async function migrateLegacyTagsIfPresent(
  tagsPath: string,
  existingTags: GlobalTag[],
): Promise<{ tags: GlobalTag[]; didMigrate: boolean }> {
  if (!tagsPath || !(await exists(tagsPath))) {
    return { tags: existingTags, didMigrate: false };
  }
  try {
    const rawContent = await readTextFile(tagsPath);
    const legacyTags = parseLegacyTags(JSON.parse(rawContent) as unknown);
    const seenLower = new Set(existingTags.map((t) => t.name.toLowerCase()));
    const merged = [...existingTags];
    for (const legacyTag of legacyTags) {
      const lower = legacyTag.name.toLowerCase();
      if (!seenLower.has(lower)) {
        seenLower.add(lower);
        merged.push(legacyTag);
      }
    }
    await rename(tagsPath, `${tagsPath}.migrated`);
    return { tags: merged, didMigrate: true };
  } catch (err) {
    console.warn('[tasksDb] Legacy tags.json migration skipped:', err);
    return { tags: existingTags, didMigrate: false };
  }
}

async function migrateLegacyRootTasksFile(notesDir: string, tasksPath: string): Promise<void> {
  const oldTasksPath = await join(notesDir, 'tasks.json');
  if ((await exists(tasksPath)) || !(await exists(oldTasksPath))) return;
  try {
    const legacyContent = await readTextFile(oldTasksPath);
    await atomicWriteTextFile(tasksPath, legacyContent);
  } catch (err) {
    console.error('[tasksDb] Failed to migrate legacy tasks.json:', err);
  }
}

async function readParsedTasksData(taskDir: string, tasksPath: string): Promise<Partial<TasksData>> {
  if (!(await exists(tasksPath))) return {};
  const content = await readTextFile(tasksPath);
  if (content.trim().length === 0) return {};
  try {
    const raw = JSON.parse(content) as unknown;
    if (!isRecord(raw)) {
      throw new Error('Root JSON value in tasks.json is not an object');
    }
    return raw as Partial<TasksData>;
  } catch (parseErr) {
    const backupPath = await join(taskDir, `tasks.corrupt-${Date.now()}.json`);
    await atomicWriteTextFile(backupPath, content).catch((backupErr) => {
      console.error('[tasksDb] Failed to write corrupt backup:', backupErr);
    });
    throw new Error(
      `Corrupt tasks.json backed up to ${backupPath}: ${
        parseErr instanceof Error ? parseErr.message : String(parseErr)
      }`,
    );
  }
}

export const tasksDb: IStorageAdapter = {
  async getTasks(): Promise<TasksData> {
    if (!isTauri()) {
      return { schemaVersion: 2, tasks: [], projects: [], tags: [], updatedAt: 0 };
    }
    const { notesDir, taskDir, tagsPath } = await ensureDbDirs();
    const tasksPath = await join(taskDir, 'tasks.json');
    await migrateLegacyRootTasksFile(notesDir, tasksPath);
    const parsedData = await readParsedTasksData(taskDir, tasksPath);

    const baseTags = parseLegacyTags(parsedData.tags ?? []);
    const { tags: mergedTags, didMigrate } = await migrateLegacyTagsIfPresent(tagsPath, baseTags);

    const normalized: TasksData = {
      schemaVersion: 2,
      tasks: Array.isArray(parsedData.tasks) ? parsedData.tasks : [],
      projects: Array.isArray(parsedData.projects) ? parsedData.projects : [],
      tags: mergedTags,
      tombstones: parsedData.tombstones,
      updatedAt: typeof parsedData.updatedAt === 'number' ? parsedData.updatedAt : 0,
    };

    if (didMigrate) {
      await atomicWriteTextFile(tasksPath, JSON.stringify(normalized, null, 2));
    }

    return normalized;
  },

  async saveTasks(data: TasksData): Promise<void> {
    if (!isTauri()) return;
    const { taskDir } = await ensureDbDirs();
    const tasksPath = await join(taskDir, 'tasks.json');
    const payload: TasksData = {
      schemaVersion: 2,
      tasks: data.tasks,
      projects: data.projects,
      tags: data.tags ?? [],
      tombstones: data.tombstones,
      updatedAt: data.updatedAt ?? Date.now(),
    };
    await invoke('mark_desktop_tasks_write');
    await atomicWriteTextFile(tasksPath, JSON.stringify(payload, null, 2));
    await emit('tasks-changed', {
      senderId: WINDOW_SYNC_ID,
      updatedAt: payload.updatedAt,
    } satisfies TasksChangedPayload);
  },

  setupSync(onChange: () => void): void {
    if (!isTauri() || hasRegisteredSyncListener) return;
    hasRegisteredSyncListener = true;
    void listen<TasksChangedPayload>('tasks-changed', (event) => {
      if (event.payload?.senderId === WINDOW_SYNC_ID) return;
      onChange();
    });
  },

  async getItem(key: string): Promise<string | null> {
    return localStorage.getItem(key);
  },

  async setItem(key: string, value: string): Promise<void> {
    localStorage.setItem(key, value);
  },

  async removeItem(key: string): Promise<void> {
    localStorage.removeItem(key);
  },
};
