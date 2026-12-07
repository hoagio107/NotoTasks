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
import { getCachedAlarmPreferences } from '@/api/alarmPreferences';
import { mobileStorageAdapter } from '@/api/mobileStorageAdapter';
import { LIGHT_THEME_COLORS } from '@/constants/theme';
import { mobileGoogleAuth } from './MobileGoogleAuth';

const MOBILE_GTASKS_CONFIG_KEY = 'notoplus_mobile_google_tasks_sync_v1';

interface MobileGoogleTasksState {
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

export const useMobileGoogleTasksStore = create<MobileGoogleTasksState>(() => ({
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

const mobileTasksApi = new GoogleTasksApiClient();
mobileTasksApi.setTokenProvider((forceRefresh) =>
  mobileGoogleAuth.getAccessToken(Boolean(forceRefresh)),
);

let syncInFlight: Promise<boolean> | null = null;
let isApplyingGoogleMerge = false;
let hasHydratedConfig = false;

export function isApplyingMobileGoogleTasksMerge(): boolean {
  return isApplyingGoogleMerge;
}

export function hasEnabledMobileGoogleTaskMappings(): boolean {
  const { isEnabled, mappings } = useMobileGoogleTasksStore.getState();
  return isEnabled && mappings.some((m) => m.isEnabled);
}

async function persistMobileConfig(): Promise<void> {
  const state = useMobileGoogleTasksStore.getState();
  const payload: GoogleTasksSyncConfig = {
    isEnabled: state.isEnabled,
    mappings: state.mappings,
    links: state.links,
    lastSyncedAt: state.lastSyncedAt,
  };
  await mobileStorageAdapter.setItem(MOBILE_GTASKS_CONFIG_KEY, JSON.stringify(payload));
}

export async function hydrateMobileGoogleTasksState(): Promise<void> {
  if (hasHydratedConfig) return;
  hasHydratedConfig = true;
  try {
    const raw = await mobileStorageAdapter.getItem(MOBILE_GTASKS_CONFIG_KEY);
    if (!raw) return;
    const parsed = JSON.parse(raw) as Partial<GoogleTasksSyncConfig>;
    useMobileGoogleTasksStore.setState({
      isEnabled: typeof parsed.isEnabled === 'boolean' ? parsed.isEnabled : true,
      mappings: Array.isArray(parsed.mappings) ? parsed.mappings : [],
      links: parsed.links && typeof parsed.links === 'object' ? parsed.links : {},
      lastSyncedAt: typeof parsed.lastSyncedAt === 'number' ? parsed.lastSyncedAt : null,
    });
  } catch (err) {
    console.warn('[MobileGoogleTasksSync] Failed hydrating config:', err);
  }
}

function recordGoogleTasksFailure(err: unknown, fallback: string): void {
  if (err instanceof Error && err.message === GOOGLE_TASKS_SCOPE_REQUIRED_ERROR) {
    useMobileGoogleTasksStore.setState({ isScopeRequired: true, syncError: null });
    return;
  }
  if (err instanceof Error && err.message === 'NO_TOKEN') return;
  console.warn('[MobileGoogleTasksSync]', err);
  useMobileGoogleTasksStore.setState({
    syncError: err instanceof Error ? err.message : fallback,
  });
}

export async function refreshMobileGoogleTaskLists(): Promise<void> {
  await hydrateMobileGoogleTasksState();
  const isConnected = await mobileGoogleAuth.hasStoredConnection();
  if (!isConnected) return;

  useMobileGoogleTasksStore.setState({ isLoadingLists: true, syncError: null });
  try {
    const token = await mobileGoogleAuth.getAccessToken(false);
    if (!token) throw new Error('NO_TOKEN');
    mobileTasksApi.setAccessToken(token);

    const lists = await mobileTasksApi.listTaskLists();
    const nextMappings = mergeGoogleListsWithProjects(
      lists,
      useMobileGoogleTasksStore.getState().mappings,
      useTasksStore.getState().projects,
    );
    useMobileGoogleTasksStore.setState({
      availableLists: lists,
      mappings: nextMappings,
      isScopeRequired: false,
      syncError: null,
    });
    await persistMobileConfig();
  } catch (err) {
    recordGoogleTasksFailure(err, 'Failed loading Google Tasks lists.');
  } finally {
    useMobileGoogleTasksStore.setState({ isLoadingLists: false });
  }
}

export async function grantMobileGoogleTasksAccess(): Promise<void> {
  const token = await mobileGoogleAuth.requestGoogleTasksScope();
  if (!token) return;
  mobileTasksApi.setAccessToken(token);
  useMobileGoogleTasksStore.setState({ isScopeRequired: false, syncError: null });
  await refreshMobileGoogleTaskLists();
  if (hasEnabledMobileGoogleTaskMappings()) {
    await syncMobileGoogleTasksNow();
  }
}

export async function updateMobileGoogleTaskListMapping(
  googleTaskListId: string,
  patch: Partial<Pick<GoogleTaskListMapping, 'isEnabled' | 'targetType' | 'projectId'>>,
): Promise<void> {
  const nextMappings = useMobileGoogleTasksStore
    .getState()
    .mappings.map((m) => (m.googleTaskListId === googleTaskListId ? { ...m, ...patch } : m));
  useMobileGoogleTasksStore.setState({ mappings: nextMappings, syncError: null });
  await persistMobileConfig();
  if (patch.isEnabled !== false && nextMappings.some((m) => m.isEnabled)) {
    await syncMobileGoogleTasksNow();
  }
}

export async function createProjectForMobileGoogleList(
  listId: string,
  listTitle: string,
): Promise<void> {
  const store = useTasksStore.getState();
  const normalizedTitle = listTitle.trim().toLowerCase();
  const existing = store.projects.find(
    (p) =>
      p.status !== 'archived' &&
      (p.googleTaskListId === listId || p.name.trim().toLowerCase() === normalizedTitle),
  );
  let targetProjectId = existing?.id;
  if (!targetProjectId) {
    const created = await store.addProject(
      listTitle.trim() || 'Google Tasks',
      LIGHT_THEME_COLORS.info,
      'folder',
    );
    if (!created) return;
    await store.updateProject(created.id, { googleTaskListId: listId });
    targetProjectId = created.id;
  }
  await updateMobileGoogleTaskListMapping(listId, {
    isEnabled: true,
    targetType: 'project',
    projectId: targetProjectId,
  });
}

export async function syncMobileGoogleTasksNow(options?: {
  forceFullSync?: boolean;
}): Promise<boolean> {
  if (syncInFlight) return syncInFlight;
  await hydrateMobileGoogleTasksState();
  if (!hasEnabledMobileGoogleTaskMappings()) return false;
  const isConnected = await mobileGoogleAuth.hasStoredConnection();
  if (!isConnected) return false;

  syncInFlight = (async (): Promise<boolean> => {
    useMobileGoogleTasksStore.setState({ isSyncing: true, syncError: null });
    try {
      const token = await mobileGoogleAuth.getAccessToken(false);
      if (!token) throw new Error('NO_TOKEN');
      mobileTasksApi.setAccessToken(token);

      const gtState = useMobileGoogleTasksStore.getState();
      const taskState = useTasksStore.getState();
      const snapshotTasks = taskState.tasks;
      const activeProjects = taskState.projects.filter((p) => p.status !== 'archived');
      const alarmPrefs = getCachedAlarmPreferences();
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
        apiClient: mobileTasksApi,
        createLocalTask: (fields) => {
          const { task, wasEnriched, newProjectName } = enrichImportedGoogleTask(fields, {
            defaultRingtonePath: alarmPrefs.defaultRingtoneUri || undefined,
            defaultSnoozeMinutes: alarmPrefs.defaultSnoozeMinutes,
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
          createProject: (name) =>
            useTasksStore.getState().addProject(name, LIGHT_THEME_COLORS.info, 'folder'),
        });
      } finally {
        isApplyingGoogleMerge = false;
      }

      const patched = await patchEnrichedGoogleTasksImmediately({
        tasks: enrichedTasks,
        enrichedIds,
        links: result.links,
        apiClient: mobileTasksApi,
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

      useMobileGoogleTasksStore.setState({
        mappings: result.mappings,
        links: patched.links,
        lastSyncedAt: Date.now(),
        isScopeRequired: false,
        syncError: null,
      });
      await persistMobileConfig();
      return result.shouldSaveLocal;
    } catch (err) {
      recordGoogleTasksFailure(err, 'Google Tasks sync failed.');
      return false;
    } finally {
      useMobileGoogleTasksStore.setState({ isSyncing: false });
      syncInFlight = null;
    }
  })();

  return syncInFlight;
}
