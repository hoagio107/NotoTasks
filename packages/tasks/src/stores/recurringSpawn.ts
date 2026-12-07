import { generateId } from '@notoplus/core';
import type { Reminder, RepeatConfig, Task } from '../types';
import {
  computeReminderTimestamp,
  normalizeSignedReminderOffset,
  preserveTimeOfDay,
  startOfDay,
  toLocalDateKey,
} from '../utils/dateUtils';
import { alignRepeatStartWithAnchor, calculateNextOccurrence } from '../utils/repeatUtils';

const DETERMINISTIC_OCC_PREFIX = 'rec:';
const DETERMINISTIC_OCC_SUFFIX_RE = /:\d{4}-\d{2}-\d{2}$/;

/**
 * Produces a deterministic occurrence ID for a recurring series on a given local date
 * so two offline devices spawning the same recurring occurrence converge to one task on sync.
 */
export function buildDeterministicOccurrenceId(
  seriesId: string,
  targetDateMidnight: number,
): string {
  const withoutPrefix = seriesId.startsWith(DETERMINISTIC_OCC_PREFIX)
    ? seriesId.slice(DETERMINISTIC_OCC_PREFIX.length)
    : seriesId;
  const baseSeries = withoutPrefix.replace(DETERMINISTIC_OCC_SUFFIX_RE, '') || seriesId;
  return `${DETERMINISTIC_OCC_PREFIX}${baseSeries}:${toLocalDateKey(targetDateMidnight)}`;
}

function buildDeterministicSubtaskId(newRootId: string, sourceChildId: string): string {
  const markerIdx = sourceChildId.lastIndexOf('__sub__');
  const stableSuffix = markerIdx >= 0 ? sourceChildId.slice(markerIdx + 7) : sourceChildId;
  return `${newRootId}__sub__${stableSuffix}`;
}

export interface SpawnedOccurrenceResult {
  nextTask: Task;
  clonedSubtasks: Task[];
  nextDateMidnight: number;
}

export const STRIPPED_EXTERNAL_LINK_FIELDS = {
  googleTaskId: undefined,
  googleTaskListId: undefined,
  googleRemoteUpdatedAt: undefined,
  googleEtag: undefined,
} as const;

export function cloneRemindersForNextDate(
  reminders: Reminder[] | undefined,
  previousDueDate: number | undefined,
  nextDueDate: number,
  timeShift: number,
  hasTimeOverride?: boolean,
): Reminder[] | undefined {
  return reminders?.map((rem) => {
    const signedOffset = normalizeSignedReminderOffset(rem, previousDueDate);
    const nextTime =
      rem.reminderMode === 'relative'
        ? computeReminderTimestamp(nextDueDate, signedOffset, hasTimeOverride)
        : rem.time + timeShift;

    return {
      ...rem,
      id: generateId(),
      offsetMinutes: rem.reminderMode === 'relative' ? signedOffset : rem.offsetMinutes,
      time: nextTime,
      snoozedUntil: undefined,
      status: undefined as Reminder['status'],
    };
  });
}

/**
 * Recursively clones all non-cancelled descendant subtasks (level 1, level 2, etc.)
 * and resets their completion status (`completed: false`) for the next routine occurrence.
 */
export function cloneSubtasksTreeForOccurrence(
  templateRootId: string,
  newRootId: string,
  allTasks: Task[],
  now: number,
): Task[] {
  const cloned: Task[] = [];
  const queue: Array<{ sourceParentId: string; targetParentId: string }> = [
    { sourceParentId: templateRootId, targetParentId: newRootId },
  ];
  const visited = new Set<string>([templateRootId]);

  while (queue.length > 0) {
    const current = queue.shift();
    if (!current) continue;

    const children = allTasks.filter(
      (t) => t.parentId === current.sourceParentId && !t.cancelled && !visited.has(t.id),
    );

    for (const child of children) {
      visited.add(child.id);
      const newChildId = buildDeterministicSubtaskId(newRootId, child.id);
      cloned.push({
        ...child,
        ...STRIPPED_EXTERNAL_LINK_FIELDS,
        id: newChildId,
        parentId: current.targetParentId,
        completed: false,
        completedAt: undefined,
        cancelled: false,
        repeatConfig: undefined,
        seriesId: undefined,
        occurrencesCount: undefined,
        nextOccurrenceId: undefined,
        isVirtualOccurrence: undefined,
        virtualSourceTaskId: undefined,
        reminders: undefined,
        createdAt: now,
        updatedAt: now,
      });
      queue.push({ sourceParentId: child.id, targetParentId: newChildId });
    }
  }

  return cloned;
}

/**
 * Materializes a concrete recurring occurrence at a specific target local-midnight timestamp.
 */
export function buildRecurringOccurrenceOnDate(
  templateTask: Task,
  anchorTask: Task,
  targetDateMidnight: number,
  repeatConfig: RepeatConfig,
  allTasks: Task[],
  now: number,
  options: { carryRepeatConfig: boolean; occurrencesCount?: number },
): SpawnedOccurrenceResult {
  const currentAnchorTs = anchorTask.dueDate ?? anchorTask.scheduledDate ?? now;
  const nextDateMidnight = startOfDay(targetDateMidnight);
  const nextDueDate = preserveTimeOfDay(nextDateMidnight, currentAnchorTs);
  const timeShift = nextDueDate - currentAnchorTs;

  const nextScheduledDate = anchorTask.scheduledDate
    ? anchorTask.dueDate
      ? nextDueDate - (anchorTask.dueDate - anchorTask.scheduledDate)
      : nextDueDate
    : undefined;

  const seriesId = templateTask.seriesId ?? templateTask.id;
  const nextTaskId = buildDeterministicOccurrenceId(seriesId, nextDateMidnight);
  const nextTask: Task = {
    ...templateTask,
    ...STRIPPED_EXTERNAL_LINK_FIELDS,
    id: nextTaskId,
    seriesId,
    completed: false,
    completedAt: undefined,
    cancelled: false,
    createdAt: now,
    updatedAt: now,
    dueDate:
      anchorTask.dueDate !== undefined || anchorTask.scheduledDate === undefined
        ? nextDueDate
        : undefined,
    scheduledDate: nextScheduledDate,
    reminders: cloneRemindersForNextDate(
      anchorTask.reminders,
      currentAnchorTs,
      nextDueDate,
      timeShift,
      anchorTask.hasTime,
    ),
    occurrencesCount: options.occurrencesCount ?? templateTask.occurrencesCount,
    repeatConfig: options.carryRepeatConfig ? repeatConfig : undefined,
    nextOccurrenceId: undefined,
    isVirtualOccurrence: undefined,
    virtualSourceTaskId: undefined,
  };

  const clonedSubtasks = cloneSubtasksTreeForOccurrence(
    templateTask.id,
    nextTaskId,
    allTasks,
    now,
  );

  return { nextTask, clonedSubtasks, nextDateMidnight };
}

/**
 * Generates the next Task occurrence (and reset multi-level subtasks) strictly after anchorTask's date.
 * Returns null if the recurrence series has ended.
 */
export function buildNextRecurringOccurrence(
  templateTask: Task,
  anchorTask: Task,
  repeatConfig: RepeatConfig,
  allTasks: Task[],
  now: number,
  options: { carryRepeatConfig: boolean; occurrencesCount?: number },
): SpawnedOccurrenceResult | null {
  const currentAnchorTs = anchorTask.dueDate ?? anchorTask.scheduledDate ?? now;
  const effectiveConfig = alignRepeatStartWithAnchor(repeatConfig, currentAnchorTs);
  const nextDateMidnight = calculateNextOccurrence(currentAnchorTs, effectiveConfig);
  if (!nextDateMidnight) return null;

  return buildRecurringOccurrenceOnDate(
    templateTask,
    anchorTask,
    nextDateMidnight,
    effectiveConfig,
    allTasks,
    now,
    options,
  );
}

/**
 * Collects all descendant task IDs (including children, grandchildren, etc.) via BFS.
 */
export function collectDescendantTaskIds(rootId: string, tasks: Task[]): Set<string> {
  const toDelete = new Set<string>([rootId]);
  const queue: string[] = [rootId];

  while (queue.length > 0) {
    const currentId = queue.shift();
    if (!currentId) continue;
    for (const t of tasks) {
      if (t.parentId === currentId && !toDelete.has(t.id)) {
        toDelete.add(t.id);
        queue.push(t.id);
      }
    }
  }
  return toDelete;
}

export function isOverdueRecurringTask(task: Task, todayStartMs: number, allTasks: Task[]): boolean {
  if (task.completed || task.cancelled || !task.repeatConfig) return false;
  const effectiveTs = task.dueDate ?? task.scheduledDate;
  if (!effectiveTs || startOfDay(effectiveTs) >= todayStartMs) return false;

  if (
    task.nextOccurrenceId &&
    allTasks.some((t) => t.id === task.nextOccurrenceId && !t.cancelled)
  ) {
    return false;
  }
  return true;
}
