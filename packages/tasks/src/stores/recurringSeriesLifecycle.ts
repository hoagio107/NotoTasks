import type { RepeatConfig, Task } from '../types';
import { startOfDay } from '../utils/dateUtils';
import { parseVirtualTaskId } from '../utils/virtualOccurrences';
import {
  buildNextRecurringOccurrence,
  buildRecurringOccurrenceOnDate,
  collectDescendantTaskIds,
} from './recurringSpawn';

export function appendExcludedDate(config: RepeatConfig, dayMidnightMs: number): RepeatConfig {
  const targetDay = startOfDay(dayMidnightMs);
  const existing = config.excludedDates ?? [];
  if (existing.some((ts) => startOfDay(ts) === targetDay)) return config;
  return { ...config, excludedDates: [...existing, targetDay] };
}

export function isOccurrenceLimitReached(config: RepeatConfig, nextCount: number): boolean {
  return (
    config.endMode === 'occurrences' &&
    Boolean(config.endOccurrences) &&
    nextCount >= (config.endOccurrences ?? 0)
  );
}

export function hasLiveNextOccurrence(task: Task, tasks: Task[]): boolean {
  if (!task.nextOccurrenceId) return false;
  return tasks.some((t) => t.id === task.nextOccurrenceId && !t.cancelled && !t.completed);
}

function findExistingSeriesOccurrenceOnDay(
  allTasks: Task[],
  seriesId: string,
  targetMidnightMs: number,
  excludeTaskId: string,
): Task | undefined {
  const targetDay = startOfDay(targetMidnightMs);
  return allTasks.find((t) => {
    if (t.id === excludeTaskId || t.cancelled || t.parentId) return false;
    const tSeries = t.seriesId ?? (t.repeatConfig ? t.id : undefined);
    if (tSeries !== seriesId) return false;
    const anchor = t.dueDate ?? t.scheduledDate;
    return anchor !== undefined && startOfDay(anchor) === targetDay;
  });
}

function advanceSeriesOnResolution(
  resolvedTask: Task,
  allTasks: Task[],
  now: number,
): Task[] {
  if (!resolvedTask.repeatConfig || hasLiveNextOccurrence(resolvedTask, allTasks)) {
    return [];
  }

  const seriesId = resolvedTask.seriesId ?? resolvedTask.id;
  resolvedTask.seriesId = seriesId;
  const nextCount = (resolvedTask.occurrencesCount ?? 0) + 1;
  resolvedTask.occurrencesCount = nextCount;

  const spawned = isOccurrenceLimitReached(resolvedTask.repeatConfig, nextCount)
    ? null
    : buildNextRecurringOccurrence(
        resolvedTask,
        resolvedTask,
        resolvedTask.repeatConfig,
        allTasks,
        now,
        { carryRepeatConfig: true, occurrencesCount: nextCount },
      );

  if (spawned) {
    const existing = findExistingSeriesOccurrenceOnDay(
      allTasks,
      seriesId,
      spawned.nextDateMidnight,
      resolvedTask.id,
    );
    if (existing) {
      resolvedTask.nextOccurrenceId = existing.id;
      resolvedTask.repeatConfig = undefined;
      return [];
    }
    resolvedTask.nextOccurrenceId = spawned.nextTask.id;
    resolvedTask.repeatConfig = undefined;
    return [spawned.nextTask, ...spawned.clonedSubtasks];
  }
  return [];
}

function rollbackUntouchedNextOccurrence(reopenedTask: Task, tasks: Task[]): Task[] {
  if (reopenedTask.repeatConfig) {
    reopenedTask.occurrencesCount = Math.max(0, (reopenedTask.occurrencesCount ?? 1) - 1);
    return tasks;
  }
  if (!reopenedTask.nextOccurrenceId) return tasks;

  const nextTask = tasks.find((t) => t.id === reopenedTask.nextOccurrenceId);
  const isUntouchedActiveHead = Boolean(
    nextTask &&
      !nextTask.completed &&
      !nextTask.cancelled &&
      !nextTask.nextOccurrenceId &&
      nextTask.repeatConfig,
  );
  if (!isUntouchedActiveHead || !nextTask) return tasks;

  reopenedTask.repeatConfig = nextTask.repeatConfig;
  reopenedTask.occurrencesCount = Math.max(0, (reopenedTask.occurrencesCount ?? 1) - 1);
  reopenedTask.nextOccurrenceId = undefined;

  const idsToRemove = collectDescendantTaskIds(nextTask.id, tasks);
  return tasks.filter((t) => !idsToRemove.has(t.id));
}

function materializeVirtualResolution(
  currentTasks: Task[],
  sourceTaskId: string,
  dayMidnightMs: number,
  mode: 'complete' | 'cancel',
  now: number,
): Task[] | null {
  const idx = currentTasks.findIndex((t) => t.id === sourceTaskId);
  if (idx === -1) return null;
  const source = currentTasks[idx];
  if (!source.repeatConfig) return null;

  const seriesId = source.seriesId ?? source.id;
  const spawned = buildRecurringOccurrenceOnDate(
    { ...source, seriesId },
    source,
    dayMidnightMs,
    source.repeatConfig,
    currentTasks,
    now,
    { carryRepeatConfig: false },
  );

  const concrete: Task = {
    ...spawned.nextTask,
    completed: mode === 'complete',
    completedAt: mode === 'complete' ? now : undefined,
    cancelled: mode === 'cancel',
    updatedAt: now,
  };
  const nextCount = (source.occurrencesCount ?? 0) + 1;
  const updatedConfig = appendExcludedDate(source.repeatConfig, dayMidnightMs);
  const updatedSource: Task = {
    ...source,
    seriesId,
    occurrencesCount: nextCount,
    repeatConfig: updatedConfig,
    updatedAt: now,
  };

  const nextList = [...currentTasks];
  nextList[idx] = updatedSource;
  nextList.push(concrete, ...spawned.clonedSubtasks);
  return nextList;
}

export function toggleTaskWithRecurrence(
  currentTasks: Task[],
  id: string,
  now: number,
): Task[] | null {
  const virtualParsed = parseVirtualTaskId(id);
  if (virtualParsed) {
    return materializeVirtualResolution(
      currentTasks,
      virtualParsed.sourceTaskId,
      virtualParsed.dayMidnightMs,
      'complete',
      now,
    );
  }

  let tasks = [...currentTasks];
  const taskIndex = tasks.findIndex((t) => t.id === id);
  if (taskIndex === -1) return null;

  const nextCompleted = !tasks[taskIndex].completed;
  const task: Task = {
    ...tasks[taskIndex],
    completed: nextCompleted,
    completedAt: nextCompleted ? now : undefined,
    cancelled: nextCompleted ? false : tasks[taskIndex].cancelled,
    updatedAt: now,
  };

  if (task.completed) {
    const appended = advanceSeriesOnResolution(task, tasks, now);
    tasks[taskIndex] = task;
    if (appended.length > 0) tasks.push(...appended);
    return tasks;
  }

  tasks[taskIndex] = task;
  tasks = rollbackUntouchedNextOccurrence(task, tasks);
  return tasks;
}

export function cancelTaskWithRecurrence(
  currentTasks: Task[],
  id: string,
  now: number,
): Task[] | null {
  const virtualParsed = parseVirtualTaskId(id);
  if (virtualParsed) {
    return materializeVirtualResolution(
      currentTasks,
      virtualParsed.sourceTaskId,
      virtualParsed.dayMidnightMs,
      'cancel',
      now,
    );
  }

  let tasks = [...currentTasks];
  const taskIndex = tasks.findIndex((t) => t.id === id);
  if (taskIndex === -1) return null;

  const nextCancelled = !tasks[taskIndex].cancelled;
  const task: Task = {
    ...tasks[taskIndex],
    cancelled: nextCancelled,
    completed: nextCancelled ? false : tasks[taskIndex].completed,
    completedAt: nextCancelled ? undefined : tasks[taskIndex].completedAt,
    updatedAt: now,
  };

  if (task.cancelled) {
    const appended = advanceSeriesOnResolution(task, tasks, now);
    tasks[taskIndex] = task;
    if (appended.length > 0) tasks.push(...appended);
    return tasks;
  }

  tasks[taskIndex] = task;
  tasks = rollbackUntouchedNextOccurrence(task, tasks);
  return tasks;
}

export {
  deleteTaskWithRecurrence,
  splitRecurringSeries,
  splitRecurringSeriesWithRemoved,
} from './recurringSeriesDelete';
export { findSeriesActiveHead, normalizeRecurringTasksIntegrity } from './recurringSeriesQueries';
