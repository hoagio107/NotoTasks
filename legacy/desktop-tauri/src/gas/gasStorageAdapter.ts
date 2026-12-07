import { create } from 'zustand';
import { reconcileTasksSyncData, type NormalizedEntityTombstones } from '@notoplus/core';
import type { IStorageAdapter, TasksData } from '@notoplus/tasks';
import { useTasksStore } from '@notoplus/tasks';
import type { GasLoadResponse, GasSaveResponse, GasSyncStatus } from './gasTypes';

const LOCAL_DATA_KEY = 'nototasks-gas-local-data-v2';
const LOCAL_KV_PREFIX = 'nototasks-gas-kv:';
const SAVE_DEBOUNCE_MS = 1200;

function normalizeTombstones(raw?: TasksData['tombstones']): NormalizedEntityTombstones {
  return {
    tasks: raw?.tasks ?? {},
    projects: raw?.projects ?? {},
    tags: raw?.tags ?? {},
  };
}

function createEmptyTasksData(): TasksData {
  return {
    schemaVersion: 2,
    tasks: [],
    projects: [],
    tags: [],
    tombstones: { tasks: {}, projects: {}, tags: {} },
    updatedAt: 0,
  };
}

function isRunningInGas(): boolean {
  return typeof window !== 'undefined' && Boolean(window.google?.script?.run);
}

function runGasMethod<T>(
  invoke: (runner: NonNullable<NonNullable<Window['google']>['script']>['run']) => void,
): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    const runner = window.google?.script?.run;
    if (!runner) {
      reject(new Error('Google Apps Script runtime unavailable'));
      return;
    }
    const configured = runner
      .withSuccessHandler<T>((res) => resolve(res))
      .withFailureHandler((err) => reject(err instanceof Error ? err : new Error(String(err))));
    invoke(configured);
  });
}

function normalizeLoadedData(raw?: Partial<TasksData> | null): TasksData {
  return {
    schemaVersion: 2,
    tasks: Array.isArray(raw?.tasks) ? raw.tasks : [],
    projects: Array.isArray(raw?.projects) ? raw.projects : [],
    tags: Array.isArray(raw?.tags) ? raw.tags : [],
    tombstones: normalizeTombstones(raw?.tombstones),
    updatedAt: typeof raw?.updatedAt === 'number' ? raw.updatedAt : Date.now(),
  };
}

function readLocalFallbackData(): TasksData {
  try {
    const raw = window.localStorage.getItem(LOCAL_DATA_KEY);
    if (!raw) return createEmptyTasksData();
    return normalizeLoadedData(JSON.parse(raw) as Partial<TasksData>);
  } catch (err) {
    console.warn('[gasStorageAdapter] Failed to read local fallback data:', err);
    return createEmptyTasksData();
  }
}

function writeLocalFallbackData(data: TasksData): void {
  try {
    window.localStorage.setItem(LOCAL_DATA_KEY, JSON.stringify(data));
  } catch (err) {
    console.warn('[gasStorageAdapter] Failed to write local fallback data:', err);
  }
}

interface GasSyncState {
  status: GasSyncStatus;
  isGasRuntime: boolean;
  userEmail: string;
  lastSyncedAt: number | null;
  errorMessage: string | null;
  setSyncMeta: (patch: Partial<Omit<GasSyncState, 'setSyncMeta'>>) => void;
}

export const useGasSyncStore = create<GasSyncState>((set) => ({
  status: 'idle',
  isGasRuntime: isRunningInGas(),
  userEmail: '',
  lastSyncedAt: null,
  errorMessage: null,
  setSyncMeta: (patch) => set((state) => ({ ...state, ...patch })),
}));

let lastKnownModifiedTimeMs = 0;
let pendingSavePayload: TasksData | null = null;
let saveDebounceTimer: ReturnType<typeof setTimeout> | null = null;
let isFlushingSave = false;

async function pushPayloadToDrive(payload: TasksData): Promise<void> {
  const { setSyncMeta } = useGasSyncStore.getState();
  setSyncMeta({ status: 'syncing', errorMessage: null });

  const response = await runGasMethod<GasSaveResponse>((runner) => {
    runner?.saveTasksData(JSON.stringify(payload), lastKnownModifiedTimeMs);
  });

  if (!response.ok) {
    throw new Error(response.error || 'Failed to save data to Google Drive');
  }

  if (response.conflict && response.remoteData) {
    const remote = normalizeLoadedData(response.remoteData);
    const { merged } = reconcileTasksSyncData(payload, remote);
    const mergedData: TasksData = {
      schemaVersion: 2,
      tasks: merged.tasks,
      projects: merged.projects,
      tags: merged.tags,
      tombstones: merged.tombstones,
      updatedAt: merged.updatedAt,
    };
    lastKnownModifiedTimeMs = response.modifiedTimeMs ?? lastKnownModifiedTimeMs;

    const retry = await runGasMethod<GasSaveResponse>((runner) => {
      runner?.saveTasksData(JSON.stringify(mergedData), lastKnownModifiedTimeMs);
    });
    if (!retry.ok) {
      throw new Error(retry.error || 'Failed to save merged payload to Google Drive');
    }

    lastKnownModifiedTimeMs = retry.modifiedTimeMs ?? Date.now();
    useTasksStore.setState({
      tasks: mergedData.tasks,
      projects: mergedData.projects,
      globalTags: mergedData.tags ?? [],
      tombstones: normalizeTombstones(mergedData.tombstones),
    });
    writeLocalFallbackData(mergedData);
    setSyncMeta({ status: 'synced', lastSyncedAt: Date.now(), errorMessage: null });
    return;
  }

  lastKnownModifiedTimeMs = response.modifiedTimeMs ?? Date.now();
  setSyncMeta({
    status: 'synced',
    lastSyncedAt: Date.now(),
    userEmail: response.userEmail ?? useGasSyncStore.getState().userEmail,
    errorMessage: null,
  });
}

async function flushPendingSave(): Promise<void> {
  if (isFlushingSave || !pendingSavePayload) return;
  isFlushingSave = true;
  const payload = pendingSavePayload;
  pendingSavePayload = null;

  try {
    await pushPayloadToDrive(payload);
  } catch (err) {
    console.error('[gasStorageAdapter] Drive save error:', err);
    useGasSyncStore.getState().setSyncMeta({
      status: 'error',
      errorMessage: err instanceof Error ? err.message : String(err),
    });
  } finally {
    isFlushingSave = false;
    if (pendingSavePayload) {
      void flushPendingSave();
    }
  }
}

export async function syncWithGoogleDriveNow(): Promise<void> {
  if (!isRunningInGas()) {
    useGasSyncStore.getState().setSyncMeta({ status: 'synced', lastSyncedAt: Date.now() });
    return;
  }

  if (saveDebounceTimer) {
    clearTimeout(saveDebounceTimer);
    saveDebounceTimer = null;
  }

  const { setSyncMeta } = useGasSyncStore.getState();
  setSyncMeta({ status: 'syncing', errorMessage: null });

  try {
    const loadRes = await runGasMethod<GasLoadResponse>((runner) => {
      runner?.loadTasksData();
    });
    if (!loadRes.ok) {
      throw new Error(loadRes.error || 'Failed to load notoplus_data.json');
    }

    const remote = normalizeLoadedData(loadRes.data);
    lastKnownModifiedTimeMs = loadRes.modifiedTimeMs ?? 0;

    const current = useTasksStore.getState();
    const local: TasksData = {
      schemaVersion: 2,
      tasks: current.tasks,
      projects: current.projects,
      tags: current.globalTags,
      tombstones: current.tombstones,
      updatedAt: Date.now(),
    };

    const { merged, shouldPushRemote } = reconcileTasksSyncData(local, remote);
    const mergedData: TasksData = {
      schemaVersion: 2,
      tasks: merged.tasks,
      projects: merged.projects,
      tags: merged.tags,
      tombstones: merged.tombstones,
      updatedAt: merged.updatedAt,
    };

    useTasksStore.setState({
      tasks: mergedData.tasks,
      projects: mergedData.projects,
      globalTags: mergedData.tags ?? [],
      tombstones: normalizeTombstones(mergedData.tombstones),
    });
    writeLocalFallbackData(mergedData);

    if (shouldPushRemote) {
      await pushPayloadToDrive(mergedData);
    } else {
      setSyncMeta({
        status: 'synced',
        lastSyncedAt: Date.now(),
        userEmail: loadRes.userEmail ?? useGasSyncStore.getState().userEmail,
        errorMessage: null,
      });
    }
  } catch (err) {
    console.error('[gasStorageAdapter] Sync failed:', err);
    setSyncMeta({
      status: 'error',
      errorMessage: err instanceof Error ? err.message : String(err),
    });
  }
}

export const gasStorageAdapter: IStorageAdapter = {
  async getTasks(): Promise<TasksData> {
    if (!isRunningInGas()) {
      const local = readLocalFallbackData();
      useGasSyncStore.getState().setSyncMeta({
        isGasRuntime: false,
        status: 'synced',
        lastSyncedAt: Date.now(),
      });
      return local;
    }

    useGasSyncStore
      .getState()
      .setSyncMeta({ isGasRuntime: true, status: 'loading', errorMessage: null });
    try {
      const res = await runGasMethod<GasLoadResponse>((runner) => {
        runner?.loadTasksData();
      });
      if (!res.ok) {
        throw new Error(res.error || 'Could not load tasks from Google Drive');
      }
      const normalized = normalizeLoadedData(res.data);
      lastKnownModifiedTimeMs = res.modifiedTimeMs ?? 0;
      writeLocalFallbackData(normalized);
      useGasSyncStore.getState().setSyncMeta({
        status: 'synced',
        lastSyncedAt: Date.now(),
        userEmail: res.userEmail ?? '',
        errorMessage: null,
      });
      return normalized;
    } catch (err) {
      console.error('[gasStorageAdapter] Initial Drive load failed:', err);
      useGasSyncStore.getState().setSyncMeta({
        status: 'error',
        errorMessage: err instanceof Error ? err.message : String(err),
      });
      return readLocalFallbackData();
    }
  },

  async saveTasks(data: TasksData): Promise<void> {
    const normalized = normalizeLoadedData({ ...data, updatedAt: Date.now() });
    writeLocalFallbackData(normalized);

    if (!isRunningInGas()) {
      useGasSyncStore.getState().setSyncMeta({ status: 'synced', lastSyncedAt: Date.now() });
      return;
    }

    pendingSavePayload = normalized;
    useGasSyncStore.getState().setSyncMeta({ status: 'syncing' });
    if (saveDebounceTimer) clearTimeout(saveDebounceTimer);
    saveDebounceTimer = setTimeout(() => {
      saveDebounceTimer = null;
      void flushPendingSave();
    }, SAVE_DEBOUNCE_MS);
  },

  async getItem(key: string): Promise<string | null> {
    try {
      return window.localStorage.getItem(`${LOCAL_KV_PREFIX}${key}`);
    } catch (err) {
      console.warn('[gasStorageAdapter] getItem failed:', err);
      return null;
    }
  },

  async setItem(key: string, value: string): Promise<void> {
    try {
      window.localStorage.setItem(`${LOCAL_KV_PREFIX}${key}`, value);
    } catch (err) {
      console.warn('[gasStorageAdapter] setItem failed:', err);
    }
  },

  async removeItem(key: string): Promise<void> {
    try {
      window.localStorage.removeItem(`${LOCAL_KV_PREFIX}${key}`);
    } catch (err) {
      console.warn('[gasStorageAdapter] removeItem failed:', err);
    }
  },
};
