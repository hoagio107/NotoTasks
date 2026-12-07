import { create } from 'zustand';
import { DriveSyncManager, reconcileTasksSyncData } from '@notoplus/core';
import { useTasksStore } from '@notoplus/tasks';
import type { GlobalTag, Project, Task, TasksData } from '@notoplus/tasks';
import { signInDesktopGooglePKCE } from '@/api/googleDesktopOAuth';
import { registerVaultDirectoryScope } from '@/api/vaultAdapter';
import { tasksDb } from '@/api/tasksDb';
import { getActiveAccountSyncDir, getDbKey } from '@/api/db/helpers';
import { useAuthStore } from '@/stores/useAuthStore';
import {
  getActiveDesktopProfile,
  provideFreshDesktopGoogleToken,
} from './desktopGoogleTokenProvider';
import {
  hasEnabledDesktopGoogleTaskMappings,
  hydrateDesktopGoogleTasksState,
  isApplyingDesktopGoogleTasksMerge,
  refreshDesktopGoogleTaskLists,
  resetDesktopGoogleTasksSession,
  syncDesktopGoogleTasksNow,
} from './googleTasksDesktopService';

const SYNC_PUSH_DEBOUNCE_MS = 2_500;
const FOCUS_RECONCILE_COOLDOWN_MS = 10_000;
const GOOGLE_TASKS_AUTO_POLL_MS = 30_000;

interface DesktopSyncState {
  isSyncing: boolean;
  lastSyncedAt: number | null;
  syncError: string | null;
}

export const useDesktopSyncStore = create<DesktopSyncState>(() => ({
  isSyncing: false,
  lastSyncedAt: null,
  syncError: null,
}));

const driveManager = new DriveSyncManager();
driveManager.setTokenProvider(provideFreshDesktopGoogleToken);

let isOrchestratorInitialized = false;
let isApplyingExternalMerge = false;
let hasPendingLocalMutation = false;
let syncInFlightPromise: Promise<void> | null = null;
let pushDebounceTimer: ReturnType<typeof setTimeout> | null = null;
let lastFocusReconcileAt = 0;

function isRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === 'object' && val !== null && !Array.isArray(val);
}

function normalizeRemoteTasksPayload(raw: unknown): TasksData | null {
  if (!isRecord(raw)) return null;
  return {
    schemaVersion: typeof raw.schemaVersion === 'number' ? raw.schemaVersion : 1,
    tasks: Array.isArray(raw.tasks) ? (raw.tasks as Task[]) : [],
    projects: Array.isArray(raw.projects) ? (raw.projects as Project[]) : [],
    tags: Array.isArray(raw.tags) ? (raw.tags as GlobalTag[]) : undefined,
    tombstones: isRecord(raw.tombstones) ? (raw.tombstones as TasksData['tombstones']) : undefined,
    updatedAt: typeof raw.updatedAt === 'number' ? raw.updatedAt : undefined,
  };
}

function buildLocalTasksPayload(): TasksData {
  const state = useTasksStore.getState();
  return {
    schemaVersion: 2,
    tasks: state.tasks,
    projects: state.projects,
    tags: state.globalTags,
    tombstones: state.tombstones,
    updatedAt: Date.now(),
  };
}

export async function connectDesktopGoogleDrive(): Promise<void> {
  useDesktopSyncStore.setState({ isSyncing: true, syncError: null });
  try {
    const tokens = await signInDesktopGooglePKCE();
    driveManager.setAccessToken(tokens.accessToken);
    resetDesktopGoogleTasksSession();
    useAuthStore.getState().updateActiveAccount({
      googleDriveConnected: true,
      googleEmail: tokens.email,
      googleAccessToken: tokens.accessToken,
      googleRefreshToken: tokens.refreshToken,
      googleTokenExpiresAt: tokens.expiresAt,
    });
    await refreshDesktopGoogleTaskLists();
    await syncDesktopTasksWithDriveNow();
  } catch (err) {
    const message = err instanceof Error ? err.message : 'Google Drive connection failed.';
    useDesktopSyncStore.setState({ syncError: message });
    throw err;
  } finally {
    useDesktopSyncStore.setState({ isSyncing: false });
  }
}

export function disconnectDesktopGoogleDrive(): void {
  driveManager.setAccessToken(null);
  resetDesktopGoogleTasksSession();
  useAuthStore.getState().updateActiveAccount({
    googleDriveConnected: false,
    googleAccessToken: undefined,
    googleRefreshToken: undefined,
    googleTokenExpiresAt: undefined,
  });
  useDesktopSyncStore.setState({ syncError: null });
}

async function executeDrivePullReconcilePush(): Promise<void> {
  const remoteRaw = await driveManager.pullFromDrive();
  const remotePayload = normalizeRemoteTasksPayload(remoteRaw);
  const localPayload = buildLocalTasksPayload();
  hasPendingLocalMutation = false;
  const reconciled = reconcileTasksSyncData(localPayload, remotePayload);

  if (reconciled.shouldSaveLocal) {
    isApplyingExternalMerge = true;
    try {
      await useTasksStore.getState().applyExternalTasksData(reconciled.merged);
    } finally {
      isApplyingExternalMerge = false;
    }
  }

  let didGoogleChange = false;
  if (hasEnabledDesktopGoogleTaskMappings()) {
    didGoogleChange = await syncDesktopGoogleTasksNow();
  }

  const payloadToPush = didGoogleChange ? buildLocalTasksPayload() : reconciled.merged;
  const hasLocalContent =
    payloadToPush.tasks.length > 0 ||
    payloadToPush.projects.length > 0 ||
    (payloadToPush.tags?.length ?? 0) > 0;

  if (reconciled.shouldPushRemote || didGoogleChange || (!remotePayload && hasLocalContent)) {
    await driveManager.pushToDrive(payloadToPush);
  }
}

export async function syncDesktopTasksWithDriveNow(): Promise<void> {
  if (syncInFlightPromise) return syncInFlightPromise;
  const profile = getActiveDesktopProfile();
  if (!profile?.googleDriveConnected) return;

  syncInFlightPromise = (async () => {
    useDesktopSyncStore.setState({ isSyncing: true, syncError: null });
    try {
      const token = await provideFreshDesktopGoogleToken(false);
      if (!token) {
        throw new Error('Google Drive session expired. Please reconnect your Google account.');
      }
      driveManager.setAccessToken(token);
      await executeDrivePullReconcilePush();

      const syncedAt = Date.now();
      useAuthStore.getState().updateActiveAccount({ lastDriveSyncAt: syncedAt });
      useDesktopSyncStore.setState({ lastSyncedAt: syncedAt, syncError: null });
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Cloud sync failed.';
      console.warn('[desktopSyncOrchestrator] Drive sync error:', err);
      useDesktopSyncStore.setState({ syncError: message });
    } finally {
      useDesktopSyncStore.setState({ isSyncing: false });
      syncInFlightPromise = null;
      if (hasPendingLocalMutation) {
        hasPendingLocalMutation = false;
        if (pushDebounceTimer) clearTimeout(pushDebounceTimer);
        pushDebounceTimer = setTimeout(() => {
          void syncDesktopTasksWithDriveNow();
        }, SYNC_PUSH_DEBOUNCE_MS);
      }
    }
  })();

  return syncInFlightPromise;
}

export async function reconcileVaultTasksFromDisk(): Promise<void> {
  if (!getActiveAccountSyncDir()) return;
  try {
    const diskData = await tasksDb.getTasks();
    const localData = buildLocalTasksPayload();
    const reconciled = reconcileTasksSyncData(localData, diskData);
    if (reconciled.shouldSaveLocal) {
      isApplyingExternalMerge = true;
      try {
        await useTasksStore.getState().applyExternalTasksData(reconciled.merged);
      } finally {
        isApplyingExternalMerge = false;
      }
    }
  } catch (err) {
    console.warn('[desktopSyncOrchestrator] Vault tasks reconciliation warning:', err);
  }
}

export async function initDesktopSyncOrchestrator(): Promise<void> {
  const customSyncDir = getActiveAccountSyncDir();
  const customDataDir =
    typeof window !== 'undefined'
      ? window.localStorage.getItem(getDbKey('localnote-data-dir'))
      : null;

  if (customSyncDir) {
    await registerVaultDirectoryScope(customSyncDir);
  }
  if (customDataDir && customDataDir !== 'Default') {
    await registerVaultDirectoryScope(customDataDir);
  }

  hydrateDesktopGoogleTasksState();

  if (isOrchestratorInitialized) return;
  isOrchestratorInitialized = true;

  const profile = getActiveDesktopProfile();
  if (profile?.lastDriveSyncAt) {
    useDesktopSyncStore.setState({ lastSyncedAt: profile.lastDriveSyncAt });
  }

  useTasksStore.subscribeAfterSave(() => {
    if (isApplyingExternalMerge || isApplyingDesktopGoogleTasksMerge()) return;
    if (!getActiveDesktopProfile()?.googleDriveConnected) return;
    hasPendingLocalMutation = true;
    if (syncInFlightPromise) return;
    if (pushDebounceTimer) clearTimeout(pushDebounceTimer);
    pushDebounceTimer = setTimeout(() => {
      void syncDesktopTasksWithDriveNow();
    }, SYNC_PUSH_DEBOUNCE_MS);
  });

  if (typeof window !== 'undefined') {
    window.addEventListener('focus', () => {
      const now = Date.now();
      if (now - lastFocusReconcileAt < FOCUS_RECONCILE_COOLDOWN_MS) return;
      lastFocusReconcileAt = now;
      void reconcileVaultTasksFromDisk();
      if (getActiveDesktopProfile()?.googleDriveConnected) {
        void syncDesktopTasksWithDriveNow();
      }
    });

    window.setInterval(() => {
      if (typeof document !== 'undefined' && document.visibilityState !== 'visible') return;
      if (syncInFlightPromise || !getActiveDesktopProfile()?.googleDriveConnected) return;
      if (!hasEnabledDesktopGoogleTaskMappings()) return;
      // Always pull Drive first so cross-device googleTaskId links arrive before Google Tasks sync.
      void syncDesktopTasksWithDriveNow();
    }, GOOGLE_TASKS_AUTO_POLL_MS);
  }

  if (profile?.googleDriveConnected) {
    void syncDesktopTasksWithDriveNow();
  }
}
