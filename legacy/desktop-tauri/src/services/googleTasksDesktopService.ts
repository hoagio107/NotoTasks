import { create } from 'zustand';
import {
  GOOGLE_TASKS_SCOPE_REQUIRED_ERROR,
  GoogleTasksApiClient,
  syncGoogleTasksTwoWay,
  type GoogleTaskLinkEntry,
  type GoogleTaskListMapping,
  type GoogleTaskListResource,
  type GoogleTasksSyncConfig,
} from '@notoplus/core';
import {
  enrichImportedGoogleTask,
  mergeGoogleListsWithProjects,
  mergeGoogleSyncWithLatestLocal,
  patchEnrichedGoogleTasksImmediately,
  resolveAndAssignEnrichedProjects,
  useTasksStore,
  type Task,
} from '@notoplus/tasks';
import { getDbKey } from '@/api/db/helpers';
import {
  getActiveDesktopProfile,
  provideFreshDesktopGoogleToken,
} from './desktopGoogleTokenProvider';

const STORAGE_KEY_BASE = 'notoplus-google-tasks-sync-v1';
const DEFAULT_PROJECT_COLOR = 'bg-blue-500';

interface DesktopGoogleTasksState {
  isEnabled: boolean;
  availableLists: GoogleTaskListResource[];
  mappings: GoogleTaskListMapping[];
  links: Record<string, GoogleTaskLinkEntry>;
  lastSyncedAt: number | null;
  isLoadingLists: boolean;
  isSyncing: boolean;
  isScopeRequired: boolean;
  syncError: string | null;
}

export const useDesktopGoogleTasksStore = create<DesktopGoogleTasksState>(() => ({
  isEnabled: true,
  availableLists: [],
  mappings: [],
  links: {},
  lastSyncedAt: null,
  isLoadingLists: false,
  isSyncing: false,
  isScopeRequired: false,
  syncError: null,
}));

const tasksApiClient = new GoogleTasksApiClient();
tasksApiClient.setTokenProvider(provideFreshDesktopGoogleToken);

let syncInFlight: Promise<boolean> | null = null;
let isApplyingGoogleMerge = false;

export function isApplyingDesktopGoogleTasksMerge(): boolean {
  return isApplyingGoogleMerge;
}

function readPersistedConfig(): GoogleTasksSyncConfig | null {
  if (typeof window === 'undefined') return null;
  try {
    const raw = window.localStorage.getItem(getDbKey(STORAGE_KEY_BASE));
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Partial<GoogleTasksSyncConfig>;
    return {
      isEnabled: typeof parsed.isEnabled === 'boolean' ? parsed.isEnabled : true,
      mappings: Array.isArray(parsed.mappings) ? parsed.mappings : [],
      links: parsed.links && typeof parsed.links === 'object' ? parsed.links : {},
      lastSyncedAt: typeof parsed.lastSyncedAt === 'number' ? parsed.lastSyncedAt : null,
    };
  } catch (err) {
    console.warn('[googleTasksDesktopService] Failed reading config:', err);
    return null;
  }
}

function writePersistedConfig(state: DesktopGoogleTasksState): void {
  if (typeof window === 'undefined') return;
  const payload: GoogleTasksSyncConfig = {
    isEnabled: state.isEnabled,
    mappings: state.mappings,
    links: state.links,
    lastSyncedAt: state.lastSyncedAt,
  };
  try {
    window.localStorage.setItem(getDbKey(STORAGE_KEY_BASE), JSON.stringify(payload));
  } catch (err) {
    console.warn('[googleTasksDesktopService] Failed saving config:', err);
  }
}

export function hydrateDesktopGoogleTasksState(): void {
  const saved = readPersistedConfig();
  if (!saved) return;
  useDesktopGoogleTasksStore.setState({
    isEnabled: saved.isEnabled,
    mappings: saved.mappings,
    links: saved.links,
    lastSyncedAt: saved.lastSyncedAt,
  });
}

export function hasEnabledDesktopGoogleTaskMappings(): boolean {
  const { isEnabled, mappings } = useDesktopGoogleTasksStore.getState();
  return isEnabled && mappings.some((m) => m.isEnabled);
}

export function resetDesktopGoogleTasksSession(): void {
  tasksApiClient.setAccessToken(null);
  useDesktopGoogleTasksStore.setState({
    isScopeRequired: false,
    syncError: null,
  });
}

function handleGoogleTasksError(err: unknown, fallbackMessage: string): void {
  if (err instanceof Error && err.message === GOOGLE_TASKS_SCOPE_REQUIRED_ERROR) {
    useDesktopGoogleTasksStore.setState({ isScopeRequired: true, syncError: null });
    return;
  }
  if (err instanceof Error && err.message === 'NO_TOKEN') {
    return;
  }
  const message = err instanceof Error ? err.message : fallbackMessage;
  console.warn('[googleTasksDesktopService]', err);
  useDesktopGoogleTasksStore.setState({ syncError: message });
}

export async function refreshDesktopGoogleTaskLists(): Promise<void> {
  if (!getActiveDesktopProfile()?.googleDriveConnected) return;
  useDesktopGoogleTasksStore.setState({ isLoadingLists: true, syncError: null });
  try {
    const token = await provideFreshDesktopGoogleToken(false);
    if (!token) throw new Error('NO_TOKEN');
    tasksApiClient.setAccessToken(token);

    const lists = await tasksApiClient.listTaskLists();
    const prevState = useDesktopGoogleTasksStore.getState();
    const nextMappings = mergeGoogleListsWithProjects(
      lists,
      prevState.mappings,
      useTasksStore.getState().projects,
    );
    useDesktopGoogleTasksStore.setState({
      availableLists: lists,
      mappings: nextMappings,
      isScopeRequired: false,
      syncError: null,
    });
    writePersistedConfig(useDesktopGoogleTasksStore.getState());
  } catch (err) {
    handleGoogleTasksError(err, 'Failed loading Google Tasks lists.');
  } finally {
    useDesktopGoogleTasksStore.setState({ isLoadingLists: false });
  }
}

export function updateDesktopGoogleTaskListMapping(
  googleTaskListId: string,
  patch: Partial<Pick<GoogleTaskListMapping, 'isEnabled' | 'targetType' | 'projectId'>>,
): void {
  const state = useDesktopGoogleTasksStore.getState();
  const nextMappings = state.mappings.map((m) =>
    m.googleTaskListId === googleTaskListId ? { ...m, ...patch } : m,
  );
  useDesktopGoogleTasksStore.setState({ mappings: nextMappings, syncError: null });
  writePersistedConfig(useDesktopGoogleTasksStore.getState());
  if (patch.isEnabled !== false && nextMappings.some((m) => m.isEnabled)) {
    void syncDesktopGoogleTasksNow();
  }
}

export async function createProjectForDesktopGoogleList(
  listId: string,
  listTitle: string,
): Promise<void> {
  const store = useTasksStore.getState();
  const existing = store.projects.find(
    (p) =>
      p.status !== 'archived' &&
      (p.googleTaskListId === listId || p.name.trim().toLowerCase() === listTitle.trim().toLowerCase()),
  );
  let targetProjectId = existing?.id;
  if (!targetProjectId) {
    const created = await store.addProject(listTitle.trim() || 'Google Tasks', DEFAULT_PROJECT_COLOR);
    if (!created) return;
    await store.updateProject(created.id, { googleTaskListId: listId });
    targetProjectId = created.id;
  }
  updateDesktopGoogleTaskListMapping(listId, {
    isEnabled: true,
    targetType: 'project',
    projectId: targetProjectId,
  });
}

export async function syncDesktopGoogleTasksNow(options?: {
  forceFullSync?: boolean;
}): Promise<boolean> {
  if (syncInFlight) return syncInFlight;
  if (!getActiveDesktopProfile()?.googleDriveConnected || !hasEnabledDesktopGoogleTaskMappings()) {
    return false;
  }

  syncInFlight = (async (): Promise<boolean> => {
    useDesktopGoogleTasksStore.setState({ isSyncing: true, syncError: null });
    try {
      const token = await provideFreshDesktopGoogleToken(false);
      if (!token) throw new Error('NO_TOKEN');
      tasksApiClient.setAccessToken(token);

      const gtState = useDesktopGoogleTasksStore.getState();
      const taskState = useTasksStore.getState();
      const snapshotTasks = taskState.tasks;
      const activeProjects = taskState.projects.filter((p) => p.status !== 'archived');
      const enrichedIds = new Set<string>();
      const pendingNewProjectByTaskId = new Map<string, string>();
      const result = await syncGoogleTasksTwoWay<Task>({
        tasks: snapshotTasks,
        tombstones: taskState.tombstones,
        config: {
          isEnabled: gtState.isEnabled,
          mappings: gtState.mappings,
          links: gtState.links,
          lastSyncedAt: gtState.lastSyncedAt,
        },
        apiClient: tasksApiClient,
        createLocalTask: (fields) => {
          const { task, wasEnriched, newProjectName } = enrichImportedGoogleTask(fields, {
            knownProjects: activeProjects,
          });
          if (wasEnriched) enrichedIds.add(task.id);
          if (newProjectName) pendingNewProjectByTaskId.set(task.id, newProjectName);
          return task;
        },
        forceFullSync: options?.forceFullSync,
      });

      isApplyingGoogleMerge = true;
      let enrichedTasks = result.tasks;
      try {
        enrichedTasks = await resolveAndAssignEnrichedProjects({
          tasks: result.tasks,
          enrichedIds,
          pendingNewProjectByTaskId,
          getProjects: () => useTasksStore.getState().projects,
          createProject: (name) => useTasksStore.getState().addProject(name, DEFAULT_PROJECT_COLOR),
        });
      } finally {
        isApplyingGoogleMerge = false;
      }

      const patched = await patchEnrichedGoogleTasksImmediately({
        tasks: enrichedTasks,
        enrichedIds,
        links: result.links,
        apiClient: tasksApiClient,
      });

      const latestState = useTasksStore.getState();
      const merged = mergeGoogleSyncWithLatestLocal({
        snapshotTasks,
        latestTasks: latestState.tasks,
        latestTombstones: latestState.tombstones,
        syncedTasks: patched.tasks,
        syncedTombstones: result.tombstones,
      });

      if (result.shouldSaveLocal) {
        isApplyingGoogleMerge = true;
        try {
          await useTasksStore.getState().applyExternalTasksData({
            schemaVersion: 2,
            tasks: merged.tasks,
            projects: useTasksStore.getState().projects,
            tags: useTasksStore.getState().globalTags,
            tombstones: merged.tombstones,
            updatedAt: Date.now(),
          });
        } finally {
          isApplyingGoogleMerge = false;
        }
      }

      const syncedAt = Date.now();
      useDesktopGoogleTasksStore.setState({
        mappings: result.mappings,
        links: patched.links,
        lastSyncedAt: syncedAt,
        isScopeRequired: false,
        syncError: null,
      });
      writePersistedConfig(useDesktopGoogleTasksStore.getState());
      return result.shouldSaveLocal;
    } catch (err) {
      handleGoogleTasksError(err, 'Google Tasks sync failed.');
      return false;
    } finally {
      useDesktopGoogleTasksStore.setState({ isSyncing: false });
      syncInFlight = null;
    }
  })();

  return syncInFlight;
}
