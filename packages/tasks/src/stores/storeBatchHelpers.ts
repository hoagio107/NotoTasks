import { buildDeterministicGoogleTaskLocalId, TOMBSTONE_TTL_MS } from '@notoplus/core';
import type { EntityTombstones, NormalizedEntityTombstones } from '@notoplus/core';
import type { Project, Task } from '../types';
import { buildCreatedTask } from './recurringSeriesQueries';
import { collectDescendantTaskIds } from './recurringSpawn';
import { applyMetadataToTask } from './taskTransitions';

export interface SubtaskBatchAddition {
  tempKey?: string;
  title: string;
  completed?: boolean;
  parentId?: string;
}

export interface SubtaskBatchOperations {
  toDeleteIds?: string[];
  toToggleIds?: string[];
  toUpdateTitles?: Array<{ id: string; title: string }>;
  toAdd?: SubtaskBatchAddition[];
}

export function createEmptyTombstones(): NormalizedEntityTombstones {
  return { tasks: {}, projects: {}, tags: {} };
}

function pruneMap(source: Record<string, number> | undefined, nowMs: number): Record<string, number> {
  if (!source) return {};
  const cutoff = nowMs - TOMBSTONE_TTL_MS;
  const cleaned: Record<string, number> = {};
  for (const [id, ts] of Object.entries(source)) {
    if (typeof ts === 'number' && Number.isFinite(ts) && ts >= cutoff) {
      cleaned[id] = ts;
    }
  }
  return cleaned;
}

export function normalizeTombstones(
  raw: EntityTombstones | undefined,
  nowMs: number,
): NormalizedEntityTombstones {
  return {
    tasks: pruneMap(raw?.tasks, nowMs),
    projects: pruneMap(raw?.projects, nowMs),
    tags: pruneMap(raw?.tags, nowMs),
  };
}

export function recordTombstoneIds(
  current: NormalizedEntityTombstones,
  kind: keyof NormalizedEntityTombstones,
  ids: Iterable<string>,
  nowMs: number,
): NormalizedEntityTombstones {
  let hasChanged = false;
  const nextBucket = { ...current[kind] };
  for (const id of ids) {
    if (!id) continue;
    nextBucket[id] = nowMs;
    hasChanged = true;
  }
  if (!hasChanged) return current;
  return { ...current, [kind]: nextBucket };
}

export function recordDeletedTaskTombstones(
  current: NormalizedEntityTombstones,
  previousTasks: ReadonlyArray<Task>,
  removedIds: Iterable<string>,
  nowMs: number,
): NormalizedEntityTombstones {
  const allIds = new Set<string>();
  for (const id of removedIds) {
    if (id) allIds.add(id);
  }
  if (allIds.size === 0) return current;
  for (const task of previousTasks) {
    if (!allIds.has(task.id)) continue;
    if (task.googleTaskId && task.googleTaskListId) {
      allIds.add(buildDeterministicGoogleTaskLocalId(task.googleTaskListId, task.googleTaskId));
    }
  }
  return recordTombstoneIds(current, 'tasks', allIds, nowMs);
}

export function normalizeProjectsList(projects: Project[], fallbackNow: number): Project[] {
  let didChange = false;
  const normalized = projects.map((project, index) => {
    const createdAt = project.createdAt ?? fallbackNow;
    const updatedAt = project.updatedAt ?? createdAt;
    const order = project.order ?? index;
    if (
      project.createdAt === createdAt &&
      project.updatedAt === updatedAt &&
      project.order === order
    ) {
      return project;
    }
    didChange = true;
    return { ...project, createdAt, updatedAt, order };
  });
  return didChange ? normalized : projects;
}

export function applyMetadataWithProjectCascade(
  tasks: Task[],
  targetId: string,
  metadata: Partial<Task>,
  nowMs: number,
): Task[] {
  const shouldCascadeProject = 'projectId' in metadata;
  const descendants = shouldCascadeProject
    ? collectDescendantTaskIds(targetId, tasks)
    : new Set<string>();

  return tasks.map((t) => {
    if (t.id === targetId) {
      return applyMetadataToTask(t, metadata, nowMs);
    }
    if (shouldCascadeProject && descendants.has(t.id) && t.projectId !== metadata.projectId) {
      return { ...t, projectId: metadata.projectId, updatedAt: nowMs };
    }
    return t;
  });
}

export function deleteProjectWithCascade(
  projects: Project[],
  tasks: Task[],
  tombstones: NormalizedEntityTombstones,
  projectId: string,
  nowMs: number,
): {
  projects: Project[];
  tasks: Task[];
  tombstones: NormalizedEntityTombstones;
  removedTaskIds: Set<string>;
} {
  const removedTaskIds = new Set<string>();
  for (const task of tasks) {
    if (task.projectId === projectId) {
      collectDescendantTaskIds(task.id, tasks).forEach((id) => removedTaskIds.add(id));
    }
  }
  const nextProjects = projects.filter((p) => p.id !== projectId);
  const nextTasks = tasks.filter((t) => !removedTaskIds.has(t.id));
  const withProjTomb = recordTombstoneIds(tombstones, 'projects', [projectId], nowMs);
  const nextTombstones = recordDeletedTaskTombstones(withProjTomb, tasks, removedTaskIds, nowMs);
  return { projects: nextProjects, tasks: nextTasks, tombstones: nextTombstones, removedTaskIds };
}

function applySubtaskAdditions(
  working: Task[],
  rootTaskId: string,
  additions: SubtaskBatchAddition[] | undefined,
  nowMs: number,
): Task[] {
  if (!additions?.length) return working;
  const rootAfterMeta = working.find((t) => t.id === rootTaskId);
  const inheritedProjectId = rootAfterMeta?.projectId;
  const tempKeyToRealId = new Map<string, string>();
  const createdSubtasks: Task[] = [];

  for (const item of additions) {
    const cleanTitle = item.title.trim();
    if (!cleanTitle) continue;
    const resolvedParentId =
      item.parentId && tempKeyToRealId.has(item.parentId)
        ? tempKeyToRealId.get(item.parentId)
        : (item.parentId ?? rootTaskId);
    const created = buildCreatedTask(
      cleanTitle,
      {
        parentId: resolvedParentId,
        projectId: inheritedProjectId,
        completed: Boolean(item.completed),
      },
      nowMs,
    );
    if (item.tempKey) {
      tempKeyToRealId.set(item.tempKey, created.id);
    }
    createdSubtasks.push(created);
  }

  return createdSubtasks.length > 0 ? [...working, ...createdSubtasks] : working;
}

function applySubtaskInlineUpdates(
  working: Task[],
  subtaskOps: SubtaskBatchOperations,
  nowMs: number,
): Task[] {
  let updated = working;
  if (subtaskOps.toUpdateTitles?.length) {
    const titleMap = new Map(subtaskOps.toUpdateTitles.map((u) => [u.id, u.title]));
    updated = updated.map((t) => {
      const nextTitle = titleMap.get(t.id);
      return nextTitle !== undefined && nextTitle !== t.title
        ? { ...t, title: nextTitle, updatedAt: nowMs }
        : t;
    });
  }

  if (subtaskOps.toToggleIds?.length) {
    const toggleSet = new Set(subtaskOps.toToggleIds);
    updated = updated.map((t) => {
      if (!toggleSet.has(t.id)) return t;
      const nextCompleted = !t.completed;
      return {
        ...t,
        completed: nextCompleted,
        completedAt: nextCompleted ? nowMs : undefined,
        updatedAt: nowMs,
      };
    });
  }
  return updated;
}

export function applyTaskBatchSave(
  tasks: Task[],
  tombstones: NormalizedEntityTombstones,
  rootTaskId: string,
  metadata: Partial<Task>,
  subtaskOps: SubtaskBatchOperations | undefined,
  nowMs: number,
): { tasks: Task[]; tombstones: NormalizedEntityTombstones } {
  let working = applyMetadataWithProjectCascade(tasks, rootTaskId, metadata, nowMs);
  let nextTombs = tombstones;

  if (!subtaskOps) {
    return { tasks: working, tombstones: nextTombs };
  }

  if (subtaskOps.toDeleteIds?.length) {
    const removed = new Set<string>();
    for (const delId of subtaskOps.toDeleteIds) {
      collectDescendantTaskIds(delId, working).forEach((did) => removed.add(did));
    }
    const beforeDelete = working;
    working = working.filter((t) => !removed.has(t.id));
    nextTombs = recordDeletedTaskTombstones(nextTombs, beforeDelete, removed, nowMs);
  }

  working = applySubtaskInlineUpdates(working, subtaskOps, nowMs);
  working = applySubtaskAdditions(working, rootTaskId, subtaskOps.toAdd, nowMs);
  return { tasks: working, tombstones: nextTombs };
}
