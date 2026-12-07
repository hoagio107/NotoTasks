import { generateId } from '@notoplus/core';
import type { GlobalTag, Project, Task } from '../types';
import { parseVirtualTaskId } from '../utils/virtualOccurrences';
import { collectDescendantTaskIds } from './recurringSpawn';
import { deleteTaskWithRecurrence, toggleTaskWithRecurrence } from './recurringSeriesLifecycle';

export const DEFAULT_TAG_COLOR = '#3b82f6';

export function ensureTagsRegistryFromTasks(
  existingTags: GlobalTag[],
  tasks: Task[],
  now: number,
): GlobalTag[] {
  const byLowerName = new Map<string, GlobalTag>();
  for (const tag of existingTags) {
    byLowerName.set(tag.name.toLowerCase(), tag);
  }

  let hasAdded = false;
  const merged = [...existingTags];

  for (const task of tasks) {
    for (const rawName of task.tags ?? []) {
      const trimmed = rawName.trim();
      if (!trimmed) continue;
      const key = trimmed.toLowerCase();
      if (!byLowerName.has(key)) {
        const created: GlobalTag = {
          id: generateId(),
          name: trimmed,
          color: DEFAULT_TAG_COLOR,
          createdAt: now,
          updatedAt: now,
        };
        byLowerName.set(key, created);
        merged.push(created);
        hasAdded = true;
      }
    }
  }

  return hasAdded ? merged : existingTags;
}

export function upsertGlobalTagInList(
  tags: GlobalTag[],
  name: string,
  color: string,
  now: number,
): { nextTags: GlobalTag[]; tag: GlobalTag } {
  const trimmed = name.trim();
  const existing = tags.find((t) => t.name.toLowerCase() === trimmed.toLowerCase());
  if (existing) {
    if (existing.color === color && existing.name === trimmed) {
      return { nextTags: tags, tag: existing };
    }
    const updated: GlobalTag = { ...existing, name: trimmed, color, updatedAt: now };
    return {
      nextTags: tags.map((t) => (t.id === existing.id ? updated : t)),
      tag: updated,
    };
  }

  const created: GlobalTag = {
    id: generateId(),
    name: trimmed,
    color,
    createdAt: now,
    updatedAt: now,
  };
  return { nextTags: [...tags, created], tag: created };
}

export function renameTagAcrossData(
  tasks: Task[],
  globalTags: GlobalTag[],
  oldName: string,
  newName: string,
  now: number,
): { tasks: Task[]; globalTags: GlobalTag[]; removedTagIds: string[] } {
  const cleanNew = newName.trim();
  const oldTrimmed = oldName.trim();
  if (!cleanNew || !oldTrimmed || cleanNew === oldTrimmed) {
    return { tasks, globalTags, removedTagIds: [] };
  }

  const oldLower = oldTrimmed.toLowerCase();
  const targetLower = cleanNew.toLowerCase();

  const updatedTasks = tasks.map((task) => {
    if (!task.tags?.some((t) => t.toLowerCase() === oldLower)) return task;
    const seenLower = new Set<string>();
    const deduplicated: string[] = [];
    for (const rawTag of task.tags) {
      const mapped = rawTag.toLowerCase() === oldLower ? cleanNew : rawTag;
      const mappedKey = mapped.toLowerCase();
      if (!seenLower.has(mappedKey)) {
        seenLower.add(mappedKey);
        deduplicated.push(mapped);
      }
    }
    return { ...task, tags: deduplicated, updatedAt: now };
  });

  const existingTarget = globalTags.find(
    (g) => g.name.toLowerCase() === targetLower && g.name.toLowerCase() !== oldLower,
  );
  const removedTagIds: string[] = [];

  const updatedTags = existingTarget
    ? globalTags.filter((g) => {
        if (g.name.toLowerCase() === oldLower) {
          removedTagIds.push(g.id);
          return false;
        }
        return true;
      })
    : globalTags.map((g) =>
        g.name.toLowerCase() === oldLower ? { ...g, name: cleanNew, updatedAt: now } : g,
      );

  return { tasks: updatedTasks, globalTags: updatedTags, removedTagIds };
}

export function removeTagAcrossData(
  tasks: Task[],
  globalTags: GlobalTag[],
  tagIdOrName: string,
  now: number,
): { tasks: Task[]; globalTags: GlobalTag[]; removedTagIds: string[]; resolvedLowerName: string } {
  const matchedByIdOrName = globalTags.find(
    (g) => g.id === tagIdOrName || g.name.toLowerCase() === tagIdOrName.toLowerCase(),
  );
  const lower = (matchedByIdOrName?.name ?? tagIdOrName).trim().toLowerCase();

  const updatedTasks = tasks.map((task) => {
    if (!task.tags?.some((t) => t.toLowerCase() === lower)) return task;
    const filtered = task.tags.filter((t) => t.toLowerCase() !== lower);
    return { ...task, tags: filtered.length > 0 ? filtered : undefined, updatedAt: now };
  });

  const removedTagIds: string[] = [];
  const updatedTags = globalTags.filter((g) => {
    if (g.name.toLowerCase() === lower || g.id === tagIdOrName) {
      removedTagIds.push(g.id);
      return false;
    }
    return true;
  });

  return {
    tasks: updatedTasks,
    globalTags: updatedTags,
    removedTagIds,
    resolvedLowerName: lower,
  };
}

export function applyBulkCompleteTasks(
  tasks: Task[],
  taskIds: string[],
  shouldComplete: boolean,
  now: number,
): Task[] {
  let working = [...tasks];
  for (const rawId of taskIds) {
    const isVirtual = Boolean(parseVirtualTaskId(rawId));
    if (isVirtual) {
      if (shouldComplete) {
        working = toggleTaskWithRecurrence(working, rawId, now) ?? working;
      }
      continue;
    }
    const existing = working.find((t) => t.id === rawId);
    if (!existing || existing.completed === shouldComplete) continue;
    working = toggleTaskWithRecurrence(working, rawId, now) ?? working;
  }
  return working;
}

export function applyBulkMoveToProject(
  tasks: Task[],
  taskIds: string[],
  projectId: string | undefined,
  now: number,
): Task[] {
  const targetIds = new Set<string>();
  for (const rawId of taskIds) {
    const realId = parseVirtualTaskId(rawId)?.sourceTaskId ?? rawId;
    collectDescendantTaskIds(realId, tasks).forEach((descId) => targetIds.add(descId));
  }
  return tasks.map((t) => (targetIds.has(t.id) ? { ...t, projectId, updatedAt: now } : t));
}

export function applyBulkPriorityUpdate(
  tasks: Task[],
  taskIds: string[],
  priority: NonNullable<Task['priority']>,
  now: number,
): Task[] {
  const idSet = new Set(taskIds.map((id) => parseVirtualTaskId(id)?.sourceTaskId ?? id));
  return tasks.map((t) => (idSet.has(t.id) ? { ...t, priority, updatedAt: now } : t));
}

export function applyBulkDeleteTasksWithRemoved(
  tasks: Task[],
  taskIds: string[],
  now: number = Date.now(),
): { tasks: Task[]; removedIds: Set<string> } {
  let working = [...tasks];
  const allRemoved = new Set<string>();
  for (const rootId of taskIds) {
    const scope = parseVirtualTaskId(rootId) ? 'instance' : undefined;
    const res = deleteTaskWithRecurrence(working, rootId, scope, now);
    working = res.tasks;
    res.removedIds.forEach((rid) => allRemoved.add(rid));
  }
  return { tasks: working, removedIds: allRemoved };
}

export function applyBulkDeleteTasks(tasks: Task[], taskIds: string[]): Task[] {
  return applyBulkDeleteTasksWithRemoved(tasks, taskIds, Date.now()).tasks;
}

export function applyArchiveProject(
  projects: Project[],
  tasks: Task[],
  projectId: string,
  shouldCompletePendingTasks: boolean,
  now: number,
): { projects: Project[]; tasks: Task[] } {
  const nextProjects = projects.map((p) =>
    p.id === projectId ? { ...p, status: 'archived' as const, updatedAt: now } : p,
  );
  if (!shouldCompletePendingTasks) {
    return { projects: nextProjects, tasks };
  }
  const projectTaskIds = new Set<string>();
  for (const t of tasks) {
    if (t.projectId === projectId) {
      collectDescendantTaskIds(t.id, tasks).forEach((did) => projectTaskIds.add(did));
    }
  }
  const nextTasks = tasks.map((t) =>
    projectTaskIds.has(t.id) && !t.completed && !t.cancelled
      ? {
          ...t,
          completed: true,
          completedAt: now,
          repeatConfig: undefined,
          updatedAt: now,
        }
      : t,
  );
  return { projects: nextProjects, tasks: nextTasks };
}
