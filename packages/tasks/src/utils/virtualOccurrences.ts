import type { Task } from '../types';
import {
  addDays,
  endOfDay,
  MS_PER_DAY,
  preserveTimeOfDay,
  startOfDay,
  toLocalDateKey,
} from './dateUtils';
import { alignRepeatStartWithAnchor, getOccurrencesBetween } from './repeatUtils';
import { isRecurringSeriesEnded } from './taskQueryUtils';

export const VIRTUAL_TASK_PREFIX = 'virtual__';

export function buildVirtualTaskId(sourceTaskId: string, dayMidnightMs: number): string {
  return `${VIRTUAL_TASK_PREFIX}${sourceTaskId}__${startOfDay(dayMidnightMs)}`;
}

export function parseVirtualTaskId(
  taskId: string,
): { sourceTaskId: string; dayMidnightMs: number } | null {
  if (!taskId.startsWith(VIRTUAL_TASK_PREFIX)) return null;
  const rest = taskId.slice(VIRTUAL_TASK_PREFIX.length);
  const sepIdx = rest.lastIndexOf('__');
  if (sepIdx <= 0) return null;

  const sourceTaskId = rest.slice(0, sepIdx);
  const dayMidnightMs = Number(rest.slice(sepIdx + 2));
  if (!sourceTaskId || !Number.isFinite(dayMidnightMs)) return null;
  return { sourceTaskId, dayMidnightMs: startOfDay(dayMidnightMs) };
}

function indexConcreteSeriesDates(tasks: Task[]): Map<string, Set<number>> {
  const map = new Map<string, Set<number>>();
  for (const task of tasks) {
    if (task.parentId) continue;
    const seriesKey = task.seriesId ?? (task.repeatConfig ? task.id : undefined);
    const startTs = task.scheduledDate ?? task.dueDate;
    if (!seriesKey || !startTs) continue;

    let set = map.get(seriesKey);
    if (!set) {
      set = new Set<number>();
      map.set(seriesKey, set);
    }
    const endTs = task.dueDate && task.dueDate > startTs ? task.dueDate : startTs;
    let cursor = startOfDay(startTs);
    const limit = startOfDay(endTs);
    let steps = 0;
    while (cursor <= limit && steps < 90) {
      set.add(cursor);
      cursor = addDays(cursor, 1);
      steps += 1;
    }
  }
  return map;
}

function computeProjectedOccurrencesForHead(
  head: Task,
  anchorStartMidnight: number,
  searchStartMs: number,
  toDayMs: number,
): number[] {
  const cfg = head.repeatConfig;
  if (!cfg) return [];

  // Keep repeatConfig.startDate aligned if concrete head was rescheduled earlier than stale startDate.
  const effectiveCfg = alignRepeatStartWithAnchor(cfg, anchorStartMidnight);

  if (effectiveCfg.endMode === 'occurrences' && effectiveCfg.endOccurrences) {
    const remainingFuture = effectiveCfg.endOccurrences - (head.occurrencesCount ?? 0) - 1;
    if (remainingFuture <= 0) return [];
    const allFromAnchor = getOccurrencesBetween(effectiveCfg, addDays(anchorStartMidnight, 1), toDayMs);
    return allFromAnchor
      .slice(0, remainingFuture)
      .filter((occMs) => occMs >= searchStartMs && occMs <= toDayMs);
  }

  return getOccurrencesBetween(effectiveCfg, searchStartMs, toDayMs);
}

function resolveProjectedDueDate(
  head: Task,
  occMidnight: number,
  projScheduled: number | undefined,
  anchorTs: number,
): number | undefined {
  if (head.dueDate !== undefined) {
    if (head.scheduledDate !== undefined && projScheduled !== undefined) {
      return projScheduled + (head.dueDate - head.scheduledDate);
    }
    return preserveTimeOfDay(occMidnight, head.dueDate);
  }
  return projScheduled === undefined ? preserveTimeOfDay(occMidnight, anchorTs) : undefined;
}

function createVirtualTaskInstance(
  head: Task,
  occMidnight: number,
  anchorTs: number,
): Task {
  const projScheduled =
    head.scheduledDate !== undefined
      ? preserveTimeOfDay(occMidnight, head.scheduledDate)
      : undefined;
  const projDue = resolveProjectedDueDate(head, occMidnight, projScheduled, anchorTs);

  return {
    ...head,
    id: buildVirtualTaskId(head.id, occMidnight),
    seriesId: head.seriesId ?? head.id,
    scheduledDate: projScheduled,
    dueDate: projDue,
    completed: false,
    cancelled: false,
    nextOccurrenceId: undefined,
    isVirtualOccurrence: true,
    virtualSourceTaskId: head.id,
  };
}

function isEligibleProjectionHead(head: Task, nowMs: number): boolean {
  if (head.cancelled || head.completed || head.parentId || !head.repeatConfig) return false;
  return !isRecurringSeriesEnded(head, nowMs);
}

function projectSingleHeadInRange(
  head: Task,
  fromDayMs: number,
  toDayMs: number,
  todayMs: number,
  nowMs: number,
  concreteSeriesDates: Map<string, Set<number>>,
): Task[] {
  if (!isEligibleProjectionHead(head, nowMs)) return [];
  const anchorTs = head.scheduledDate ?? head.dueDate;
  if (!anchorTs) return [];

  const anchorStartMidnight = startOfDay(anchorTs);
  const spanDays =
    head.dueDate && head.scheduledDate && head.dueDate > head.scheduledDate
      ? Math.round((startOfDay(head.dueDate) - startOfDay(head.scheduledDate)) / MS_PER_DAY)
      : 0;

  const earliestOccStart = Math.max(
    todayMs,
    addDays(anchorStartMidnight, 1),
    addDays(fromDayMs, -spanDays),
  );
  if (earliestOccStart > toDayMs) return [];

  const existingDates = concreteSeriesDates.get(head.seriesId ?? head.id);
  const occMidnights = computeProjectedOccurrencesForHead(
    head,
    anchorStartMidnight,
    earliestOccStart,
    toDayMs,
  );

  const items: Task[] = [];
  for (const occMidnight of occMidnights) {
    if (existingDates?.has(occMidnight)) continue;
    const occEndMidnight = addDays(occMidnight, spanDays);
    if (occEndMidnight < fromDayMs || occMidnight > toDayMs) continue;
    items.push(createVirtualTaskInstance(head, occMidnight, anchorTs));
  }
  return items;
}

/**
 * Projects virtual future occurrences of active recurring tasks overlapping [rangeStartMs, rangeEndMs].
 * Virtual occurrences are ephemeral display items and are never written directly to storage.
 */
export function projectRecurringTasksForDateRange(
  tasks: Task[],
  rangeStartMs: number,
  rangeEndMs: number,
  nowMs: number = Date.now(),
): Task[] {
  const fromDayMs = startOfDay(rangeStartMs);
  const toDayMs = endOfDay(rangeEndMs);
  const todayMs = startOfDay(nowMs);
  if (toDayMs < todayMs) return [];

  const concreteSeriesDates = indexConcreteSeriesDates(tasks);
  const projected: Task[] = [];

  for (const head of tasks) {
    projected.push(
      ...projectSingleHeadInRange(head, fromDayMs, toDayMs, todayMs, nowMs, concreteSeriesDates),
    );
  }

  return projected;
}

/**
 * Collects YYYY-MM-DD local date keys for both open concrete tasks and projected future recurring tasks
 * within [rangeStartMs, rangeEndMs] (used for calendar indicator dots).
 */
export function collectTaskDateKeysInRange(
  tasks: Task[],
  rangeStartMs: number,
  rangeEndMs: number,
  nowMs: number = Date.now(),
): Set<string> {
  const keys = new Set<string>();
  const projected = projectRecurringTasksForDateRange(tasks, rangeStartMs, rangeEndMs, nowMs);
  const combined = [...tasks, ...projected];

  for (const task of combined) {
    if (task.completed || task.cancelled || task.parentId) continue;
    const startTs = task.scheduledDate ?? task.dueDate;
    if (!startTs) continue;

    const endTs = task.dueDate && task.dueDate > startTs ? task.dueDate : startTs;
    let cursor = startOfDay(startTs);
    const limit = startOfDay(endTs);
    let steps = 0;
    while (cursor <= limit && steps < 60) {
      if (cursor >= startOfDay(rangeStartMs) && cursor <= endOfDay(rangeEndMs)) {
        keys.add(toLocalDateKey(cursor));
      }
      cursor = addDays(cursor, 1);
      steps += 1;
    }
  }

  return keys;
}
