import { buildDeterministicGoogleTaskLocalId } from './googleTasksDateMapper';
import type { DeduplicateTasksResult, SyncTaskLike } from './syncTaskDeduplicator';

const GOOGLE_TWIN_COMPLETION_SKEW_MS = 60_000;

function toLocalDateKey(ts: number): string {
  const d = new Date(ts);
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

export function recordGoogleLoserTombstones<TTask extends SyncTaskLike>(
  tombstones: Record<string, number>,
  winner: TTask,
  loser: TTask,
  nowMs: number,
): void {
  tombstones[loser.id] = Math.max(tombstones[loser.id] ?? 0, nowMs);
  if (
    loser.googleTaskId &&
    loser.googleTaskListId &&
    (loser.googleTaskId !== winner.googleTaskId ||
      loser.googleTaskListId !== winner.googleTaskListId)
  ) {
    const gtKey = buildDeterministicGoogleTaskLocalId(loser.googleTaskListId, loser.googleTaskId);
    tombstones[gtKey] = Math.max(tombstones[gtKey] ?? 0, nowMs);
  }
}

function getGoogleSameListDayKey(task: SyncTaskLike): string | null {
  if (task.cancelled || task.parentId || task.isVirtualOccurrence) return null;
  if (!task.googleTaskListId || !task.googleTaskId) return null;
  const cleanTitle = (task.title ?? '').trim().toLowerCase();
  if (!cleanTitle) return null;
  const anchor = task.scheduledDate ?? task.dueDate;
  if (anchor === undefined || !Number.isFinite(anchor)) return null;
  const cleanDesc = (task.description ?? '').trim().toLowerCase();
  return `${task.googleTaskListId}|${cleanTitle}|${cleanDesc}|${toLocalDateKey(anchor)}`;
}

function areGoogleSameListTwins<TTask extends SyncTaskLike>(a: TTask, b: TTask): boolean {
  if (Boolean(a.completed) === Boolean(b.completed)) return true;
  const [done, open] = a.completed ? [a, b] : [b, a];
  const doneAt = done.completedAt ?? done.updatedAt ?? 0;
  const openCreatedAt = open.createdAt ?? 0;
  return openCreatedAt > 0 && doneAt > 0 && openCreatedAt <= doneAt + GOOGLE_TWIN_COMPLETION_SKEW_MS;
}

export function deduplicateGoogleSameListTwins<TTask extends SyncTaskLike>(params: {
  tasks: TTask[];
  tombstones: Record<string, number>;
  nowMs: number;
  pickWinner: (a: TTask, b: TTask) => [TTask, TTask];
  remapReferences: (survivors: TTask[], remapIds: Map<string, string>) => TTask[];
}): DeduplicateTasksResult<TTask> {
  const { tasks, tombstones, nowMs, pickWinner, remapReferences } = params;
  const buckets = new Map<string, TTask[]>();
  for (const task of tasks) {
    const key = getGoogleSameListDayKey(task);
    if (!key) continue;
    const list = buckets.get(key);
    if (list) list.push(task);
    else buckets.set(key, [task]);
  }

  const remapIds = new Map<string, string>();
  const replacedWinners = new Map<string, TTask>();
  const nextTombstones: Record<string, number> = { ...tombstones };
  for (const group of buckets.values()) {
    if (group.length < 2) continue;
    const active: TTask[] = [];
    for (const candidate of group) {
      const twinIdx = active.findIndex((existing) => areGoogleSameListTwins(existing, candidate));
      if (twinIdx === -1) {
        active.push(candidate);
        continue;
      }
      const [winner, loser] = pickWinner(active[twinIdx], candidate);
      active[twinIdx] = winner;
      replacedWinners.set(winner.id, winner);
      remapIds.set(loser.id, winner.id);
      recordGoogleLoserTombstones(nextTombstones, winner, loser, nowMs);
    }
  }
  if (remapIds.size === 0) return { tasks, tombstones, didDeduplicate: false };

  const survivors = tasks
    .filter((task) => !remapIds.has(task.id))
    .map((task) => replacedWinners.get(task.id) ?? task);
  return {
    tasks: remapReferences(survivors, remapIds),
    tombstones: nextTombstones,
    didDeduplicate: true,
  };
}
