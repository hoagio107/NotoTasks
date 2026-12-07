import type { EntityTombstones } from './syncReconciler';

export const GOOGLE_TASKS_OAUTH_SCOPE = 'https://www.googleapis.com/auth/tasks';
export const GOOGLE_TASKS_SCOPE_REQUIRED_ERROR = 'GOOGLE_TASKS_SCOPE_REQUIRED';
export const GOOGLE_TASKS_COMPLETED_LOOKBACK_MS = 30 * 86_400_000;

export interface GoogleTaskListResource {
  id: string;
  title: string;
  updated?: string;
  etag?: string;
}

export interface GoogleTaskResource {
  id: string;
  title: string;
  notes?: string;
  status: 'needsAction' | 'completed';
  due?: string;
  completed?: string;
  deleted?: boolean;
  hidden?: boolean;
  parent?: string;
  position?: string;
  updated?: string;
  etag?: string;
}

export interface GoogleTaskMutationPayload {
  title?: string;
  notes?: string;
  status?: 'needsAction' | 'completed';
  due?: string | null;
  completed?: string | null;
}

export interface GoogleListTasksOptions {
  showCompleted?: boolean;
  showHidden?: boolean;
  showDeleted?: boolean;
  updatedMin?: string;
}

export interface IGoogleTasksApiClient {
  listTaskLists(): Promise<GoogleTaskListResource[]>;
  listTasks(taskListId: string, options?: GoogleListTasksOptions): Promise<GoogleTaskResource[]>;
  insertTask(
    taskListId: string,
    payload: GoogleTaskMutationPayload,
    parentGoogleTaskId?: string,
  ): Promise<GoogleTaskResource>;
  patchTask(
    taskListId: string,
    googleTaskId: string,
    payload: GoogleTaskMutationPayload,
  ): Promise<GoogleTaskResource>;
  moveTask(
    taskListId: string,
    googleTaskId: string,
    parentGoogleTaskId?: string,
  ): Promise<GoogleTaskResource>;
  deleteTask(taskListId: string, googleTaskId: string): Promise<void>;
}

export type GoogleTaskTargetType = 'inbox' | 'project';

export interface GoogleTaskListMapping {
  googleTaskListId: string;
  googleTaskListTitle: string;
  isEnabled: boolean;
  targetType: GoogleTaskTargetType;
  projectId?: string;
  lastSyncedAt?: number;
}

export interface GoogleTaskLinkEntry {
  googleTaskId: string;
  googleTaskListId: string;
  localUpdatedMs: number;
  remoteUpdatedMs: number;
}

export interface GoogleTasksSyncConfig {
  isEnabled: boolean;
  mappings: GoogleTaskListMapping[];
  links: Record<string, GoogleTaskLinkEntry>;
  lastSyncedAt: number | null;
}

export interface GoogleSyncTaskRecord {
  id: string;
  title: string;
  description?: string;
  completed: boolean;
  completedAt?: number;
  cancelled?: boolean;
  createdAt: number;
  updatedAt: number;
  scheduledDate?: number;
  dueDate?: number;
  hasTime?: boolean;
  parentId?: string;
  projectId?: string;
  isVirtualOccurrence?: boolean;
  order?: number;
  googleTaskId?: string;
  googleTaskListId?: string;
  googleRemoteUpdatedAt?: number;
  googleEtag?: string;
}

export interface GoogleTasksSyncInput<TTask extends GoogleSyncTaskRecord = GoogleSyncTaskRecord> {
  tasks: TTask[];
  tombstones?: EntityTombstones;
  config: GoogleTasksSyncConfig;
  apiClient: IGoogleTasksApiClient;
  createLocalTask: (fields: GoogleSyncTaskRecord) => TTask;
  nowMs?: number;
  completedLookbackMs?: number;
  forceFullSync?: boolean;
}

export interface GoogleTasksSyncStats {
  pulledCreated: number;
  pulledUpdated: number;
  pulledDeleted: number;
  pushedCreated: number;
  pushedUpdated: number;
  pushedDeleted: number;
}

export interface GoogleTasksSyncResult<TTask extends GoogleSyncTaskRecord = GoogleSyncTaskRecord> {
  tasks: TTask[];
  tombstones: EntityTombstones;
  links: Record<string, GoogleTaskLinkEntry>;
  mappings: GoogleTaskListMapping[];
  shouldSaveLocal: boolean;
  stats: GoogleTasksSyncStats;
}
