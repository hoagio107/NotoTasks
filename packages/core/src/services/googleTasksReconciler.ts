import { reconcileSingleMapping } from './googleTasksListProcessor';
import { deduplicateTasksCollection } from './syncTaskDeduplicator';
import {
  GOOGLE_TASKS_COMPLETED_LOOKBACK_MS,
  type GoogleSyncTaskRecord,
  type GoogleTaskLinkEntry,
  type GoogleTaskListMapping,
  type GoogleTasksSyncInput,
  type GoogleTasksSyncResult,
  type GoogleTasksSyncStats,
  type IGoogleTasksApiClient,
} from './googleTasksTypes';
import type { EntityTombstones } from './syncReconciler';

const INCREMENTAL_SKEW_BUFFER_MS = 60_000;

interface PrimaryDestinationMap {
  inboxListId: string | undefined;
  projectToListId: Map<string, string>;
}

function buildPrimaryDestinationMap(enabledMappings: GoogleTaskListMapping[]): PrimaryDestinationMap {
  let inboxListId: string | undefined;
  const projectToListId = new Map<string, string>();

  for (const mapping of enabledMappings) {
    if (mapping.targetType === 'inbox') {
      if (!inboxListId) inboxListId = mapping.googleTaskListId;
    } else if (mapping.projectId && !projectToListId.has(mapping.projectId)) {
      projectToListId.set(mapping.projectId, mapping.googleTaskListId);
    }
  }
  return { inboxListId, projectToListId };
}

function resolveDesiredListForTask(
  task: GoogleSyncTaskRecord,
  destinations: PrimaryDestinationMap,
): string | undefined {
  if (!task.projectId) return destinations.inboxListId;
  return destinations.projectToListId.get(task.projectId);
}

function deduplicateLocalLinkedTasks<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  taskTombstones: Record<string, number>,
  links: Record<string, GoogleTaskLinkEntry>,
  nowMs: number,
): boolean {
  const winnerByRemoteKey = new Map<string, TTask>();
  let didMutate = false;

  for (const task of Array.from(tasksById.values())) {
    if (!task.googleTaskId || !task.googleTaskListId || task.cancelled) continue;
    const remoteKey = `${task.googleTaskListId}:${task.googleTaskId}`;
    const prev = winnerByRemoteKey.get(remoteKey);
    if (!prev) {
      winnerByRemoteKey.set(remoteKey, task);
      continue;
    }
    const keepCurrent = task.updatedAt > prev.updatedAt;
    const loser = keepCurrent ? prev : task;
    const winner = keepCurrent ? task : prev;
    winnerByRemoteKey.set(remoteKey, winner);
    tasksById.delete(loser.id);
    delete links[loser.id];
    taskTombstones[loser.id] = Math.max(taskTombstones[loser.id] ?? 0, nowMs);
    didMutate = true;
  }

  return didMutate;
}

async function flushDeletedLocalLinks<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  links: Record<string, GoogleTaskLinkEntry>,
  apiClient: IGoogleTasksApiClient,
  stats: GoogleTasksSyncStats,
): Promise<Set<string>> {
  const deletedRemoteKeys = new Set<string>();
  const activeRemoteKeys = new Set<string>();
  for (const task of tasksById.values()) {
    if (!task.cancelled && task.googleTaskId && task.googleTaskListId) {
      activeRemoteKeys.add(`${task.googleTaskListId}:${task.googleTaskId}`);
    }
  }

  for (const [localId, link] of Object.entries({ ...links })) {
    const localTask = tasksById.get(localId);
    if (localTask && !localTask.cancelled) continue;
    const remoteKey = `${link.googleTaskListId}:${link.googleTaskId}`;
    // If another active task now owns this remote link (e.g. after Drive dedup), prune stale link only.
    if (activeRemoteKeys.has(remoteKey)) {
      delete links[localId];
      continue;
    }
    await apiClient.deleteTask(link.googleTaskListId, link.googleTaskId);
    deletedRemoteKeys.add(remoteKey);
    delete links[localId];
    stats.pushedDeleted += 1;
  }
  return deletedRemoteKeys;
}

async function flushCrossListMoves<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  links: Record<string, GoogleTaskLinkEntry>,
  enabledListIds: Set<string>,
  destinations: PrimaryDestinationMap,
  deletedRemoteKeys: Set<string>,
  apiClient: IGoogleTasksApiClient,
  stats: GoogleTasksSyncStats,
): Promise<boolean> {
  let didMutateLocal = false;
  for (const [localId, task] of tasksById.entries()) {
    if (!task.googleTaskId || !task.googleTaskListId || task.isVirtualOccurrence || task.cancelled) {
      continue;
    }
    if (!enabledListIds.has(task.googleTaskListId)) continue;
    const desiredListId = resolveDesiredListForTask(task, destinations);
    if (!desiredListId || desiredListId === task.googleTaskListId) continue;

    await apiClient.deleteTask(task.googleTaskListId, task.googleTaskId);
    deletedRemoteKeys.add(`${task.googleTaskListId}:${task.googleTaskId}`);
    delete links[localId];
    tasksById.set(localId, {
      ...task,
      googleTaskId: undefined,
      googleTaskListId: undefined,
      googleRemoteUpdatedAt: undefined,
      googleEtag: undefined,
    });
    stats.pushedDeleted += 1;
    didMutateLocal = true;
  }
  return didMutateLocal;
}

function isPrimaryMappingForTarget(
  mapping: GoogleTaskListMapping,
  destinations: PrimaryDestinationMap,
): boolean {
  if (mapping.targetType === 'inbox') {
    return destinations.inboxListId === mapping.googleTaskListId;
  }
  return Boolean(
    mapping.projectId &&
      destinations.projectToListId.get(mapping.projectId) === mapping.googleTaskListId,
  );
}

function hasUnlinkedLocalTasksForMapping<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  mapping: GoogleTaskListMapping,
  isPrimaryForTarget: boolean,
): boolean {
  if (!isPrimaryForTarget) return false;
  const targetProjectId = mapping.targetType === 'project' ? mapping.projectId : undefined;
  for (const task of tasksById.values()) {
    if (task.googleTaskId || task.isVirtualOccurrence || task.cancelled) continue;
    if (mapping.targetType === 'inbox' ? !task.projectId : task.projectId === targetProjectId) {
      return true;
    }
  }
  return false;
}

function finalizeDedupedSyncResult<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  taskTombstones: Record<string, number>,
  nextLinks: Record<string, GoogleTaskLinkEntry>,
  nowMs: number,
): { tasks: TTask[]; taskTombstones: Record<string, number>; didDeduplicate: boolean } {
  const deduped = deduplicateTasksCollection(Array.from(tasksById.values()), taskTombstones, nowMs);
  if (deduped.didDeduplicate) {
    const survivingIds = new Set(deduped.tasks.map((t) => t.id));
    for (const removedId of Object.keys(nextLinks)) {
      if (!survivingIds.has(removedId)) delete nextLinks[removedId];
    }
  }
  return { tasks: deduped.tasks, taskTombstones: deduped.tombstones, didDeduplicate: deduped.didDeduplicate };
}

export async function syncGoogleTasksTwoWay<
  TTask extends GoogleSyncTaskRecord = GoogleSyncTaskRecord,
>(input: GoogleTasksSyncInput<TTask>): Promise<GoogleTasksSyncResult<TTask>> {
  const nowMs = input.nowMs ?? Date.now();
  const completedLookbackMs = input.completedLookbackMs ?? GOOGLE_TASKS_COMPLETED_LOOKBACK_MS;
  const stats: GoogleTasksSyncStats = {
    pulledCreated: 0, pulledUpdated: 0, pulledDeleted: 0,
    pushedCreated: 0, pushedUpdated: 0, pushedDeleted: 0,
  };
  const nextLinks: Record<string, GoogleTaskLinkEntry> = { ...input.config.links };
  const taskTombstones: Record<string, number> = { ...(input.tombstones?.tasks ?? {}) };
  const nextTombstones: EntityTombstones = {
    projects: { ...(input.tombstones?.projects ?? {}) },
    tags: { ...(input.tombstones?.tags ?? {}) },
    tasks: taskTombstones,
  };

  const enabledMappings = input.config.isEnabled ? input.config.mappings.filter((m) => m.isEnabled) : [];
  if (enabledMappings.length === 0) {
    return { tasks: input.tasks, tombstones: nextTombstones, links: nextLinks, mappings: input.config.mappings, shouldSaveLocal: false, stats };
  }

  const tasksById = new Map<string, TTask>(input.tasks.map((t) => [t.id, t]));
  const enabledListIds = new Set(enabledMappings.map((m) => m.googleTaskListId));
  const destinations = buildPrimaryDestinationMap(enabledMappings);
  let shouldSaveLocal = deduplicateLocalLinkedTasks(tasksById, taskTombstones, nextLinks, nowMs);

  const deletedRemoteKeys = await flushDeletedLocalLinks(tasksById, nextLinks, input.apiClient, stats);
  const didMove = await flushCrossListMoves(tasksById, nextLinks, enabledListIds, destinations, deletedRemoteKeys, input.apiClient, stats);
  if (didMove) shouldSaveLocal = true;

  const shouldForceFull = Boolean(input.forceFullSync);
  const fetchedBatches = await Promise.all(
    enabledMappings.map(async (mapping) => {
      const isPrimaryForTarget = isPrimaryMappingForTarget(mapping, destinations);
      const mustFetchFull =
        shouldForceFull || hasUnlinkedLocalTasksForMapping(tasksById, mapping, isPrimaryForTarget);
      const canUseIncremental =
        !mustFetchFull &&
        typeof mapping.lastSyncedAt === 'number' &&
        mapping.lastSyncedAt > INCREMENTAL_SKEW_BUFFER_MS;
      const updatedMin = canUseIncremental
        ? new Date((mapping.lastSyncedAt ?? 0) - INCREMENTAL_SKEW_BUFFER_MS).toISOString()
        : undefined;
      const remoteTasks = await input.apiClient.listTasks(mapping.googleTaskListId, {
        showCompleted: true, showHidden: true, showDeleted: true, updatedMin,
      });
      return { mapping, isPrimaryForTarget, isIncremental: Boolean(updatedMin), remoteTasks };
    }),
  );

  for (const batch of fetchedBatches) {
    const didChange = await reconcileSingleMapping({
      mapping: batch.mapping,
      isPrimaryForTarget: batch.isPrimaryForTarget,
      isIncremental: batch.isIncremental,
      prefetchedRemoteTasks: batch.remoteTasks,
      tasksById,
      taskTombstones,
      links: nextLinks,
      deletedRemoteKeys,
      apiClient: input.apiClient,
      createLocalTask: input.createLocalTask,
      nowMs,
      completedLookbackMs,
      stats,
    });
    if (didChange) shouldSaveLocal = true;
  }

  const finalDedup = finalizeDedupedSyncResult(tasksById, taskTombstones, nextLinks, nowMs);
  if (finalDedup.didDeduplicate) shouldSaveLocal = true;
  const nextMappings = input.config.mappings.map((m) =>
    enabledListIds.has(m.googleTaskListId) ? { ...m, lastSyncedAt: nowMs } : m,
  );
  return {
    tasks: finalDedup.tasks,
    tombstones: { ...nextTombstones, tasks: finalDedup.taskTombstones },
    links: nextLinks,
    mappings: nextMappings,
    shouldSaveLocal,
    stats,
  };
}
