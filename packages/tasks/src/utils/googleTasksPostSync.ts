import {
  buildGoogleTaskPayloadFromLocal,
  deduplicateTasksCollection,
  parseRfc3339Ms,
  type EntityTombstones,
  type GoogleTaskLinkEntry,
  type GoogleTaskListMapping,
  type GoogleTaskListResource,
  type IGoogleTasksApiClient,
  type NormalizedEntityTombstones,
} from '@notoplus/core';
import type { Project, Task } from '../types';

export function mergeGoogleListsWithProjects(
  lists: GoogleTaskListResource[],
  existing: GoogleTaskListMapping[],
  projects: ReadonlyArray<Project>,
): GoogleTaskListMapping[] {
  const byId = new Map(existing.map((m) => [m.googleTaskListId, m]));
  const projectByListId = new Map<string, Project>();
  for (const project of projects) {
    if (project.status !== 'archived' && project.googleTaskListId) {
      projectByListId.set(project.googleTaskListId, project);
    }
  }

  return lists.map((list) => {
    const linkedProject = projectByListId.get(list.id);
    const prev = byId.get(list.id);
    if (prev) {
      if (!prev.isEnabled && prev.targetType === 'inbox' && linkedProject) {
        return {
          ...prev,
          googleTaskListTitle: list.title,
          targetType: 'project',
          projectId: linkedProject.id,
        };
      }
      return { ...prev, googleTaskListTitle: list.title };
    }
    if (linkedProject) {
      return {
        googleTaskListId: list.id,
        googleTaskListTitle: list.title,
        isEnabled: false,
        targetType: 'project',
        projectId: linkedProject.id,
      };
    }
    return {
      googleTaskListId: list.id,
      googleTaskListTitle: list.title,
      isEnabled: false,
      targetType: 'inbox',
    };
  });
}

export async function resolveAndAssignEnrichedProjects(params: {
  tasks: Task[];
  enrichedIds: ReadonlySet<string>;
  pendingNewProjectByTaskId: ReadonlyMap<string, string>;
  getProjects: () => ReadonlyArray<Project>;
  createProject: (name: string) => Promise<Project | null>;
}): Promise<Task[]> {
  const { tasks, enrichedIds, pendingNewProjectByTaskId, getProjects, createProject } = params;
  if (enrichedIds.size === 0) return tasks;

  const projectIdByLowerName = new Map<string, string>();
  for (const projName of new Set(pendingNewProjectByTaskId.values())) {
    const key = projName.trim().toLowerCase();
    const existing = getProjects().find(
      (p) => p.status !== 'archived' && p.name.trim().toLowerCase() === key,
    );
    if (existing) {
      projectIdByLowerName.set(key, existing.id);
      continue;
    }
    const created = await createProject(projName);
    if (created) projectIdByLowerName.set(key, created.id);
  }

  return tasks.map((t) => {
    if (!enrichedIds.has(t.id)) return t;
    const pendingName = pendingNewProjectByTaskId.get(t.id);
    const resolvedId = pendingName
      ? projectIdByLowerName.get(pendingName.trim().toLowerCase())
      : undefined;
    return resolvedId ? { ...t, projectId: resolvedId } : t;
  });
}

export async function patchEnrichedGoogleTasksImmediately(params: {
  tasks: Task[];
  enrichedIds: ReadonlySet<string>;
  links: Record<string, GoogleTaskLinkEntry>;
  apiClient: IGoogleTasksApiClient;
  nowMs?: number;
}): Promise<{ tasks: Task[]; links: Record<string, GoogleTaskLinkEntry> }> {
  if (params.enrichedIds.size === 0) {
    return { tasks: params.tasks, links: params.links };
  }
  const nowMs = params.nowMs ?? Date.now();
  const nextLinks: Record<string, GoogleTaskLinkEntry> = { ...params.links };
  const nextTasks: Task[] = [];

  for (const task of params.tasks) {
    if (!params.enrichedIds.has(task.id) || !task.googleTaskId || !task.googleTaskListId) {
      nextTasks.push(task);
      continue;
    }
    try {
      const patched = await params.apiClient.patchTask(
        task.googleTaskListId,
        task.googleTaskId,
        buildGoogleTaskPayloadFromLocal(task),
      );
      const patchedMs = parseRfc3339Ms(patched.updated, nowMs);
      const updatedTask: Task = {
        ...task,
        googleRemoteUpdatedAt: patchedMs,
        googleEtag: patched.etag,
      };
      nextTasks.push(updatedTask);
      nextLinks[task.id] = {
        googleTaskId: task.googleTaskId,
        googleTaskListId: task.googleTaskListId,
        localUpdatedMs: updatedTask.updatedAt,
        remoteUpdatedMs: patchedMs,
      };
    } catch (err) {
      console.warn('[googleTasksPostSync] Failed immediate enrich patch:', err);
      nextTasks.push({
        ...task,
        updatedAt: Math.max(task.updatedAt, (nextLinks[task.id]?.localUpdatedMs ?? 0) + 1000),
      });
    }
  }

  return { tasks: nextTasks, links: nextLinks };
}

function mergeTombstoneBuckets(
  a: Record<string, number> | undefined,
  b: Record<string, number> | undefined,
): Record<string, number> {
  const merged: Record<string, number> = { ...(a ?? {}) };
  for (const [id, ts] of Object.entries(b ?? {})) {
    if (typeof ts === 'number' && Number.isFinite(ts)) {
      merged[id] = Math.max(merged[id] ?? 0, ts);
    }
  }
  return merged;
}

function resolveSyncedEntryWithConcurrentEdit(
  synced: Task,
  latest: Task | undefined,
  snap: Task | undefined,
): Task {
  if (!latest) return synced;
  const wasEditedLocally = !snap || latest.updatedAt > snap.updatedAt;
  if (!wasEditedLocally || latest.updatedAt < synced.updatedAt) return synced;
  return {
    ...latest,
    googleTaskId: latest.googleTaskId ?? synced.googleTaskId,
    googleTaskListId: latest.googleTaskListId ?? synced.googleTaskListId,
    googleRemoteUpdatedAt: latest.googleRemoteUpdatedAt ?? synced.googleRemoteUpdatedAt,
    googleEtag: latest.googleEtag ?? synced.googleEtag,
  };
}

export function mergeGoogleSyncWithLatestLocal(params: {
  snapshotTasks: ReadonlyArray<Task>;
  latestTasks: ReadonlyArray<Task>;
  latestTombstones: NormalizedEntityTombstones;
  syncedTasks: ReadonlyArray<Task>;
  syncedTombstones: EntityTombstones;
  nowMs?: number;
}): { tasks: Task[]; tombstones: NormalizedEntityTombstones } {
  const nowMs = params.nowMs ?? Date.now();
  const snapshotById = new Map(params.snapshotTasks.map((t) => [t.id, t]));
  const latestById = new Map(params.latestTasks.map((t) => [t.id, t]));
  const mergedTaskTombs = mergeTombstoneBuckets(
    params.latestTombstones.tasks,
    params.syncedTombstones.tasks,
  );

  const combinedById = new Map<string, Task>();
  for (const synced of params.syncedTasks) {
    const tombTs = mergedTaskTombs[synced.id];
    if (tombTs !== undefined && tombTs >= synced.updatedAt) continue;
    combinedById.set(
      synced.id,
      resolveSyncedEntryWithConcurrentEdit(
        synced,
        latestById.get(synced.id),
        snapshotById.get(synced.id),
      ),
    );
  }

  for (const latest of params.latestTasks) {
    if (combinedById.has(latest.id) || snapshotById.has(latest.id)) continue;
    const tombTs = mergedTaskTombs[latest.id];
    if (tombTs !== undefined && tombTs >= latest.updatedAt) continue;
    combinedById.set(latest.id, latest);
  }

  const deduped = deduplicateTasksCollection(
    Array.from(combinedById.values()),
    mergedTaskTombs,
    nowMs,
  );
  return {
    tasks: deduped.tasks,
    tombstones: {
      tasks: deduped.tombstones,
      projects: mergeTombstoneBuckets(
        params.latestTombstones.projects,
        params.syncedTombstones.projects,
      ),
      tags: mergeTombstoneBuckets(params.latestTombstones.tags, params.syncedTombstones.tags),
    },
  };
}
