import {
  deduplicateGoogleSameListTwins,
  recordGoogleLoserTombstones,
} from './syncGoogleTwinDedup';

export interface SyncTaskLike {
  id: string;
  title?: string;
  description?: string;
  updatedAt?: number;
  createdAt?: number;
  order?: number;
  completed?: boolean;
  completedAt?: number;
  cancelled?: boolean;
  parentId?: string;
  projectId?: string;
  scheduledDate?: number;
  dueDate?: number;
  hasTime?: boolean;
  seriesId?: string;
  nextOccurrenceId?: string;
  isVirtualOccurrence?: boolean;
  repeatConfig?: {
    repeatUnit?: string;
    repeatInterval?: number;
    calendarType?: string;
  };
  reminders?: unknown[];
  tags?: string[];
  googleTaskId?: string;
  googleTaskListId?: string;
  googleRemoteUpdatedAt?: number;
  googleEtag?: string;
}

export interface DeduplicateTasksResult<TTask extends SyncTaskLike> {
  tasks: TTask[];
  tombstones: Record<string, number>;
  didDeduplicate: boolean;
}

function toLocalDateKey(ts: number): string {
  const d = new Date(ts);
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

function toLocalClockSlot(ts: number | undefined, hasTime?: boolean): string {
  if (ts === undefined || !hasTime) return 'allday';
  const d = new Date(ts);
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
}

function getRepeatSignature(task: SyncTaskLike): string {
  const cfg = task.repeatConfig;
  if (!cfg?.repeatUnit) return 'none';
  return `${cfg.repeatUnit}:${cfg.repeatInterval ?? 1}:${cfg.calendarType ?? 'solar'}`;
}

function scoreTaskRichness(task: SyncTaskLike): number {
  let score = 0;
  if (task.googleTaskId && task.googleTaskListId) score += 8;
  if (task.repeatConfig) score += 4;
  if (task.completed) score += 2;
  if (task.reminders && task.reminders.length > 0) score += 2;
  if (task.tags && task.tags.length > 0) score += 1;
  if (task.description && task.description.trim().length > 0) score += 1;
  if (task.id.startsWith('rec:')) score += 1;
  return score;
}

function copyGoogleLinkIfMissing<TTask extends SyncTaskLike>(winner: TTask, loser: TTask): TTask {
  if (winner.googleTaskId && winner.googleTaskListId) return winner;
  if (!loser.googleTaskId || !loser.googleTaskListId) return winner;
  return {
    ...winner,
    googleTaskId: loser.googleTaskId,
    googleTaskListId: loser.googleTaskListId,
    googleRemoteUpdatedAt: winner.googleRemoteUpdatedAt ?? loser.googleRemoteUpdatedAt,
    googleEtag: winner.googleEtag ?? loser.googleEtag,
  };
}

function mergeTaskWinnerWithLoser<TTask extends SyncTaskLike>(winner: TTask, loser: TTask): TTask {
  let next = copyGoogleLinkIfMissing(winner, loser);
  if (!next.repeatConfig && !next.completed && loser.repeatConfig) {
    next = { ...next, repeatConfig: loser.repeatConfig };
  }
  if (!next.seriesId && loser.seriesId) {
    next = { ...next, seriesId: loser.seriesId };
  }
  const hasWinnerReminders = Boolean(next.reminders?.length);
  if (!hasWinnerReminders && loser.reminders?.length) {
    next = { ...next, reminders: loser.reminders };
  }
  if (!next.nextOccurrenceId && loser.nextOccurrenceId && loser.nextOccurrenceId !== next.id) {
    next = { ...next, nextOccurrenceId: loser.nextOccurrenceId };
  }
  return next;
}

function pickDeduplicatedWinner<TTask extends SyncTaskLike>(a: TTask, b: TTask): TTask {
  const scoreA = scoreTaskRichness(a);
  const scoreB = scoreTaskRichness(b);
  if (scoreA !== scoreB) {
    const [winner, loser] = scoreA > scoreB ? [a, b] : [b, a];
    return mergeTaskWinnerWithLoser(winner, loser);
  }
  const tsA = a.updatedAt ?? a.createdAt ?? 0;
  const tsB = b.updatedAt ?? b.createdAt ?? 0;
  if (tsA !== tsB) {
    const [winner, loser] = tsA > tsB ? [a, b] : [b, a];
    return mergeTaskWinnerWithLoser(winner, loser);
  }
  const [winner, loser] = a.id.localeCompare(b.id) <= 0 ? [a, b] : [b, a];
  return mergeTaskWinnerWithLoser(winner, loser);
}

function remapSurvivorReferences<TTask extends SyncTaskLike>(
  survivors: TTask[],
  remapIds: Map<string, string>,
): TTask[] {
  return survivors.map((task) => {
    const mappedParent = task.parentId ? remapIds.get(task.parentId) : undefined;
    const mappedNext = task.nextOccurrenceId ? remapIds.get(task.nextOccurrenceId) : undefined;
    const shouldUpdateParent = Boolean(mappedParent && mappedParent !== task.id);
    const shouldUpdateNext = Boolean(mappedNext && mappedNext !== task.id);
    if (!shouldUpdateParent && !shouldUpdateNext) return task;
    return {
      ...task,
      ...(shouldUpdateParent ? { parentId: mappedParent } : {}),
      ...(shouldUpdateNext ? { nextOccurrenceId: mappedNext } : {}),
    };
  });
}

function applyDeduplicationPass<TTask extends SyncTaskLike>(
  tasks: TTask[],
  tombstones: Record<string, number>,
  nowMs: number,
  getGroupKey: (task: TTask) => string | null,
): DeduplicateTasksResult<TTask> {
  const winnerByKey = new Map<string, TTask>();
  for (const task of tasks) {
    const key = getGroupKey(task);
    if (!key) continue;
    const prev = winnerByKey.get(key);
    winnerByKey.set(key, prev ? pickDeduplicatedWinner(prev, task) : task);
  }

  const remapIds = new Map<string, string>();
  const nextTombstones: Record<string, number> = { ...tombstones };
  const survivors: TTask[] = [];

  for (const task of tasks) {
    const key = getGroupKey(task);
    const winner = key ? winnerByKey.get(key) : undefined;
    if (winner && winner.id !== task.id) {
      remapIds.set(task.id, winner.id);
      recordGoogleLoserTombstones(nextTombstones, winner, task, nowMs);
      continue;
    }
    survivors.push(winner ?? task);
  }

  if (remapIds.size === 0) {
    return { tasks, tombstones, didDeduplicate: false };
  }

  return {
    tasks: remapSurvivorReferences(survivors, remapIds),
    tombstones: nextTombstones,
    didDeduplicate: true,
  };
}

function getGoogleLinkKey(task: SyncTaskLike): string | null {
  if (!task.googleTaskId || !task.googleTaskListId) return null;
  return `${task.googleTaskListId}:${task.googleTaskId}`;
}

function getGoogleTaskIdOnlyKey(task: SyncTaskLike): string | null {
  return task.googleTaskId ?? null;
}

function pickGoogleTwinWinner<TTask extends SyncTaskLike>(a: TTask, b: TTask): [TTask, TTask] {
  if (Boolean(a.completed) !== Boolean(b.completed)) {
    const [done, open] = a.completed ? [a, b] : [b, a];
    return [mergeTaskWinnerWithLoser(done, open), open];
  }
  const winner = pickDeduplicatedWinner(a, b);
  return [winner, winner.id === a.id ? b : a];
}

function getRecurringSeriesDayKey(task: SyncTaskLike): string | null {
  if (task.cancelled || task.parentId || task.isVirtualOccurrence) return null;
  const seriesKey = task.seriesId ?? (task.repeatConfig ? task.id : undefined);
  if (!seriesKey) return null;
  const anchor = task.dueDate ?? task.scheduledDate;
  if (anchor === undefined || !Number.isFinite(anchor)) return null;
  return `${seriesKey}|${toLocalDateKey(anchor)}`;
}

function getSemanticTwinKey(task: SyncTaskLike): string | null {
  if (task.cancelled || task.parentId || task.isVirtualOccurrence) return null;
  const cleanTitle = (task.title ?? '').trim().toLowerCase();
  if (!cleanTitle) return null;
  const cleanDesc = (task.description ?? '').trim().toLowerCase();
  const anchor = task.scheduledDate ?? task.dueDate;
  const dateKey = anchor !== undefined && Number.isFinite(anchor) ? toLocalDateKey(anchor) : '';
  const clockSlot = toLocalClockSlot(anchor, task.hasTime);
  const completedFlag = task.completed ? '1' : '0';
  const projectKey = task.projectId ?? '';
  const repeatSig = getRepeatSignature(task);
  return `${cleanTitle}|${cleanDesc}|${projectKey}|${dateKey}|${clockSlot}|${completedFlag}|${repeatSig}`;
}

export function deduplicateTasksCollection<TTask extends SyncTaskLike>(
  tasks: TTask[],
  tombstones: Record<string, number>,
  nowMs: number = Date.now(),
): DeduplicateTasksResult<TTask> {
  const pass1 = applyDeduplicationPass(tasks, tombstones, nowMs, getGoogleLinkKey);
  const pass1b = applyDeduplicationPass(pass1.tasks, pass1.tombstones, nowMs, getGoogleTaskIdOnlyKey);
  const pass2 = applyDeduplicationPass(pass1b.tasks, pass1b.tombstones, nowMs, getRecurringSeriesDayKey);
  const pass3 = applyDeduplicationPass(pass2.tasks, pass2.tombstones, nowMs, getSemanticTwinKey);
  const pass4 = deduplicateGoogleSameListTwins({
    tasks: pass3.tasks,
    tombstones: pass3.tombstones,
    nowMs,
    pickWinner: pickGoogleTwinWinner,
    remapReferences: remapSurvivorReferences,
  });
  return {
    tasks: pass4.tasks,
    tombstones: pass4.tombstones,
    didDeduplicate:
      pass1.didDeduplicate || pass1b.didDeduplicate || pass2.didDeduplicate || pass3.didDeduplicate || pass4.didDeduplicate,
  };
}
