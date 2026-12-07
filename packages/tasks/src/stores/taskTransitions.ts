import { generateId } from '@notoplus/core';
import type { Task } from '../types';
import { resolveTaskReminders } from '../utils/dateUtils';
import { alignRepeatStartWithAnchor, calculateFirstOccurrence } from '../utils/repeatUtils';
import { STRIPPED_EXTERNAL_LINK_FIELDS } from './recurringSpawn';
import { computeAutoSpawnedTasks } from './recurringCatchUp';
import {
  cancelTaskWithRecurrence,
  deleteTaskWithRecurrence,
  findSeriesActiveHead,
  normalizeRecurringTasksIntegrity,
  splitRecurringSeries,
  splitRecurringSeriesWithRemoved,
  toggleTaskWithRecurrence,
} from './recurringSeriesLifecycle';
import type { TasksState } from './types';
import type { IStorageAdapter } from '../db/IStorageAdapter';

export const VIEW_PREF_KEYS: Array<[string, keyof TasksState]> = [
  ['notoplus_view_showCompleted', 'showCompleted'],
  ['notoplus_view_showSubtasksInList', 'showSubtasksInList'],
  ['notoplus_view_showTagsInList', 'showTagsInList'],
  ['notoplus_view_showProjectsInList', 'showProjectsInList'],
  ['notoplus_view_showDescriptionsInList', 'showDescriptionsInList'],
  ['notoplus_view_isKanbanView', 'isKanbanView'],
  ['notoplus_view_showLunarCalendar', 'showLunarCalendar'],
  ['notoplus_view_groupByTimeBlock', 'groupByTimeBlock'],
];

export async function loadInitialViewPrefs(
  storage: IStorageAdapter,
): Promise<Partial<TasksState>> {
  const updates: Partial<TasksState> = {};
  try {
    const activeTab = await storage.getItem('notoplus_view_activeTab');
    if (activeTab) updates.activeTasksTab = activeTab as TasksState['activeTasksTab'];

    for (const [key, field] of VIEW_PREF_KEYS) {
      const raw = await storage.getItem(key);
      if (raw) {
        Object.assign(updates, { [field]: JSON.parse(raw) as boolean });
      }
    }
  } catch (err) {
    console.warn('Failed loading task view preferences', err);
  }
  return updates;
}

function normalizeRepeatMetadata(
  task: Task,
  metadata: Partial<Task>,
  nextDue: number | undefined,
  nextScheduled: number | undefined,
  now: number,
): { repeatConfig?: Task['repeatConfig']; dueDate?: number; scheduledDate?: number } {
  const anchor = nextScheduled ?? nextDue;
  if (!metadata.repeatConfig) {
    if ('repeatConfig' in metadata || !task.repeatConfig) {
      return { dueDate: nextDue, scheduledDate: nextScheduled };
    }
    const aligned = alignRepeatStartWithAnchor(task.repeatConfig, anchor, now);
    return aligned !== task.repeatConfig
      ? { repeatConfig: aligned, dueDate: nextDue, scheduledDate: nextScheduled }
      : { dueDate: nextDue, scheduledDate: nextScheduled };
  }
  const rawAnchor = metadata.repeatConfig.startDate ?? anchor ?? task.repeatConfig?.startDate ?? now;
  const repeatConfig = alignRepeatStartWithAnchor(
    { ...metadata.repeatConfig, startDate: rawAnchor },
    anchor,
    now,
  );
  if (nextDue !== undefined || nextScheduled !== undefined) {
    return { repeatConfig, dueDate: nextDue, scheduledDate: nextScheduled };
  }
  const firstDate =
    calculateFirstOccurrence(repeatConfig.startDate ?? rawAnchor, repeatConfig) ?? undefined;
  return { repeatConfig, dueDate: firstDate, scheduledDate: firstDate };
}

export function applyMetadataToTask(task: Task, metadata: Partial<Task>, now: number): Task {
  const updatedMeta = { ...metadata };
  const initialDue = 'dueDate' in metadata ? metadata.dueDate : task.dueDate;
  const initialScheduled = 'scheduledDate' in metadata ? metadata.scheduledDate : task.scheduledDate;

  const repeatResolved = normalizeRepeatMetadata(task, metadata, initialDue, initialScheduled, now);
  if (repeatResolved.repeatConfig) {
    updatedMeta.repeatConfig = repeatResolved.repeatConfig;
    updatedMeta.seriesId = task.seriesId ?? task.id;
    if (initialDue === undefined && initialScheduled === undefined) {
      updatedMeta.dueDate = repeatResolved.dueDate;
      updatedMeta.scheduledDate = repeatResolved.scheduledDate;
    }
  }

  const effectiveHasTime = 'hasTime' in metadata ? metadata.hasTime : task.hasTime;
  const baseReminders = 'reminders' in metadata ? metadata.reminders : task.reminders;
  if (baseReminders) {
    updatedMeta.reminders = resolveTaskReminders(
      baseReminders,
      repeatResolved.dueDate ?? repeatResolved.scheduledDate,
      effectiveHasTime,
    );
  }
  return { ...task, ...updatedMeta, updatedAt: now };
}

export function cloneTaskTree(existing: Task[], rootId: string, now: number): Task[] {
  const created: Task[] = [];
  const copyNode = (sourceId: string, newParentId?: string): void => {
    const source = existing.find((t) => t.id === sourceId);
    if (!source) return;
    const newId = generateId();
    created.push({
      ...source,
      ...STRIPPED_EXTERNAL_LINK_FIELDS,
      id: newId,
      title: newParentId ? source.title : `${source.title} (Copy)`,
      parentId: newParentId,
      seriesId: source.repeatConfig && !newParentId ? newId : undefined,
      nextOccurrenceId: undefined,
      occurrencesCount: source.repeatConfig && !newParentId ? 0 : undefined,
      completed: false,
      completedAt: undefined,
      cancelled: false,
      createdAt: now,
      updatedAt: now,
    });
    existing.filter((t) => t.parentId === sourceId).forEach((c) => copyNode(c.id, newId));
  };

  copyNode(rootId);
  return created;
}

export {
  cancelTaskWithRecurrence,
  computeAutoSpawnedTasks,
  deleteTaskWithRecurrence,
  findSeriesActiveHead,
  normalizeRecurringTasksIntegrity,
  splitRecurringSeries,
  splitRecurringSeriesWithRemoved,
  toggleTaskWithRecurrence,
};
