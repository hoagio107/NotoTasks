import { deduplicateTasksCollection, type SyncTaskLike } from './syncTaskDeduplicator';

export const TOMBSTONE_TTL_MS = 90 * 24 * 60 * 60 * 1000;

export interface EntityTombstones {
  tasks?: Record<string, number>;
  projects?: Record<string, number>;
  tags?: Record<string, number>;
}

export interface NormalizedEntityTombstones {
  tasks: Record<string, number>;
  projects: Record<string, number>;
  tags: Record<string, number>;
}

export type SyncEntityRecord = SyncTaskLike;

export interface CanonicalSyncPayload<
  TTask extends SyncEntityRecord = SyncEntityRecord,
  TProject extends SyncEntityRecord = SyncEntityRecord,
  TTag extends SyncEntityRecord = SyncEntityRecord,
> {
  schemaVersion?: number;
  tasks: TTask[];
  projects: TProject[];
  tags?: TTag[];
  tombstones?: EntityTombstones;
  updatedAt?: number;
}

export interface ReconciledSyncPayload<
  TTask extends SyncEntityRecord = SyncEntityRecord,
  TProject extends SyncEntityRecord = SyncEntityRecord,
  TTag extends SyncEntityRecord = SyncEntityRecord,
> {
  schemaVersion: 2;
  tasks: TTask[];
  projects: TProject[];
  tags: TTag[];
  tombstones: NormalizedEntityTombstones;
  updatedAt: number;
}

export interface ReconcileResult<
  TTask extends SyncEntityRecord = SyncEntityRecord,
  TProject extends SyncEntityRecord = SyncEntityRecord,
  TTag extends SyncEntityRecord = SyncEntityRecord,
> {
  merged: ReconciledSyncPayload<TTask, TProject, TTag>;
  shouldPushRemote: boolean;
  shouldSaveLocal: boolean;
}

function canonicalizeValue(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(canonicalizeValue);
  }
  if (typeof value === 'object' && value !== null) {
    const record = value as Record<string, unknown>;
    const sortedKeys = Object.keys(record)
      .filter((k) => record[k] !== undefined)
      .sort();
    const result: Record<string, unknown> = {};
    for (const key of sortedKeys) {
      result[key] = canonicalizeValue(record[key]);
    }
    return result;
  }
  return value;
}

function stableStringify(value: unknown): string {
  return JSON.stringify(canonicalizeValue(value));
}

function getEntityTimestamp(entity: SyncEntityRecord): number {
  return entity.updatedAt ?? entity.createdAt ?? 0;
}

function preserveGoogleLinkIfMissing<T extends SyncEntityRecord>(winner: T, loser: T): T {
  if (winner.cancelled || winner.googleTaskId || !loser.googleTaskId || !loser.googleTaskListId) {
    return winner;
  }
  return {
    ...winner,
    googleTaskId: loser.googleTaskId,
    googleTaskListId: loser.googleTaskListId,
    googleRemoteUpdatedAt: loser.googleRemoteUpdatedAt,
    googleEtag: loser.googleEtag,
  };
}

function pickWinningEntity<T extends SyncEntityRecord>(a: T, b: T): T {
  const tsA = getEntityTimestamp(a);
  const tsB = getEntityTimestamp(b);
  if (tsA !== tsB) {
    const [winner, loser] = tsA > tsB ? [a, b] : [b, a];
    return preserveGoogleLinkIfMissing(winner, loser);
  }
  const [winner, loser] = stableStringify(a) >= stableStringify(b) ? [a, b] : [b, a];
  return preserveGoogleLinkIfMissing(winner, loser);
}

function mergeTombstoneMap(
  localMap: Record<string, number> | undefined,
  remoteMap: Record<string, number> | undefined,
  nowMs: number,
): Record<string, number> {
  const merged: Record<string, number> = {};
  const cutoffMs = nowMs - TOMBSTONE_TTL_MS;

  const applySource = (source?: Record<string, number>): void => {
    if (!source) return;
    for (const [id, deletedAt] of Object.entries(source)) {
      if (typeof deletedAt !== 'number' || !Number.isFinite(deletedAt)) continue;
      if (deletedAt < cutoffMs) continue;
      const prev = merged[id];
      if (prev === undefined || deletedAt > prev) {
        merged[id] = deletedAt;
      }
    }
  };

  applySource(localMap);
  applySource(remoteMap);
  return merged;
}

function compareMergedOrder<T extends SyncEntityRecord>(a: T, b: T): number {
  const orderA = typeof a.order === 'number' ? a.order : Number.MAX_SAFE_INTEGER;
  const orderB = typeof b.order === 'number' ? b.order : Number.MAX_SAFE_INTEGER;
  if (orderA !== orderB) return orderA - orderB;

  const createdA = a.createdAt ?? 0;
  const createdB = b.createdAt ?? 0;
  if (createdA !== createdB) return createdA - createdB;

  return a.id.localeCompare(b.id);
}

function buildCandidateMap<T extends SyncEntityRecord>(
  localItems: T[] | undefined,
  remoteItems: T[] | undefined,
): Map<string, T> {
  const byId = new Map<string, T>();
  const ingest = (items: T[] | undefined): void => {
    if (!items) return;
    for (const item of items) {
      if (!item?.id) continue;
      const prev = byId.get(item.id);
      byId.set(item.id, prev ? pickWinningEntity(prev, item) : item);
    }
  };
  ingest(localItems);
  ingest(remoteItems);
  return byId;
}

function reconcileEntityCollection<T extends SyncEntityRecord>(
  localItems: T[] | undefined,
  remoteItems: T[] | undefined,
  tombstones: Record<string, number>,
): { items: T[]; tombstones: Record<string, number> } {
  const byId = buildCandidateMap(localItems, remoteItems);
  const nextTombstones: Record<string, number> = { ...tombstones };
  const survivors: T[] = [];

  for (const [id, candidate] of byId.entries()) {
    const deletedAt = nextTombstones[id];
    const entityTs = getEntityTimestamp(candidate);
    if (deletedAt !== undefined && deletedAt >= entityTs) {
      continue;
    }
    if (deletedAt !== undefined) {
      delete nextTombstones[id];
    }
    survivors.push(candidate);
  }

  survivors.sort(compareMergedOrder);
  return { items: survivors, tombstones: nextTombstones };
}

function normalizeSnapshotForDiff<
  TTask extends SyncEntityRecord,
  TProject extends SyncEntityRecord,
  TTag extends SyncEntityRecord,
>(
  payload: CanonicalSyncPayload<TTask, TProject, TTag>,
  nowMs: number,
): Omit<ReconciledSyncPayload<TTask, TProject, TTag>, 'updatedAt' | 'schemaVersion'> {
  const prunedTasksTomb = mergeTombstoneMap(payload.tombstones?.tasks, undefined, nowMs);
  const prunedProjectsTomb = mergeTombstoneMap(payload.tombstones?.projects, undefined, nowMs);
  const prunedTagsTomb = mergeTombstoneMap(payload.tombstones?.tags, undefined, nowMs);

  const tasksRes = reconcileEntityCollection(payload.tasks, undefined, prunedTasksTomb);
  const projectsRes = reconcileEntityCollection(payload.projects, undefined, prunedProjectsTomb);
  const tagsRes = reconcileEntityCollection(payload.tags, undefined, prunedTagsTomb);

  return {
    tasks: tasksRes.items,
    projects: projectsRes.items,
    tags: tagsRes.items,
    tombstones: {
      tasks: tasksRes.tombstones,
      projects: projectsRes.tombstones,
      tags: tagsRes.tombstones,
    },
  };
}

function mergePayloadTombstones(
  localTombs: EntityTombstones | undefined,
  remoteTombs: EntityTombstones | undefined,
  nowMs: number,
): NormalizedEntityTombstones {
  return {
    tasks: mergeTombstoneMap(localTombs?.tasks, remoteTombs?.tasks, nowMs),
    projects: mergeTombstoneMap(localTombs?.projects, remoteTombs?.projects, nowMs),
    tags: mergeTombstoneMap(localTombs?.tags, remoteTombs?.tags, nowMs),
  };
}

function resolvePayloadTimestamp(
  localTs: number | undefined,
  remoteTs: number | undefined,
  hasDiff: boolean,
  nowMs: number,
): number {
  const highestKnownTs = Math.max(localTs ?? 0, remoteTs ?? 0);
  return hasDiff ? Math.max(nowMs, highestKnownTs) : Math.max(highestKnownTs, 1);
}

export function reconcileTasksSyncData<
  TTask extends SyncEntityRecord = SyncEntityRecord,
  TProject extends SyncEntityRecord = SyncEntityRecord,
  TTag extends SyncEntityRecord = SyncEntityRecord,
>(
  local: CanonicalSyncPayload<TTask, TProject, TTag>,
  remote: CanonicalSyncPayload<TTask, TProject, TTag> | null,
  nowMs: number = Date.now(),
): ReconcileResult<TTask, TProject, TTag> {
  const mergedTombs = mergePayloadTombstones(local.tombstones, remote?.tombstones, nowMs);

  const rawTasksResult = reconcileEntityCollection(local.tasks, remote?.tasks, mergedTombs.tasks);
  const dedupedTasks = deduplicateTasksCollection(
    rawTasksResult.items,
    rawTasksResult.tombstones,
    nowMs,
  );
  const projectsResult = reconcileEntityCollection(
    local.projects,
    remote?.projects,
    mergedTombs.projects,
  );
  const tagsResult = reconcileEntityCollection(local.tags, remote?.tags, mergedTombs.tags);

  const coreMerged = {
    tasks: dedupedTasks.tasks,
    projects: projectsResult.items,
    tags: tagsResult.items,
    tombstones: {
      tasks: dedupedTasks.tombstones,
      projects: projectsResult.tombstones,
      tags: tagsResult.tombstones,
    },
  };

  const mergedSignature = stableStringify(coreMerged);
  const localNormalizedSig = stableStringify(normalizeSnapshotForDiff(local, nowMs));
  const remoteNormalizedSig = remote
    ? stableStringify(normalizeSnapshotForDiff(remote, nowMs))
    : null;

  const shouldSaveLocal = mergedSignature !== localNormalizedSig;
  const shouldPushRemote = remoteNormalizedSig === null || mergedSignature !== remoteNormalizedSig;

  return {
    merged: {
      schemaVersion: 2,
      ...coreMerged,
      updatedAt: resolvePayloadTimestamp(
        local.updatedAt,
        remote?.updatedAt,
        shouldSaveLocal || shouldPushRemote,
        nowMs,
      ),
    },
    shouldPushRemote,
    shouldSaveLocal,
  };
}
