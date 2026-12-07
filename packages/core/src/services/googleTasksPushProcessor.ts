import {
  buildGoogleTaskPayloadFromLocal,
  buildTaskSemanticFingerprint,
  formatLocalDateToGoogleDue,
  parseRfc3339Ms,
} from './googleTasksDateMapper';
import type { ReconcileMappingContext } from './googleTasksListProcessor';
import type {
  GoogleSyncTaskRecord,
  GoogleTaskListMapping,
  GoogleTaskResource,
} from './googleTasksTypes';

export function resolveTargetProjectId(mapping: GoogleTaskListMapping): string | undefined {
  return mapping.targetType === 'project' ? mapping.projectId : undefined;
}

export async function patchLocalWinnerToRemote<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  localId: string,
  localTask: TTask,
  googleTaskId: string,
  remoteById: Map<string, GoogleTaskResource>,
  localWinnerIds: Set<string>,
): Promise<void> {
  const listId = ctx.mapping.googleTaskListId;
  const targetProjectId =
    ctx.mapping.targetType === 'inbox' && localTask.projectId
      ? localTask.projectId
      : resolveTargetProjectId(ctx.mapping);
  const patched = await ctx.apiClient.patchTask(
    listId,
    googleTaskId,
    buildGoogleTaskPayloadFromLocal(localTask),
  );
  remoteById.set(patched.id, patched);
  const patchedMs = parseRfc3339Ms(patched.updated, ctx.nowMs);
  ctx.tasksById.set(localId, {
    ...localTask,
    projectId: targetProjectId,
    googleRemoteUpdatedAt: patchedMs,
    googleEtag: patched.etag,
  });
  ctx.links[localId] = {
    googleTaskId,
    googleTaskListId: listId,
    localUpdatedMs: localTask.updatedAt,
    remoteUpdatedMs: patchedMs,
  };
  localWinnerIds.add(localId);
  ctx.stats.pushedUpdated += 1;
}

export function resolveTopLevelParentGoogleId<TTask extends GoogleSyncTaskRecord>(
  task: TTask,
  tasksById: Map<string, TTask>,
  listId: string,
): string | undefined {
  if (!task.parentId) return undefined;
  let current = tasksById.get(task.parentId);
  for (let depth = 0; depth < 10 && current?.parentId; depth += 1) {
    const upper = tasksById.get(current.parentId);
    if (!upper) break;
    current = upper;
  }
  return current?.googleTaskListId === listId ? current.googleTaskId : undefined;
}

export async function pushNewLocalTasks<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
): Promise<boolean> {
  if (!ctx.isPrimaryForTarget) return false;
  const listId = ctx.mapping.googleTaskListId;
  const targetProjectId = resolveTargetProjectId(ctx.mapping);

  const existingSemanticKeys = new Set<string>();
  for (const t of ctx.tasksById.values()) {
    if (t.cancelled || t.googleTaskListId !== listId || !t.googleTaskId) continue;
    const dueKey = formatLocalDateToGoogleDue(t.scheduledDate, t.dueDate);
    existingSemanticKeys.add(
      buildTaskSemanticFingerprint(t.title, t.description, dueKey, Boolean(t.completed)),
    );
  }

  const unlinkedLocal = Array.from(ctx.tasksById.values())
    .filter((t) => {
      if (t.googleTaskId || t.isVirtualOccurrence || t.cancelled) return false;
      return ctx.mapping.targetType === 'inbox' ? !t.projectId : t.projectId === targetProjectId;
    })
    .sort((a, b) => Number(Boolean(a.parentId)) - Number(Boolean(b.parentId)));

  let didPush = false;
  for (const localTask of unlinkedLocal) {
    const dueKey = formatLocalDateToGoogleDue(localTask.scheduledDate, localTask.dueDate);
    const semanticKey = buildTaskSemanticFingerprint(
      localTask.title,
      localTask.description,
      dueKey,
      Boolean(localTask.completed),
    );
    if (!localTask.parentId && localTask.title.trim() && existingSemanticKeys.has(semanticKey)) {
      continue;
    }

    const parentGoogleId = resolveTopLevelParentGoogleId(localTask, ctx.tasksById, listId);
    const inserted = await ctx.apiClient.insertTask(
      listId,
      buildGoogleTaskPayloadFromLocal(localTask),
      parentGoogleId,
    );
    const insertedMs = parseRfc3339Ms(inserted.updated, ctx.nowMs);
    const linkedUpdatedAt = Math.max(localTask.updatedAt, ctx.nowMs);
    ctx.tasksById.set(localTask.id, {
      ...localTask,
      updatedAt: linkedUpdatedAt,
      googleTaskId: inserted.id,
      googleTaskListId: listId,
      googleRemoteUpdatedAt: insertedMs,
      googleEtag: inserted.etag,
    });
    ctx.links[localTask.id] = {
      googleTaskId: inserted.id,
      googleTaskListId: listId,
      localUpdatedMs: linkedUpdatedAt,
      remoteUpdatedMs: insertedMs,
    };
    if (!localTask.parentId && localTask.title.trim()) {
      existingSemanticKeys.add(semanticKey);
    }
    ctx.stats.pushedCreated += 1;
    didPush = true;
  }
  return didPush;
}

export async function syncLocalParentMoves<TTask extends GoogleSyncTaskRecord>(
  ctx: ReconcileMappingContext<TTask>,
  remoteById: Map<string, GoogleTaskResource>,
  localWinnerIds: Set<string>,
): Promise<void> {
  const listId = ctx.mapping.googleTaskListId;
  for (const localId of localWinnerIds) {
    const localTask = ctx.tasksById.get(localId);
    if (!localTask?.googleTaskId) continue;
    const remoteTask = remoteById.get(localTask.googleTaskId);
    if (!remoteTask) continue;
    const desiredParentId = resolveTopLevelParentGoogleId(localTask, ctx.tasksById, listId);
    if ((remoteTask.parent ?? undefined) === desiredParentId) continue;
    const moved = await ctx.apiClient.moveTask(listId, localTask.googleTaskId, desiredParentId);
    const movedMs = parseRfc3339Ms(moved.updated, ctx.nowMs);
    ctx.tasksById.set(localId, {
      ...localTask,
      googleRemoteUpdatedAt: movedMs,
      googleEtag: moved.etag,
    });
    ctx.links[localTask.id] = {
      googleTaskId: localTask.googleTaskId,
      googleTaskListId: listId,
      localUpdatedMs: localTask.updatedAt,
      remoteUpdatedMs: movedMs,
    };
  }
}
