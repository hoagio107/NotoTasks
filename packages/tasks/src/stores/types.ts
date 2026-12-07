import type { NormalizedEntityTombstones } from '@notoplus/core';
import type {
  GlobalTag,
  Project,
  RecurringDeleteScope,
  Reminder,
  RepeatConfig,
  Task,
  TasksData,
} from '../types';
import type { IStorageAdapter } from '../db/IStorageAdapter';
import type { SubtaskBatchOperations } from './storeBatchHelpers';

export type SortOption =
  | 'default'
  | 'name-asc'
  | 'name-desc'
  | 'priority-desc'
  | 'priority-asc'
  | 'time-asc'
  | 'time-desc';

export type ActiveTasksTab =
  | 'timeline'
  | 'calendar'
  | 'matrix'
  | 'board'
  | 'unplanned'
  | 'overdue'
  | 'recurring'
  | 'tags'
  | 'statistics'
  | 'widgets';

export interface AddTaskOptions {
  description?: string;
  completed?: boolean;
  scheduledDate?: number;
  dueDate?: number;
  hasTime?: boolean;
  pinned?: boolean;
  duration?: number;
  reminders?: Reminder[];
  parentId?: string;
  projectId?: string;
  priority?: 'none' | 'low' | 'medium' | 'high' | 'urgent';
  tags?: string[];
  repeatConfig?: RepeatConfig;
  seriesId?: string;
}

export interface TasksState {
  tasks: Task[];
  projects: Project[];
  globalTags: GlobalTag[];
  tombstones: NormalizedEntityTombstones;
  isInitialized: boolean;
  activeTasksTab: ActiveTasksTab;
  selectedTaskId: string | null;
  editingBaseTaskId: string | null;
  searchQuery: string;

  showCompleted: boolean;
  showSubtasksInList: boolean;
  showTagsInList: boolean;
  showProjectsInList: boolean;
  showDescriptionsInList: boolean;
  showLunarCalendar: boolean;
  blinkTrigger: number;
  filterProjectIds: string[];
  filterPriority: string[];
  filterOverdue: boolean;
  filterTags: string[];
  sortBy: SortOption;
  boardActiveProjectId: string | undefined;

  storage: IStorageAdapter | null;
  initStore: (storage: IStorageAdapter) => Promise<void>;
  applyExternalTasksData: (data: TasksData) => Promise<void>;

  loadTasks: () => Promise<void>;
  addTask: (title: string, options?: AddTaskOptions) => Promise<string>;
  addProject: (name: string, colorClass: string, icon?: string) => Promise<Project | null>;
  updateProject: (id: string, metadata: Partial<Project>) => Promise<void>;
  archiveProject: (id: string, shouldCompletePendingTasks?: boolean) => Promise<void>;
  deleteProject: (id: string) => Promise<void>;
  reorderProjects: (projectId: string, targetIndex: number) => Promise<void>;
  reorderTasksForSubset: (taskIdsInOrder: string[]) => Promise<void>;
  toggleTask: (id: string) => Promise<void>;
  updateTaskTitle: (id: string, title: string) => Promise<void>;
  updateTaskMetadata: (id: string, metadata: Partial<Task>) => Promise<void>;
  updateTask: (id: string, metadata: Partial<Task>) => Promise<void>;
  saveTaskWithSubtasks: (
    id: string,
    metadata: Partial<Task>,
    subtaskOps?: SubtaskBatchOperations,
  ) => Promise<void>;
  deleteTask: (id: string, scope?: RecurringDeleteScope) => Promise<void>;
  cancelTask: (id: string) => Promise<void>;
  duplicateTask: (id: string) => Promise<string | null>;
  selectTask: (id: string | null) => void;
  saveAndEmit: () => Promise<void>;

  upsertGlobalTag: (name: string, color?: string) => Promise<GlobalTag | null>;
  updateGlobalTag: (id: string, updates: { name?: string; color?: string }) => Promise<void>;
  removeTagFromAllTasks: (tagIdOrName: string) => Promise<void>;
  renameTagInAllTasks: (oldTag: string, newTag: string) => Promise<void>;

  bulkCompleteTasks: (taskIds: string[], shouldComplete?: boolean) => Promise<void>;
  bulkMoveTasksToProject: (taskIds: string[], projectId: string | undefined) => Promise<void>;
  bulkUpdatePriority: (
    taskIds: string[],
    priority: NonNullable<Task['priority']>,
  ) => Promise<void>;
  bulkDeleteTasks: (taskIds: string[]) => Promise<void>;
  clearTaskFilters: () => void;

  setSearchQuery: (query: string) => void;
  setActiveTasksTab: (tab: ActiveTasksTab) => void;
  setSelectedTaskId: (id: string | null) => void;
  setEditingBaseTaskId: (id: string | null) => void;
  setShowCompleted: (val: boolean) => void;
  setShowSubtasksInList: (val: boolean) => void;
  setShowTagsInList: (val: boolean) => void;
  setShowProjectsInList: (val: boolean) => void;
  setShowDescriptionsInList: (val: boolean) => void;
  isKanbanView: boolean;
  setIsKanbanView: (val: boolean) => void;
  groupByTimeBlock: boolean;
  setGroupByTimeBlock: (val: boolean) => void;
  setShowLunarCalendar: (val: boolean) => void;
  triggerBlink: () => void;
  setFilterProjectIds: (val: string[]) => void;
  setFilterPriority: (val: string[]) => void;
  setFilterOverdue: (val: boolean) => void;
  setFilterTags: (val: string[]) => void;
  setSortBy: (val: SortOption) => void;
  setBoardActiveProjectId: (id: string | undefined) => void;
  autoSpawnMissedTasks: () => Promise<void>;
  splitRecurringTask: (taskId: string) => Promise<string | null>;
}
