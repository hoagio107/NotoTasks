import type {
  GoogleSyncTaskRecord,
  GoogleTaskMutationPayload,
  GoogleTaskResource,
} from './googleTasksTypes';

const ISO_DATE_PREFIX_REGEX = /^(\d{4})-(\d{2})-(\d{2})/;

export function parseRfc3339Ms(iso: string | undefined, fallbackMs: number): number {
  if (!iso) return fallbackMs;
  const parsed = Date.parse(iso);
  return Number.isFinite(parsed) ? parsed : fallbackMs;
}

export function extractIsoDateParts(
  dueIso: string | undefined,
): { year: number; month: number; day: number } | null {
  if (!dueIso) return null;
  const match = ISO_DATE_PREFIX_REGEX.exec(dueIso.trim());
  if (!match) return null;
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (!Number.isFinite(year) || month < 1 || month > 12 || day < 1 || day > 31) {
    return null;
  }
  return { year, month, day };
}

export function normalizeRemoteDueKey(dueIso: string | undefined): string | null {
  const parts = extractIsoDateParts(dueIso);
  if (!parts) return null;
  const yyyy = String(parts.year).padStart(4, '0');
  const mm = String(parts.month).padStart(2, '0');
  const dd = String(parts.day).padStart(2, '0');
  return `${yyyy}-${mm}-${dd}T00:00:00.000Z`;
}

export function formatLocalDateToGoogleDue(
  scheduledDate?: number,
  dueDate?: number,
): string | null {
  const effectiveTs = scheduledDate ?? dueDate;
  if (effectiveTs === undefined || !Number.isFinite(effectiveTs)) return null;
  const d = new Date(effectiveTs);
  const yyyy = String(d.getFullYear()).padStart(4, '0');
  const mm = String(d.getMonth() + 1).padStart(2, '0');
  const dd = String(d.getDate()).padStart(2, '0');
  return `${yyyy}-${mm}-${dd}T00:00:00.000Z`;
}

export function parseGoogleDueToLocalSchedule(
  dueIso: string | undefined,
  existingLocalTs?: number,
  hasExistingTime?: boolean,
): { scheduledDate?: number; hasTime: boolean } {
  const parts = extractIsoDateParts(dueIso);
  if (!parts) {
    return { scheduledDate: undefined, hasTime: false };
  }

  if (existingLocalTs !== undefined && hasExistingTime) {
    const prev = new Date(existingLocalTs);
    const shiftedWithClock = new Date(
      parts.year,
      parts.month - 1,
      parts.day,
      prev.getHours(),
      prev.getMinutes(),
      prev.getSeconds(),
      prev.getMilliseconds(),
    ).getTime();
    return { scheduledDate: shiftedWithClock, hasTime: true };
  }

  const localMidnightMs = new Date(parts.year, parts.month - 1, parts.day).getTime();
  return { scheduledDate: localMidnightMs, hasTime: false };
}

export function buildGoogleTaskPayloadFromLocal(
  task: GoogleSyncTaskRecord,
): GoogleTaskMutationPayload {
  const cleanTitle = task.title.trim() || '(Untitled)';
  const isDone = Boolean(task.completed);
  return {
    title: cleanTitle,
    notes: task.description ?? '',
    status: isDone ? 'completed' : 'needsAction',
    completed: isDone ? new Date(task.completedAt ?? task.updatedAt).toISOString() : null,
    due: formatLocalDateToGoogleDue(task.scheduledDate, task.dueDate),
  };
}

export function hasSemanticDiffBetweenLocalAndRemote(
  localTask: GoogleSyncTaskRecord,
  remoteTask: GoogleTaskResource,
): boolean {
  const localTitle = localTask.title.trim() || '(Untitled)';
  const remoteTitle = remoteTask.title.trim() || '(Untitled)';
  if (localTitle !== remoteTitle) return true;

  const localNotes = localTask.description ?? '';
  const remoteNotes = remoteTask.notes ?? '';
  if (localNotes !== remoteNotes) return true;

  const isLocalCompleted = Boolean(localTask.completed);
  const isRemoteCompleted = remoteTask.status === 'completed';
  if (isLocalCompleted !== isRemoteCompleted) return true;

  const localDueIso = formatLocalDateToGoogleDue(localTask.scheduledDate, localTask.dueDate);
  const remoteDueIso = normalizeRemoteDueKey(remoteTask.due);
  return localDueIso !== remoteDueIso;
}

export function buildDeterministicGoogleTaskLocalId(listId: string, remoteTaskId: string): string {
  const safeList = listId.replace(/[^A-Za-z0-9-]/g, '_');
  const safeRemote = remoteTaskId.replace(/[^A-Za-z0-9-]/g, '_');
  return `gt:${safeList}:${safeRemote}`;
}

export function buildTaskSemanticFingerprint(
  title: string,
  notes: string | undefined,
  dueKey: string | null,
  isCompleted: boolean,
): string {
  const cleanTitle = title.trim().toLowerCase();
  const cleanNotes = (notes ?? '').trim().toLowerCase();
  return `${cleanTitle}|${cleanNotes}|${dueKey ?? ''}|${isCompleted ? '1' : '0'}`;
}

export function findMatchingUnlinkedLocalTask<TTask extends GoogleSyncTaskRecord>(
  tasksById: Map<string, TTask>,
  remoteTask: GoogleTaskResource,
  targetProjectId: string | undefined,
  isCompleted: boolean,
  adoptedLocalIds: Set<string>,
): TTask | undefined {
  const remoteTitle = (remoteTask.title || '').trim().toLowerCase();
  if (!remoteTitle) return undefined;
  const remoteDueKey = normalizeRemoteDueKey(remoteTask.due);

  const candidates = Array.from(tasksById.values())
    .filter((t) => {
      if (t.googleTaskId || t.isVirtualOccurrence || t.cancelled || adoptedLocalIds.has(t.id)) {
        return false;
      }
      if (t.projectId !== targetProjectId) return false;
      if (t.title.trim().toLowerCase() !== remoteTitle) return false;
      return formatLocalDateToGoogleDue(t.scheduledDate, t.dueDate) === remoteDueKey;
    })
    .sort((a, b) => {
      const aMatchStatus = Number(Boolean(a.completed) === isCompleted);
      const bMatchStatus = Number(Boolean(b.completed) === isCompleted);
      if (aMatchStatus !== bMatchStatus) return bMatchStatus - aMatchStatus;
      return a.createdAt - b.createdAt || a.id.localeCompare(b.id);
    });

  return candidates[0];
}

export function mapRemoteFieldsToLocalTask<TTask extends GoogleSyncTaskRecord>(
  localTask: TTask,
  remoteTask: GoogleTaskResource,
  listId: string,
  targetProjectId: string | undefined,
  remoteUpdatedMs: number,
  nowMs: number,
): TTask {
  const isCompleted = remoteTask.status === 'completed';
  const completedMs = isCompleted
    ? parseRfc3339Ms(remoteTask.completed, localTask.completedAt ?? remoteUpdatedMs)
    : undefined;
  const schedule = parseGoogleDueToLocalSchedule(
    remoteTask.due,
    localTask.scheduledDate ?? localTask.dueDate,
    localTask.hasTime,
  );
  return {
    ...localTask,
    title: remoteTask.title || localTask.title,
    description: remoteTask.notes ?? undefined,
    completed: isCompleted,
    completedAt: completedMs,
    scheduledDate: schedule.scheduledDate,
    dueDate: localTask.dueDate !== undefined ? schedule.scheduledDate : undefined,
    hasTime: schedule.hasTime,
    projectId: targetProjectId,
    updatedAt: Math.max(remoteUpdatedMs, nowMs),
    googleTaskId: remoteTask.id,
    googleTaskListId: listId,
    googleRemoteUpdatedAt: remoteUpdatedMs,
    googleEtag: remoteTask.etag,
  };
}
