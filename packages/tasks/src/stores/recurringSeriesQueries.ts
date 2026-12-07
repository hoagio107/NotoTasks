import { generateId } from '@notoplus/core';
import type { RepeatConfig, Task } from '../types';
import { resolveTaskReminders, startOfDay } from '../utils/dateUtils';
import { alignRepeatStartWithAnchor, calculateFirstOccurrence } from '../utils/repeatUtils';

function findHeadBySeriesId(tasks: Task[], seriesId: string): Task | undefined {
  const openHead = tasks.find(
    (t) => t.seriesId === seriesId && Boolean(t.repeatConfig) && !t.completed && !t.cancelled,
  );
  if (openHead) return openHead;
  return tasks.find((t) => t.seriesId === seriesId && Boolean(t.repeatConfig));
}

function followNextOccurrenceChain(tasks: Task[], startTask: Task): Task | undefined {
  let cursor: Task | undefined = startTask;
  const visited = new Set<string>();
  while (cursor?.nextOccurrenceId && !visited.has(cursor.id)) {
    visited.add(cursor.id);
    const next = tasks.find((t) => t.id === cursor?.nextOccurrenceId);
    if (!next) break;
    cursor = next;
  }
  return cursor?.repeatConfig ? cursor : undefined;
}

export function findSeriesActiveHead(tasks: Task[], task: Task): Task | undefined {
  const liveTask = tasks.find((t) => t.id === task.id) ?? task;
  if (liveTask.virtualSourceTaskId) {
    const virtualSource = tasks.find((t) => t.id === liveTask.virtualSourceTaskId);
    if (virtualSource) return virtualSource;
  }
  if (liveTask.repeatConfig && !liveTask.completed && !liveTask.cancelled) {
    return liveTask;
  }
  if (liveTask.seriesId) {
    const bySeries = findHeadBySeriesId(tasks, liveTask.seriesId);
    if (bySeries) return bySeries;
  }
  return followNextOccurrenceChain(tasks, liveTask);
}

function collectSelfRepeatAlignment(
  task: Task,
  patches: Map<string, Partial<Task>>,
): void {
  const activeRepeat = patches.get(task.id)?.repeatConfig ?? task.repeatConfig;
  const anchorTs = task.scheduledDate ?? task.dueDate;
  if (!activeRepeat || task.completed || task.cancelled || anchorTs === undefined) return;
  const aligned = alignRepeatStartWithAnchor(activeRepeat, anchorTs);
  if (aligned !== activeRepeat) {
    patches.set(task.id, { ...patches.get(task.id), repeatConfig: aligned });
  }
}

function collectTaskIntegrityPatch(
  task: Task,
  byId: Map<string, Task>,
  patches: Map<string, Partial<Task>>,
): void {
  if (!task.repeatConfig && !task.nextOccurrenceId) return;

  const rootSeriesId = task.seriesId ?? task.id;
  if (!task.seriesId) {
    patches.set(task.id, { ...patches.get(task.id), seriesId: rootSeriesId });
  }
  if (!task.nextOccurrenceId) {
    collectSelfRepeatAlignment(task, patches);
    return;
  }

  const next = byId.get(task.nextOccurrenceId);
  if (!next || next.cancelled) return;

  if (next.seriesId !== rootSeriesId) {
    patches.set(next.id, { ...patches.get(next.id), seriesId: rootSeriesId });
  }
  if (!task.repeatConfig) return;

  if (!next.repeatConfig && !patches.get(next.id)?.repeatConfig) {
    patches.set(next.id, { ...patches.get(next.id), repeatConfig: task.repeatConfig });
  }
  patches.set(task.id, { ...patches.get(task.id), repeatConfig: undefined });
}

export function normalizeRecurringTasksIntegrity(
  tasks: Task[],
  now: number,
): { tasks: Task[]; didChange: boolean } {
  const byId = new Map<string, Task>();
  tasks.forEach((t) => byId.set(t.id, t));
  const patches = new Map<string, Partial<Task>>();

  for (const task of tasks) {
    collectTaskIntegrityPatch(task, byId, patches);
  }

  if (patches.size === 0) return { tasks, didChange: false };
  const normalized = tasks.map((t) => {
    const patch = patches.get(t.id);
    return patch ? { ...t, ...patch, updatedAt: t.updatedAt || now } : t;
  });
  return { tasks: normalized, didChange: true };
}

function normalizeInitialRepeatOptions(
  opts: Partial<Task>,
  newId: string,
  now: number,
): Partial<Task> {
  if (!opts.repeatConfig) return opts;

  const dateAnchor = opts.scheduledDate ?? opts.dueDate;
  const rawAnchor = opts.repeatConfig.startDate ?? dateAnchor ?? now;
  const startAnchor =
    dateAnchor !== undefined && startOfDay(dateAnchor) < startOfDay(rawAnchor)
      ? startOfDay(dateAnchor)
      : rawAnchor;
  const nextRepeat: RepeatConfig = { ...opts.repeatConfig, startDate: startAnchor };
  const enriched: Partial<Task> = {
    ...opts,
    repeatConfig: nextRepeat,
    seriesId: opts.seriesId ?? newId,
  };

  if (!enriched.dueDate && !enriched.scheduledDate) {
    const firstDate = calculateFirstOccurrence(startAnchor, nextRepeat);
    if (firstDate) {
      enriched.dueDate = firstDate;
      enriched.scheduledDate = firstDate;
    }
  } else if (!enriched.dueDate && enriched.scheduledDate) {
    enriched.dueDate = enriched.scheduledDate;
  }
  return enriched;
}

export function buildCreatedTask(
  title: string,
  options: Partial<Task> | undefined,
  now: number,
): Task {
  const newId = generateId();
  const opts = normalizeInitialRepeatOptions({ ...(options ?? {}) }, newId, now);

  const isCompleted = Boolean(opts.completed);
  return {
    id: newId,
    title,
    description: opts.description ?? '',
    completed: isCompleted,
    completedAt: isCompleted ? (opts.completedAt ?? now) : undefined,
    createdAt: now,
    updatedAt: now,
    occurrencesCount: 0,
    ...opts,
    reminders: resolveTaskReminders(
      opts.reminders,
      opts.dueDate ?? opts.scheduledDate,
      opts.hasTime,
    ),
  };
}

