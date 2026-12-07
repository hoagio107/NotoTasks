import type { RecurringDeleteScope, RepeatConfig, Task } from '../types';
import { startOfDay } from '../utils/dateUtils';
import { parseVirtualTaskId } from '../utils/virtualOccurrences';
import {
  appendExcludedDate,
  hasLiveNextOccurrence,
  isOccurrenceLimitReached,
} from './recurringSeriesLifecycle';
import { buildNextRecurringOccurrence, collectDescendantTaskIds } from './recurringSpawn';

function spawnReplacementHeadOnDelete(
  currentTasks: Task[],
  target: Task,
  now: number,
): { replacementNextId: string | undefined; spawnedItems: Task[] } {
  if (!target.repeatConfig || target.completed || hasLiveNextOccurrence(target, currentTasks)) {
    return { replacementNextId: target.nextOccurrenceId, spawnedItems: [] };
  }

  const anchorDay = startOfDay(target.dueDate ?? target.scheduledDate ?? now);
  const updatedCfg: RepeatConfig = appendExcludedDate(target.repeatConfig, anchorDay);
  const nextCount = (target.occurrencesCount ?? 0) + 1;
  if (isOccurrenceLimitReached(updatedCfg, nextCount)) {
    return { replacementNextId: target.nextOccurrenceId, spawnedItems: [] };
  }

  const seriesTemplate: Task = { ...target, seriesId: target.seriesId ?? target.id };
  const spawned = buildNextRecurringOccurrence(
    seriesTemplate,
    seriesTemplate,
    updatedCfg,
    currentTasks,
    now,
    { carryRepeatConfig: true, occurrencesCount: nextCount },
  );
  if (!spawned) {
    return { replacementNextId: target.nextOccurrenceId, spawnedItems: [] };
  }
  return {
    replacementNextId: spawned.nextTask.id,
    spawnedItems: [spawned.nextTask, ...spawned.clonedSubtasks],
  };
}

function deleteSingleSeriesInstance(
  currentTasks: Task[],
  target: Task,
  now: number,
): { tasks: Task[]; removedIds: Set<string> } {
  const removedIds = collectDescendantTaskIds(target.id, currentTasks);
  const { replacementNextId, spawnedItems } = spawnReplacementHeadOnDelete(
    currentTasks,
    target,
    now,
  );

  const remaining = currentTasks
    .filter((t) => !removedIds.has(t.id))
    .map((t) =>
      t.nextOccurrenceId === target.id
        ? { ...t, nextOccurrenceId: replacementNextId, updatedAt: now }
        : t,
    );

  return { tasks: [...remaining, ...spawnedItems], removedIds };
}

function excludeVirtualOccurrenceFromSource(
  currentTasks: Task[],
  sourceTaskId: string,
  dayMidnightMs: number,
  virtualId: string,
  now: number,
): { tasks: Task[]; removedIds: Set<string> } {
  const idx = currentTasks.findIndex((t) => t.id === sourceTaskId);
  if (idx === -1) return { tasks: currentTasks, removedIds: new Set() };

  const src = currentTasks[idx];
  const srcRepeat = src.repeatConfig;
  if (!srcRepeat) return { tasks: currentTasks, removedIds: new Set() };

  const updated = [...currentTasks];
  updated[idx] = {
    ...src,
    repeatConfig: appendExcludedDate(srcRepeat, dayMidnightMs),
    occurrencesCount: (src.occurrencesCount ?? 0) + 1,
    updatedAt: now,
  };
  return { tasks: updated, removedIds: new Set([virtualId]) };
}

function deleteSeriesOrPlainTask(
  currentTasks: Task[],
  target: Task,
  scope: RecurringDeleteScope | undefined,
  now: number,
): { tasks: Task[]; removedIds: Set<string> } {
  const removedIds = collectDescendantTaskIds(target.id, currentTasks);
  const seriesId = target.seriesId ?? (target.repeatConfig ? target.id : undefined);

  if (seriesId && (scope === 'series' || Boolean(target.repeatConfig))) {
    for (const candidate of currentTasks) {
      if (candidate.seriesId === seriesId && !candidate.completed) {
        collectDescendantTaskIds(candidate.id, currentTasks).forEach((rid) => removedIds.add(rid));
      }
    }
  }

  const nextTasks = currentTasks
    .filter((t) => !removedIds.has(t.id))
    .map((t) =>
      seriesId && t.seriesId === seriesId && (t.repeatConfig || t.nextOccurrenceId)
        ? { ...t, repeatConfig: undefined, nextOccurrenceId: undefined, updatedAt: now }
        : t,
    );

  return { tasks: nextTasks, removedIds };
}

export function deleteTaskWithRecurrence(
  currentTasks: Task[],
  id: string,
  scope: RecurringDeleteScope | undefined,
  now: number,
): { tasks: Task[]; removedIds: Set<string> } {
  const virtualParsed = parseVirtualTaskId(id);
  if (virtualParsed) {
    if (scope === 'instance') {
      return excludeVirtualOccurrenceFromSource(
        currentTasks,
        virtualParsed.sourceTaskId,
        virtualParsed.dayMidnightMs,
        id,
        now,
      );
    }
    return deleteTaskWithRecurrence(currentTasks, virtualParsed.sourceTaskId, 'series', now);
  }

  const target = currentTasks.find((t) => t.id === id);
  if (!target) return { tasks: currentTasks, removedIds: new Set() };

  if (scope === 'instance') {
    return deleteSingleSeriesInstance(currentTasks, target, now);
  }
  return deleteSeriesOrPlainTask(currentTasks, target, scope, now);
}

export function splitRecurringSeriesWithRemoved(
  currentTasks: Task[],
  taskId: string,
  now: number,
): { tasks: Task[]; removedIds: Set<string> } | null {
  const sourceTask = currentTasks.find((t) => t.id === taskId);
  if (!sourceTask || !sourceTask.repeatConfig) return null;

  const anchorDay = startOfDay(sourceTask.dueDate ?? sourceTask.scheduledDate ?? now);
  const savedRepeat = appendExcludedDate(sourceTask.repeatConfig, anchorDay);
  const futureIds = new Set<string>();
  let chainId = sourceTask.nextOccurrenceId;

  while (chainId) {
    const chainTask = currentTasks.find((t) => t.id === chainId);
    if (!chainTask || futureIds.has(chainId)) break;
    collectDescendantTaskIds(chainId, currentTasks).forEach((did) => futureIds.add(did));
    chainId = chainTask.nextOccurrenceId;
  }

  const remaining =
    futureIds.size > 0 ? currentTasks.filter((t) => !futureIds.has(t.id)) : [...currentTasks];
  const nextCount = (sourceTask.occurrencesCount ?? 0) + 1;
  const seriesTemplate: Task = {
    ...sourceTask,
    seriesId: sourceTask.seriesId ?? sourceTask.id,
  };

  const spawned = isOccurrenceLimitReached(savedRepeat, nextCount)
    ? null
    : buildNextRecurringOccurrence(
        seriesTemplate,
        seriesTemplate,
        savedRepeat,
        currentTasks,
        now,
        { carryRepeatConfig: true, occurrencesCount: nextCount },
      );

  const standalone: Task = {
    ...sourceTask,
    repeatConfig: undefined,
    seriesId: undefined,
    occurrencesCount: undefined,
    nextOccurrenceId: undefined,
    updatedAt: now,
  };

  if (spawned) {
    remaining.push(spawned.nextTask, ...spawned.clonedSubtasks);
  }
  const repointed = remaining.map((t) => {
    if (t.id === taskId) return standalone;
    if (t.nextOccurrenceId === taskId) {
      return { ...t, nextOccurrenceId: spawned?.nextTask.id, updatedAt: now };
    }
    return t;
  });
  return { tasks: repointed, removedIds: futureIds };
}

export function splitRecurringSeries(
  currentTasks: Task[],
  taskId: string,
  now: number,
): Task[] | null {
  return splitRecurringSeriesWithRemoved(currentTasks, taskId, now)?.tasks ?? null;
}

