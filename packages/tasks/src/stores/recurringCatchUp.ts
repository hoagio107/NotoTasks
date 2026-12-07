import type { RepeatConfig, Task } from '../types';
import { preserveTimeOfDay, startOfDay } from '../utils/dateUtils';
import { calculateNextOccurrence } from '../utils/repeatUtils';
import {
  buildRecurringOccurrenceOnDate,
  cloneRemindersForNextDate,
  isOverdueRecurringTask,
} from './recurringSpawn';
import { normalizeRecurringTasksIntegrity } from './recurringSeriesLifecycle';

const MAX_MISSED_STEPS = 3660;

interface CatchupContext {
  allTasks: Task[];
  todayStartMs: number;
  now: number;
  spawnedAll: Task[];
  updates: Record<string, Partial<Task>>;
}

function scanCatchupHorizon(
  anchorTs: number,
  cfg: RepeatConfig,
  initialCount: number,
  todayStartMs: number,
): { lastMissedMidnight: number | null; nextActiveMidnight: number | null; stepsTaken: number } {
  let cursorTs = anchorTs;
  let count = initialCount;
  let lastMissedMidnight: number | null = null;

  for (let i = 0; i < MAX_MISSED_STEPS; i += 1) {
    if (cfg.endMode === 'occurrences' && cfg.endOccurrences && count + 1 >= cfg.endOccurrences) {
      return { lastMissedMidnight, nextActiveMidnight: null, stepsTaken: count - initialCount };
    }
    const candidateMidnight = calculateNextOccurrence(cursorTs, cfg);
    if (!candidateMidnight) {
      return { lastMissedMidnight, nextActiveMidnight: null, stepsTaken: count - initialCount };
    }
    count += 1;
    if (candidateMidnight >= todayStartMs) {
      return {
        lastMissedMidnight,
        nextActiveMidnight: candidateMidnight,
        stepsTaken: count - initialCount,
      };
    }
    lastMissedMidnight = candidateMidnight;
    cursorTs = candidateMidnight;
  }

  return { lastMissedMidnight, nextActiveMidnight: null, stepsTaken: count - initialCount };
}

function buildShiftedTaskDates(task: Task, targetMidnight: number, now: number): Partial<Task> {
  const anchorTs = task.dueDate ?? task.scheduledDate ?? now;
  const shiftedDue = preserveTimeOfDay(targetMidnight, anchorTs);
  const timeShift = shiftedDue - anchorTs;
  const shiftedScheduled = task.scheduledDate
    ? task.dueDate
      ? shiftedDue - (task.dueDate - task.scheduledDate)
      : shiftedDue
    : undefined;

  return {
    dueDate:
      task.dueDate !== undefined || task.scheduledDate === undefined ? shiftedDue : undefined,
    scheduledDate: shiftedScheduled,
    reminders: cloneRemindersForNextDate(
      task.reminders,
      anchorTs,
      shiftedDue,
      timeShift,
      task.hasTime,
    ),
  };
}

function hasOtherOpenOverdueInSeries(
  allTasks: Task[],
  seriesId: string,
  excludeTaskId: string,
  todayStartMs: number,
): boolean {
  return allTasks.some((t) => {
    if (t.id === excludeTaskId || t.seriesId !== seriesId) return false;
    if (t.completed || t.cancelled || t.parentId) return false;
    const ts = t.dueDate ?? t.scheduledDate;
    return Boolean(ts && startOfDay(ts) < todayStartMs);
  });
}

function findConcreteOccurrenceForSeriesDay(
  tasks: Task[],
  spawned: Task[],
  seriesId: string,
  targetMidnight: number,
  excludeTaskId: string,
): Task | undefined {
  const targetDay = startOfDay(targetMidnight);
  const matches = (t: Task): boolean => {
    if (t.id === excludeTaskId || t.cancelled || t.parentId) return false;
    const tSeries = t.seriesId ?? (t.repeatConfig ? t.id : undefined);
    if (tSeries !== seriesId) return false;
    const ts = t.dueDate ?? t.scheduledDate;
    return ts !== undefined && startOfDay(ts) === targetDay;
  };
  return tasks.find(matches) ?? spawned.find(matches);
}

function linkOrSpawnTargetOccurrence(
  ctx: CatchupContext,
  task: Task,
  seriesId: string,
  cfg: RepeatConfig,
  targetMidnight: number,
  overduePatch: Partial<Task>,
  nextCount: number,
): void {
  const existing = findConcreteOccurrenceForSeriesDay(
    ctx.allTasks,
    ctx.spawnedAll,
    seriesId,
    targetMidnight,
    task.id,
  );
  if (existing) {
    ctx.updates[task.id] = {
      ...overduePatch,
      seriesId,
      repeatConfig: undefined,
      nextOccurrenceId: existing.id,
    };
    if (!existing.repeatConfig && !existing.completed) {
      ctx.updates[existing.id] = {
        ...(ctx.updates[existing.id] ?? {}),
        repeatConfig: cfg,
        seriesId,
      };
    }
    return;
  }

  const seriesTemplate: Task = { ...task, seriesId };
  const spawned = buildRecurringOccurrenceOnDate(
    seriesTemplate,
    seriesTemplate,
    targetMidnight,
    cfg,
    ctx.allTasks,
    ctx.now,
    { carryRepeatConfig: true, occurrencesCount: nextCount },
  );
  ctx.updates[task.id] = {
    ...overduePatch,
    seriesId,
    repeatConfig: undefined,
    nextOccurrenceId: spawned.nextTask.id,
  };
  ctx.spawnedAll.push(spawned.nextTask, ...spawned.clonedSubtasks);
}

function spawnCatchupForTask(ctx: CatchupContext, task: Task): void {
  if (!isOverdueRecurringTask(task, ctx.todayStartMs, ctx.allTasks) || !task.repeatConfig) return;

  const cfg = task.repeatConfig;
  const seriesId = task.seriesId ?? task.id;
  const anchorTs = task.dueDate ?? task.scheduledDate ?? ctx.now;
  const baseCount = task.occurrencesCount ?? 0;

  const { lastMissedMidnight, nextActiveMidnight, stepsTaken } = scanCatchupHorizon(
    anchorTs,
    cfg,
    baseCount,
    ctx.todayStartMs,
  );

  const hasExistingOverdue = hasOtherOpenOverdueInSeries(
    ctx.allTasks,
    seriesId,
    task.id,
    ctx.todayStartMs,
  );
  const nextCount = baseCount + Math.max(1, stepsTaken);

  if (nextActiveMidnight !== null) {
    if (hasExistingOverdue) {
      ctx.updates[task.id] = {
        ...buildShiftedTaskDates(task, nextActiveMidnight, ctx.now),
        occurrencesCount: nextCount - 1,
        seriesId,
      };
      return;
    }
    const overduePatch: Partial<Task> =
      lastMissedMidnight !== null ? buildShiftedTaskDates(task, lastMissedMidnight, ctx.now) : {};
    linkOrSpawnTargetOccurrence(ctx, task, seriesId, cfg, nextActiveMidnight, overduePatch, nextCount);
    return;
  }

  if (lastMissedMidnight !== null && !hasExistingOverdue) {
    linkOrSpawnTargetOccurrence(ctx, task, seriesId, cfg, lastMissedMidnight, {}, nextCount);
  }
}

export function computeAutoSpawnedTasks(tasks: Task[], now: number): Task[] | null {
  const integrity = normalizeRecurringTasksIntegrity(tasks, now);
  const ctx: CatchupContext = {
    allTasks: integrity.tasks,
    todayStartMs: startOfDay(now),
    now,
    spawnedAll: [],
    updates: {},
  };

  for (const task of ctx.allTasks) {
    spawnCatchupForTask(ctx, task);
  }

  if (!integrity.didChange && Object.keys(ctx.updates).length === 0 && ctx.spawnedAll.length === 0) {
    return null;
  }

  const merged = ctx.allTasks.map((t) =>
    ctx.updates[t.id] ? { ...t, ...ctx.updates[t.id], updatedAt: now } : t,
  );
  return [...merged, ...ctx.spawnedAll];
}
