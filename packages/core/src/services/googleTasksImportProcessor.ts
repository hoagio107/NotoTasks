import {
  buildDeterministicGoogleTaskLocalId,
  buildTaskSemanticFingerprint,
  findMatchingUnlinkedLocalTask,
  formatLocalDateToGoogleDue,
  mapRemoteFieldsToLocalTask,
  normalizeRemoteDueKey,
  parseGoogleDueToLocalSchedule,
  parseRfc3339Ms,
} from './googleTasksDateMapper';
import type { ReconcileMappingContext } from './googleTasksListProcessor';
import { resolveTargetProjectId } from './googleTasksPushProcessor';
import type { GoogleSyncTaskRecord, GoogleTaskResource } from './googleTasksTypes';

export interface RemoteWinnerPair {
  localId: string;
  remoteParent?: string;
}

function registerImportedTaskLink<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  localTask: TTask,
  remoteTask: GoogleTaskResource,
  remoteUpdatedMs: number,
  remoteWinnerPairs: RemoteWinnerPair[],
): void {
  ctx.tasksById.set(localTask.id, localTask);
  ctx.links[localTask.id] = {
    googleTaskId: remoteTask.id,
    googleTaskListId: ctx.mapping.googleTaskListId,
    localUpdatedMs: localTask.updatedAt,
    remoteUpdatedMs,
  };
  remoteWinnerPairs.push({ localId: localTask.id, remoteParent: remoteTask.parent });
}

const COMPLETED_TWIN_SKEW_MS = 60_000;

function collectLinkedSemanticKeys<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  listId: string,
): {
  exactKeys: Set<string>;
  completedAtByDayKey: Map<string, number>;
  activeGoogleIds: Set<string>;
} {
  const exactKeys = new Set<string>();
  const completedAtByDayKey = new Map<string, number>();
  const activeGoogleIds = new Set<string>();
  for (const task of tasksById.values()) {
    if (task.cancelled) continue;
    if (task.googleTaskId) activeGoogleIds.add(task.googleTaskId);
    if (task.googleTaskListId !== listId || !task.googleTaskId) continue;
    const dueKey = formatLocalDateToGoogleDue(task.scheduledDate, task.dueDate);
    exactKeys.add(buildTaskSemanticFingerprint(task.title, task.description, dueKey, Boolean(task.completed)));
    if (task.completed && dueKey) {
      const dayKey = buildTaskSemanticFingerprint(task.title, task.description, dueKey, true);
      const doneAt = task.completedAt ?? task.updatedAt;
      completedAtByDayKey.set(dayKey, Math.max(completedAtByDayKey.get(dayKey) ?? 0, doneAt));
    }
  }
  return { exactKeys, completedAtByDayKey, activeGoogleIds };
}

function shouldSkipRemoteCandidate<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  remoteTask: GoogleTaskResource,
  matchedGoogleIds: Set<string>,
  minCompletedMs: number,
): boolean {
  const listId = ctx.mapping.googleTaskListId;
  if (matchedGoogleIds.has(remoteTask.id) || remoteTask.deleted) return true;
  if (ctx.deletedRemoteKeys.has(`${listId}:${remoteTask.id}`)) return true;
  if (remoteTask.status !== 'completed') return false;
  const completedMs = parseRfc3339Ms(remoteTask.completed ?? remoteTask.updated, 0);
  return completedMs < minCompletedMs;
}

async function deleteRedundantRemoteTask<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  remoteTaskId: string,
): Promise<void> {
  const listId = ctx.mapping.googleTaskListId;
  await ctx.apiClient.deleteTask(listId, remoteTaskId);
  ctx.deletedRemoteKeys.add(`${listId}:${remoteTaskId}`);
  ctx.stats.pushedDeleted += 1;
}

function isSupersededByCompletedTwin(
  remoteTask: GoogleTaskResource,
  normalizedDue: string | null,
  isCompleted: boolean,
  remoteUpdatedMs: number,
  completedAtByDayKey: Map<string, number>,
): boolean {
  if (isCompleted || !normalizedDue || !remoteTask.title.trim()) return false;
  const doneKey = buildTaskSemanticFingerprint(remoteTask.title || '', remoteTask.notes, normalizedDue, true);
  const completedTwinAt = completedAtByDayKey.get(doneKey);
  return completedTwinAt !== undefined && remoteUpdatedMs <= completedTwinAt + COMPLETED_TWIN_SKEW_MS;
}

async function processSingleUnlinkedRemote<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  remoteTask: GoogleTaskResource,
  targetProjectId: string | undefined,
  adoptedLocalIds: Set<string>,
  seenRemoteKeys: Set<string>,
  completedAtByDayKey: Map<string, number>,
  remoteWinnerPairs: RemoteWinnerPair[],
): Promise<boolean> {
  const listId = ctx.mapping.googleTaskListId;
  const isCompleted = remoteTask.status === 'completed';
  const remoteUpdatedMs = parseRfc3339Ms(remoteTask.updated, ctx.nowMs);
  const stableId = buildDeterministicGoogleTaskLocalId(listId, remoteTask.id);
  const tombstonedAt = ctx.taskTombstones[stableId];
  if (tombstonedAt !== undefined && tombstonedAt >= remoteUpdatedMs) {
    await deleteRedundantRemoteTask(ctx, remoteTask.id);
    return false;
  }

  const normalizedDue = normalizeRemoteDueKey(remoteTask.due);
  if (isSupersededByCompletedTwin(remoteTask, normalizedDue, isCompleted, remoteUpdatedMs, completedAtByDayKey)) {
    await deleteRedundantRemoteTask(ctx, remoteTask.id);
    ctx.taskTombstones[stableId] = Math.max(ctx.taskTombstones[stableId] ?? 0, ctx.nowMs);
    return false;
  }
  const remoteKey = buildTaskSemanticFingerprint(remoteTask.title || '', remoteTask.notes, normalizedDue, isCompleted);
  const existingLocal = findMatchingUnlinkedLocalTask(ctx.tasksById, remoteTask, targetProjectId, isCompleted, adoptedLocalIds);
  if (existingLocal) {
    adoptedLocalIds.add(existingLocal.id);
    const adopted = mapRemoteFieldsToLocalTask(
      existingLocal,
      remoteTask,
      listId,
      targetProjectId,
      remoteUpdatedMs,
      Math.max(existingLocal.updatedAt, ctx.nowMs),
    );
    registerImportedTaskLink(ctx, adopted, remoteTask, remoteUpdatedMs, remoteWinnerPairs);
    seenRemoteKeys.add(remoteKey);
    ctx.stats.pulledUpdated += 1;
    return true;
  }

  if (remoteTask.title.trim() && seenRemoteKeys.has(remoteKey)) {
    await deleteRedundantRemoteTask(ctx, remoteTask.id);
    return false;
  }

  const schedule = parseGoogleDueToLocalSchedule(remoteTask.due);
  const createdLocal = ctx.createLocalTask({
    id: stableId,
    title: remoteTask.title || '(Untitled)',
    description: remoteTask.notes ?? undefined,
    completed: isCompleted,
    completedAt: isCompleted ? parseRfc3339Ms(remoteTask.completed, remoteUpdatedMs) : undefined,
    createdAt: remoteUpdatedMs,
    updatedAt: remoteUpdatedMs,
    scheduledDate: schedule.scheduledDate,
    hasTime: schedule.hasTime,
    projectId: targetProjectId,
    googleTaskId: remoteTask.id,
    googleTaskListId: listId,
    googleRemoteUpdatedAt: remoteUpdatedMs,
    googleEtag: remoteTask.etag,
  });
  registerImportedTaskLink(ctx, createdLocal, remoteTask, remoteUpdatedMs, remoteWinnerPairs);
  seenRemoteKeys.add(remoteKey);
  ctx.stats.pulledCreated += 1;
  return true;
}

export async function importUnlinkedRemoteTasks<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  remoteTasks: GoogleTaskResource[],
  matchedGoogleIds: Set<string>,
  remoteWinnerPairs: RemoteWinnerPair[],
): Promise<boolean> {
  const targetProjectId = resolveTargetProjectId(ctx.mapping);
  const minCompletedMs = ctx.nowMs - ctx.completedLookbackMs;
  const adoptedLocalIds = new Set<string>();
  const {
    exactKeys: seenRemoteKeys,
    completedAtByDayKey,
    activeGoogleIds,
  } = collectLinkedSemanticKeys(ctx.tasksById, ctx.mapping.googleTaskListId);
  let didImport = false;

  for (const remoteTask of remoteTasks) {
    if (activeGoogleIds.has(remoteTask.id)) continue;
    if (shouldSkipRemoteCandidate(ctx, remoteTask, matchedGoogleIds, minCompletedMs)) continue;
    const imported = await processSingleUnlinkedRemote(
      ctx,
      remoteTask,
      targetProjectId,
      adoptedLocalIds,
      seenRemoteKeys,
      completedAtByDayKey,
      remoteWinnerPairs,
    );
    if (imported) didImport = true;
  }

  return didImport;
}

function matchesMappingTargetScope<TTask extends GoogleSyncTaskRecord>(
  task: TTask,
  listId: string,
  targetProjectId: string | undefined,
  isInboxMapping: boolean,
): boolean {
  if (task.cancelled || task.isVirtualOccurrence || task.parentId) return false;
  if (task.googleTaskId) return task.googleTaskListId === listId;
  return isInboxMapping ? !task.projectId : task.projectId === targetProjectId;
}

function recordRemovedTwin<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  loser: TTask,
  winner: TTask,
): void {
  ctx.tasksById.delete(loser.id);
  delete ctx.links[loser.id];
  ctx.taskTombstones[loser.id] = Math.max(ctx.taskTombstones[loser.id] ?? 0, ctx.nowMs);
  if (
    loser.googleTaskId &&
    loser.googleTaskListId &&
    (loser.googleTaskId !== winner.googleTaskId ||
      loser.googleTaskListId !== winner.googleTaskListId)
  ) {
    const gtKey = buildDeterministicGoogleTaskLocalId(loser.googleTaskListId, loser.googleTaskId);
    ctx.taskTombstones[gtKey] = Math.max(ctx.taskTombstones[gtKey] ?? 0, ctx.nowMs);
  }
}

function isEarlierIncompleteTwin<TTask extends GoogleSyncTaskRecord>(
  done: TTask,
  open: TTask,
): boolean {
  const doneAt = done.completedAt ?? done.updatedAt;
  return open.createdAt > 0 && doneAt > 0 && open.createdAt <= doneAt + COMPLETED_TWIN_SKEW_MS;
}

function shouldPreferCurrentTwin<TTask extends GoogleSyncTaskRecord>(
  prev: TTask,
  task: TTask,
): boolean {
  if (Boolean(task.completed) !== Boolean(prev.completed)) return Boolean(task.completed);
  if (Boolean(task.googleTaskId) !== Boolean(prev.googleTaskId)) return Boolean(task.googleTaskId);
  return task.updatedAt > prev.updatedAt;
}

function findLocalTwinIndex<TTask extends GoogleSyncTaskRecord>(
  bucket: TTask[],
  task: TTask,
  dueKey: string | null,
): number {
  return bucket.findIndex((prev) => {
    if (Boolean(prev.completed) === Boolean(task.completed)) return true;
    if (!dueKey) return false;
    const done = prev.completed ? prev : task;
    const open = prev.completed ? task : prev;
    return isEarlierIncompleteTwin(done, open);
  });
}

export async function deduplicateExistingLocalSemanticTwins<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
): Promise<boolean> {
  const listId = ctx.mapping.googleTaskListId;
  const targetProjectId = resolveTargetProjectId(ctx.mapping);
  const isInboxMapping = ctx.mapping.targetType === 'inbox';
  const groupByBaseKey = new Map<string, TTask[]>();
  let didChange = false;

  const listTasks = Array.from(ctx.tasksById.values())
    .filter((t) => matchesMappingTargetScope(t, listId, targetProjectId, isInboxMapping))
    .sort((a, b) => {
      const linkDiff = Number(Boolean(b.googleTaskId)) - Number(Boolean(a.googleTaskId));
      return linkDiff !== 0 ? linkDiff : a.createdAt - b.createdAt || a.id.localeCompare(b.id);
    });

  for (const task of listTasks) {
    if (!task.title.trim()) continue;
    const dueKey = formatLocalDateToGoogleDue(task.scheduledDate, task.dueDate);
    const baseKey = buildTaskSemanticFingerprint(task.title, task.description, dueKey, false);
    const bucket = groupByBaseKey.get(baseKey);
    if (!bucket) {
      groupByBaseKey.set(baseKey, [task]);
      continue;
    }
    const twinIdx = findLocalTwinIndex(bucket, task, dueKey);
    if (twinIdx === -1) {
      bucket.push(task);
      continue;
    }
    const prev = bucket[twinIdx];
    const [winner, loser] = shouldPreferCurrentTwin(prev, task) ? [task, prev] : [prev, task];
    bucket[twinIdx] = winner;

    if (loser.googleTaskId && loser.googleTaskId !== winner.googleTaskId) {
      await deleteRedundantRemoteTask(ctx, loser.googleTaskId);
    }
    recordRemovedTwin(ctx, loser, winner);
    didChange = true;
  }
  return didChange;
}
