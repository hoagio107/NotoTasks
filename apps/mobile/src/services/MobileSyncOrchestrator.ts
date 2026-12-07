import { AppState, type AppStateStatus, type NativeEventSubscription } from 'react-native';
import {
  driveSyncManager,
  reconcileTasksSyncData,
  type CanonicalSyncPayload,
  type EntityTombstones,
  type SyncData,
} from '@notoplus/core';
import {
  useTasksStore,
  type GlobalTag,
  type Project,
  type Task,
} from '@notoplus/tasks';
import { SYNC_DEBOUNCE_MS, SYNC_RESUME_COOLDOWN_MS } from '@/constants/tasks';
import { mobileStorageAdapter } from '@/api/mobileStorageAdapter';
import { mobileGoogleAuth } from './MobileGoogleAuth';
import {
  hasEnabledMobileGoogleTaskMappings,
  hydrateMobileGoogleTasksState,
  isApplyingMobileGoogleTasksMerge,
  syncMobileGoogleTasksNow,
} from './MobileGoogleTasksSync';
import { useSyncStatusStore } from './syncStatusStore';

const LAST_SYNC_AT_KEY = 'notoplus_last_drive_sync_at';
const GOOGLE_TASKS_POLL_MS = 30_000;

type MobileCanonicalPayload = CanonicalSyncPayload<Task, Project, GlobalTag>;

function buildLocalSyncPayload(): MobileCanonicalPayload {
  const state = useTasksStore.getState();
  return {
    schemaVersion: 2,
    tasks: state.tasks,
    projects: state.projects,
    tags: state.globalTags,
    tombstones: state.tombstones,
  };
}

function isObjectWithStringId(item: unknown): item is { id: string } {
  return (
    typeof item === 'object' &&
    item !== null &&
    'id' in item &&
    typeof (item as { id: unknown }).id === 'string'
  );
}

function toTypedRemotePayload(
  raw: SyncData | CanonicalSyncPayload | null,
): MobileCanonicalPayload | null {
  if (!raw || typeof raw !== 'object') return null;
  const tasks = Array.isArray(raw.tasks)
    ? (raw.tasks.filter(isObjectWithStringId) as Task[])
    : [];
  const projects = Array.isArray(raw.projects)
    ? (raw.projects.filter(isObjectWithStringId) as Project[])
    : [];
  const tags = Array.isArray(raw.tags)
    ? (raw.tags.filter(isObjectWithStringId) as GlobalTag[])
    : [];
  const rawTombstones = 'tombstones' in raw ? raw.tombstones : undefined;
  const tombstones =
    typeof rawTombstones === 'object' && rawTombstones !== null
      ? (rawTombstones as EntityTombstones)
      : undefined;
  const rawSchemaVersion = 'schemaVersion' in raw ? raw.schemaVersion : undefined;

  return {
    schemaVersion: typeof rawSchemaVersion === 'number' ? rawSchemaVersion : undefined,
    tasks,
    projects,
    tags,
    tombstones,
    updatedAt: typeof raw.updatedAt === 'number' ? raw.updatedAt : undefined,
  };
}

export class MobileSyncOrchestrator {
  private appStateSubscription: NativeEventSubscription | undefined;
  private unsubscribeAfterSave: (() => void) | null = null;
  private pushDebounceTimer: ReturnType<typeof setTimeout> | null = null;
  private googleTasksPollTimer: ReturnType<typeof setInterval> | null = null;
  private isSyncInFlight = false;
  private isApplyingExternal = false;
  private isLocalDirty = false;
  private hasPendingPush = false;
  private lastResumePullAt = 0;

  init(): void {
    driveSyncManager.setTokenProvider(async (forceRefresh?: boolean) => {
      const token = await mobileGoogleAuth.getAccessToken(Boolean(forceRefresh));
      if (token) {
        driveSyncManager.setAccessToken(token);
      }
      return token;
    });

    void hydrateMobileGoogleTasksState();
    void this.loadLastSyncTimestamp();
    this.lastResumePullAt = Date.now();
    void this.pullAndReconcile();

    this.appStateSubscription = AppState.addEventListener('change', this.handleAppStateChange);

    if (this.unsubscribeAfterSave) {
      this.unsubscribeAfterSave();
    }
    this.unsubscribeAfterSave = useTasksStore.subscribeAfterSave(() => {
      if (this.isApplyingExternal || isApplyingMobileGoogleTasksMerge()) return;
      this.isLocalDirty = true;

      if (this.isSyncInFlight) {
        this.hasPendingPush = true;
        return;
      }

      if (this.pushDebounceTimer) clearTimeout(this.pushDebounceTimer);
      this.pushDebounceTimer = setTimeout(() => {
        this.pushDebounceTimer = null;
        void this.syncNow();
      }, SYNC_DEBOUNCE_MS);
    });

    if (this.googleTasksPollTimer) clearInterval(this.googleTasksPollTimer);
    this.googleTasksPollTimer = setInterval(() => {
      if (AppState.currentState !== 'active' || this.isSyncInFlight) return;
      if (!hasEnabledMobileGoogleTaskMappings()) return;
      // Always run full Drive -> Google Tasks -> Drive pipeline so cross-device googleTaskId links arrive first.
      void this.syncNow();
    }, GOOGLE_TASKS_POLL_MS);
  }

  destroy(): void {
    if (this.appStateSubscription) {
      this.appStateSubscription.remove();
      this.appStateSubscription = undefined;
    }
    if (this.unsubscribeAfterSave) {
      this.unsubscribeAfterSave();
      this.unsubscribeAfterSave = null;
    }
    if (this.pushDebounceTimer) {
      clearTimeout(this.pushDebounceTimer);
      this.pushDebounceTimer = null;
    }
    if (this.googleTasksPollTimer) {
      clearInterval(this.googleTasksPollTimer);
      this.googleTasksPollTimer = null;
    }
    driveSyncManager.setTokenProvider(null);
  }

  private async loadLastSyncTimestamp(): Promise<void> {
    const raw = await mobileStorageAdapter.getItem(LAST_SYNC_AT_KEY);
    if (!raw) return;
    const ts = Number(raw);
    if (!Number.isNaN(ts) && ts > 0) {
      useSyncStatusStore.getState().setSyncSuccess(ts);
    }
  }

  private handleAppStateChange = async (nextAppState: AppStateStatus): Promise<void> => {
    if (nextAppState === 'background' || nextAppState === 'inactive') {
      if (this.pushDebounceTimer) {
        clearTimeout(this.pushDebounceTimer);
        this.pushDebounceTimer = null;
      }
      if (this.isLocalDirty) {
        await this.syncNow();
      }
      return;
    }

    if (nextAppState === 'active') {
      const now = Date.now();
      if (now - this.lastResumePullAt < SYNC_RESUME_COOLDOWN_MS) return;
      this.lastResumePullAt = now;
      await this.pullAndReconcile();
    }
  };

  private async recordSyncSuccess(): Promise<void> {
    const syncedAt = Date.now();
    await mobileStorageAdapter.setItem(LAST_SYNC_AT_KEY, String(syncedAt));
    useSyncStatusStore.getState().setSyncSuccess(syncedAt);
  }

  private handleSyncFailure(err: unknown, contextLabel: string, fallbackMsg: string): void {
    if (err instanceof Error && (err.message === 'NO_TOKEN' || err.message === 'UNAUTHORIZED')) {
      useSyncStatusStore.getState().setSyncError(
        err.message === 'UNAUTHORIZED' ? fallbackMsg : null,
      );
      return;
    }
    console.warn(contextLabel, err);
    useSyncStatusStore
      .getState()
      .setSyncError(err instanceof Error ? err.message : fallbackMsg);
  }

  private async executePullReconcilePush(): Promise<void> {
    const token = await mobileGoogleAuth.getAccessToken(false);
    if (!token) throw new Error('NO_TOKEN');
    driveSyncManager.setAccessToken(token);

    // Reconcile Drive snapshot FIRST so tasks + googleTaskId links from other devices arrive before Google Tasks sync.
    const rawRemote = await driveSyncManager.pullFromDrive();
    const remotePayload = toTypedRemotePayload(rawRemote);
    const localPayload = buildLocalSyncPayload();
    const { merged, shouldSaveLocal, shouldPushRemote } = reconcileTasksSyncData(
      localPayload,
      remotePayload,
      Date.now(),
    );

    if (shouldSaveLocal) {
      this.isApplyingExternal = true;
      try {
        await useTasksStore.getState().applyExternalTasksData({
          schemaVersion: merged.schemaVersion,
          tasks: merged.tasks,
          projects: merged.projects,
          tags: merged.tags,
          tombstones: merged.tombstones,
          updatedAt: merged.updatedAt,
        });
      } finally {
        this.isApplyingExternal = false;
      }
    }

    let didGoogleChange = false;
    await hydrateMobileGoogleTasksState();
    if (hasEnabledMobileGoogleTaskMappings()) {
      didGoogleChange = await syncMobileGoogleTasksNow();
    }

    const pushPayload = didGoogleChange ? { schemaVersion: 2, ...buildLocalSyncPayload(), updatedAt: Date.now() } : merged;
    if (shouldPushRemote || didGoogleChange) {
      await driveSyncManager.pushToDrive(pushPayload);
    }

    if (!this.hasPendingPush) {
      this.isLocalDirty = false;
    }
  }

  async syncNow(): Promise<void> {
    if (this.isSyncInFlight) {
      if (this.isLocalDirty) {
        this.hasPendingPush = true;
      }
      return;
    }

    const isConnected = await mobileGoogleAuth.hasStoredConnection();
    if (!isConnected) return;

    if (this.pushDebounceTimer) {
      clearTimeout(this.pushDebounceTimer);
      this.pushDebounceTimer = null;
    }

    this.isSyncInFlight = true;
    this.hasPendingPush = false;
    useSyncStatusStore.getState().setSyncing(true);

    try {
      await this.executePullReconcilePush();
      await this.recordSyncSuccess();
    } catch (err) {
      this.handleSyncFailure(err, 'Google Drive sync failed', 'Google Drive sync error');
    } finally {
      this.isSyncInFlight = false;
      if (this.hasPendingPush) {
        this.hasPendingPush = false;
        this.isLocalDirty = true;
        void this.syncNow();
      }
    }
  }

  async pullAndReconcile(): Promise<void> {
    await this.syncNow();
  }

  async pullOnStart(): Promise<void> {
    await this.pullAndReconcile();
  }

  async pushToDrive(): Promise<void> {
    if (!this.isLocalDirty) return;
    await this.syncNow();
  }
}

export const mobileSyncOrchestrator = new MobileSyncOrchestrator();
