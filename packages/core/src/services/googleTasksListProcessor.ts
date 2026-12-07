import {
  hasSemanticDiffBetweenLocalAndRemote,
  mapRemoteFieldsToLocalTask,
  parseRfc3339Ms,
} from './googleTasksDateMapper';
import {
  deduplicateExistingLocalSemanticTwins,
  importUnlinkedRemoteTasks,
  type RemoteWinnerPair,
} from './googleTasksImportProcessor';
import {
  patchLocalWinnerToRemote,
  pushNewLocalTasks,
  resolveTargetProjectId,
  syncLocalParentMoves,
} from './googleTasksPushProcessor';
import type {
  GoogleSyncTaskRecord,
  GoogleTaskLinkEntry,
  GoogleTaskListMapping,
  GoogleTaskResource,
  GoogleTasksSyncStats,
  IGoogleTasksApiClient,
} from './googleTasksTypes';

export interface ReconcileMappingContext<TTask extends GoogleSyncTaskRecord> {
  mapping: GoogleTaskListMapping;
  isPrimaryForTarget: boolean;
  isIncremental: boolean;
  prefetchedRemoteTasks: GoogleTaskResource[];
  tasksById: Map<string, TTask>;
  taskTombstones: Record<string, number>;
  links: Record<string, GoogleTaskLinkEntry>;
  deletedRemoteKeys: Set<string>;
  apiClient: IGoogleTasksApiClient;
  createLocalTask: (fields: GoogleSyncTaskRecord) => TTask;
  nowMs: number;
  completedLookbackMs: number;
  stats: GoogleTasksSyncStats;
}

function resolveEffectiveProjectId(
  mapping: GoogleTaskListMapping,
  localTask: GoogleSyncTaskRecord,
): string | undefined {
  if (mapping.targetType === 'inbox' && localTask.projectId) {
    return localTask.projectId;
  }
  return resolveTargetProjectId(mapping);
}

function shouldLocalWinConflict(
  localTask: GoogleSyncTaskRecord,
  remoteUpdatedMs: number,
  prevLink: GoogleTaskLinkEntry | undefined,
): boolean {
  const hasRemoteChanged = prevLink
    ? remoteUpdatedMs > prevLink.remoteUpdatedMs
    : remoteUpdatedMs > (localTask.googleRemoteUpdatedAt ?? 0);
  const hasLocalChanged = prevLink
    ? localTask.updatedAt > prevLink.localUpdatedMs
    : localTask.updatedAt >= remoteUpdatedMs;
  return hasLocalChanged && (!hasRemoteChanged || localTask.updatedAt >= remoteUpdatedMs);
}

async function handleMissingRemoteInIncremental<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  localId: string,
  localTask: TTask,
  remoteById: Map<string, GoogleTaskResource>,
  localWinnerIds: Set<string>,
): Promise<boolean> {
  const targetProjectId = resolveEffectiveProjectId(ctx.mapping, localTask);
  const prevLink = ctx.links[localId];
  const hasLocalChanged = prevLink
    ? localTask.updatedAt > prevLink.localUpdatedMs
    : localTask.updatedAt > (localTask.googleRemoteUpdatedAt ?? 0);

  if (hasLocalChanged && localTask.googleTaskId) {
    await patchLocalWinnerToRemote(
      ctx,
      localId,
      localTask,
      localTask.googleTaskId,
      remoteById,
      localWinnerIds,
    );
    return true;
  }

  if (localTask.projectId !== targetProjectId) {
    ctx.tasksById.set(localId, { ...localTask, projectId: targetProjectId, updatedAt: ctx.nowMs });
    return true;
  }
  return false;
}

async function syncLinkedPair<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  localId: string,
  localTask: TTask,
  remoteTask: GoogleTaskResource | undefined,
  remoteById: Map<string, GoogleTaskResource>,
  localWinnerIds: Set<string>,
  remoteWinnerPairs: RemoteWinnerPair[],
): Promise<boolean> {
  const listId = ctx.mapping.googleTaskListId;
  const targetProjectId = resolveEffectiveProjectId(ctx.mapping, localTask);

  if (!remoteTask && ctx.isIncremental) {
    return handleMissingRemoteInIncremental(ctx, localId, localTask, remoteById, localWinnerIds);
  }

  if (!remoteTask || remoteTask.deleted) {
    ctx.tasksById.delete(localId);
    ctx.taskTombstones[localId] = remoteTask ? parseRfc3339Ms(remoteTask.updated, ctx.nowMs) : ctx.nowMs;
    delete ctx.links[localId];
    ctx.stats.pulledDeleted += 1;
    return true;
  }

  const remoteUpdatedMs = parseRfc3339Ms(remoteTask.updated, ctx.nowMs);
  const prevLink = ctx.links[localId];
  if (!hasSemanticDiffBetweenLocalAndRemote(localTask, remoteTask)) {
    let didChange = false;
    if (localTask.projectId !== targetProjectId) {
      ctx.tasksById.set(localId, { ...localTask, projectId: targetProjectId, updatedAt: ctx.nowMs });
      didChange = true;
    }
    ctx.links[localId] = {
      googleTaskId: remoteTask.id,
      googleTaskListId: listId,
      localUpdatedMs: localTask.updatedAt,
      remoteUpdatedMs,
    };
    if (prevLink && localTask.updatedAt > prevLink.localUpdatedMs) {
      localWinnerIds.add(localId);
    } else {
      remoteWinnerPairs.push({ localId, remoteParent: remoteTask.parent });
    }
    return didChange;
  }

  if (shouldLocalWinConflict(localTask, remoteUpdatedMs, prevLink)) {
    await patchLocalWinnerToRemote(
      ctx,
      localId,
      localTask,
      remoteTask.id,
      remoteById,
      localWinnerIds,
    );
    return true;
  }

  const updatedLocal = mapRemoteFieldsToLocalTask(
    localTask,
    remoteTask,
    listId,
    targetProjectId,
    remoteUpdatedMs,
    ctx.nowMs,
  );
  ctx.tasksById.set(localId, updatedLocal);
  ctx.links[localId] = {
    googleTaskId: remoteTask.id,
    googleTaskListId: listId,
    localUpdatedMs: updatedLocal.updatedAt,
    remoteUpdatedMs,
  };
  remoteWinnerPairs.push({ localId, remoteParent: remoteTask.parent });
  ctx.stats.pulledUpdated += 1;
  return true;
}

function applyRemoteParentLinks<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  listId: string,
  remoteWinnerPairs: RemoteWinnerPair[],
): boolean {
  const googleToLocalId = new Map<string, string>();
  for (const [id, t] of tasksById.entries()) {
    if (t.googleTaskListId === listId && t.googleTaskId) {
      googleToLocalId.set(t.googleTaskId, id);
    }
  }
  let didChange = false;
  for (const pair of remoteWinnerPairs) {
    const task = tasksById.get(pair.localId);
    if (!task) continue;
    const resolvedParent = pair.remoteParent ? googleToLocalId.get(pair.remoteParent) : undefined;
    const safeParentId = resolvedParent !== task.id ? resolvedParent : undefined;
    if (task.parentId !== safeParentId) {
      tasksById.set(pair.localId, { ...task, parentId: safeParentId });
      didChange = true;
    }
  }
  return didChange;
}

export async function reconcileSingleMapping<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
): Promise<boolean> {
  const listId = ctx.mapping.googleTaskListId;
  const remoteTasks = ctx.prefetchedRemoteTasks;
  const remoteById = new Map(remoteTasks.map((r) => [r.id, r]));
  const matchedGoogleIds = new Set<string>();
  const localWinnerIds = new Set<string>();
  const remoteWinnerPairs: RemoteWinnerPair[] = [];
  let didChangeLocal = await deduplicateExistingLocalSemanticTwins(ctx);

  for (const [localId, localTask] of Array.from(ctx.tasksById.entries())) {
    if (localTask.googleTaskListId !== listId || !localTask.googleTaskId) continue;
    matchedGoogleIds.add(localTask.googleTaskId);
    const didPairChange = await syncLinkedPair(
      ctx,
      localId,
      localTask,
      remoteById.get(localTask.googleTaskId),
      remoteById,
      localWinnerIds,
      remoteWinnerPairs,
    );
    if (didPairChange) didChangeLocal = true;
  }

  if (await importUnlinkedRemoteTasks(ctx, remoteTasks, matchedGoogleIds, remoteWinnerPairs)) {
    didChangeLocal = true;
  }
  if (applyRemoteParentLinks(ctx.tasksById, listId, remoteWinnerPairs)) {
    didChangeLocal = true;
  }
  if (await pushNewLocalTasks(ctx)) {
    didChangeLocal = true;
  }
  await syncLocalParentMoves(ctx, remoteById, localWinnerIds);

  return didChangeLocal;
}
