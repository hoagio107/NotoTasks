import { useCallback, useEffect, useRef, useState } from 'react';
import { generateId } from '@notoplus/core';
import {
  DEFAULT_REMINDER_MORNING_MINUTES,
  computeReminderTimestamp,
  hasExplicitTime,
  normalizeSignedReminderOffset,
  useTasksStore,
  type AddTaskOptions,
  type Reminder,
  type RepeatConfig,
  type Task,
} from '@notoplus/tasks';

export interface StagedSubtaskItem {
  id: string;
  title: string;
  completed: boolean;
  parentId?: string;
  isExisting: boolean;
  initialCompleted?: boolean;
  initialTitle?: string;
}

export type DraftSubtaskItem = StagedSubtaskItem;

export interface TaskFormDraft {
  title: string;
  description: string;
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  duration?: number;
  reminders: Reminder[];
  repeatConfig?: RepeatConfig;
  priority: NonNullable<Task['priority']>;
  projectId?: string;
  tags: string[];
}

export interface TaskEditFormConfig {
  isVisible: boolean;
  taskId: string | null;
  initialDueDate?: number;
  defaultProjectId?: string;
  defaultPriority?: Task['priority'];
  isBaseSeriesEdit?: boolean;
  onClose: () => void;
  onSave?: (title: string, options?: AddTaskOptions) => Promise<string | undefined | void> | void;
}

function createInitialDraft(
  task: Task | undefined,
  initialDueDate?: number,
  defaultProjectId?: string,
  defaultPriority?: Task['priority'],
): TaskFormDraft {
  if (!task) {
    return {
      title: '',
      description: '',
      scheduledDate: initialDueDate,
      dueDate: initialDueDate,
      hasTime: initialDueDate !== undefined ? hasExplicitTime(initialDueDate) : false,
      duration: undefined,
      reminders: [],
      repeatConfig: undefined,
      priority: defaultPriority ?? 'none',
      projectId: defaultProjectId,
      tags: [],
    };
  }
  return {
    title: task.title,
    description: task.description ?? '',
    scheduledDate: task.scheduledDate,
    dueDate: task.dueDate,
    hasTime: task.hasTime ?? hasExplicitTime(task.dueDate ?? task.scheduledDate),
    duration: task.duration,
    reminders: task.reminders ?? [],
    repeatConfig: task.repeatConfig,
    priority: task.priority ?? 'none',
    projectId: task.projectId,
    tags: task.tags ?? [],
  };
}

function loadInitialSubtasks(rootTaskId: string | null, allTasks: Task[]): StagedSubtaskItem[] {
  if (!rootTaskId) return [];
  const level1 = allTasks
    .filter((t) => t.parentId === rootTaskId && !t.cancelled)
    .sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
  const level1Ids = new Set(level1.map((t) => t.id));
  const level2 = allTasks
    .filter((t) => t.parentId && level1Ids.has(t.parentId) && !t.cancelled)
    .sort((a, b) => (a.order ?? 0) - (b.order ?? 0));

  return [...level1, ...level2].map((item) => ({
    id: item.id,
    title: item.title,
    completed: item.completed,
    parentId: item.parentId === rootTaskId ? undefined : item.parentId,
    isExisting: true,
    initialCompleted: item.completed,
    initialTitle: item.title,
  }));
}

function buildSubtaskOps(
  rootTaskId: string,
  initialExistingIds: Set<string>,
  staged: StagedSubtaskItem[],
) {
  const remainingExistingIds = new Set(staged.filter((s) => s.isExisting).map((s) => s.id));
  const toDeleteIds = Array.from(initialExistingIds).filter((id) => !remainingExistingIds.has(id));
  const toToggleIds = staged
    .filter((s) => s.isExisting && s.completed !== s.initialCompleted)
    .map((s) => s.id);
  const toUpdateTitles = staged
    .filter((s) => s.isExisting && s.title !== s.initialTitle)
    .map((s) => ({ id: s.id, title: s.title }));

  const newRootItems = staged.filter((s) => !s.isExisting && !s.parentId);
  const newNestedItems = staged.filter((s) => !s.isExisting && Boolean(s.parentId));
  const toAdd = [
    ...newRootItems.map((s) => ({
      tempKey: s.id,
      title: s.title,
      completed: s.completed,
      parentId: rootTaskId,
    })),
    ...newNestedItems.map((s) => ({
      tempKey: s.id,
      title: s.title,
      completed: s.completed,
      parentId: s.parentId ?? rootTaskId,
    })),
  ];

  return { toDeleteIds, toToggleIds, toUpdateTitles, toAdd };
}

function recomputeRelativeReminders(
  reminders: Reminder[],
  dueDate?: number,
  hasTime?: boolean,
  prevHasTime?: boolean,
): Reminder[] {
  return reminders.map((r) => {
    if (r.reminderMode !== 'relative') return r;
    let offset = normalizeSignedReminderOffset(r, dueDate);
    if (prevHasTime !== undefined && prevHasTime !== hasTime) {
      if (hasTime && offset === DEFAULT_REMINDER_MORNING_MINUTES) {
        offset = 0;
      } else if (!hasTime && offset === 0) {
        offset = DEFAULT_REMINDER_MORNING_MINUTES;
      }
    }
    return { ...r, offsetMinutes: offset, time: computeReminderTimestamp(dueDate, offset, hasTime) };
  });
}

function buildTaskSavePayload(draft: TaskFormDraft, shouldStripRepeat: boolean): AddTaskOptions {
  const anchor = draft.dueDate ?? draft.scheduledDate;
  const resolvedHasTime = Boolean(anchor && draft.hasTime);
  return {
    description: draft.description.trim() || undefined,
    scheduledDate: draft.scheduledDate,
    dueDate: draft.dueDate,
    hasTime: resolvedHasTime,
    duration: draft.duration,
    reminders: recomputeRelativeReminders(draft.reminders, anchor, resolvedHasTime),
    repeatConfig: shouldStripRepeat ? undefined : draft.repeatConfig,
    priority: draft.priority,
    projectId: draft.projectId,
    tags: draft.tags,
  };
}

export function useTaskEditForm(cfg: TaskEditFormConfig) {
  const {
    isVisible, taskId, initialDueDate, defaultProjectId, defaultPriority,
    isBaseSeriesEdit = false, onClose, onSave,
  } = cfg;

  const tasks = useTasksStore((s) => s.tasks);
  const addTask = useTasksStore((s) => s.addTask);
  const saveTaskWithSubtasks = useTasksStore((s) => s.saveTaskWithSubtasks);
  const toggleTask = useTasksStore((s) => s.toggleTask);
  const splitRecurringTask = useTasksStore((s) => s.splitRecurringTask);

  const task = taskId ? tasks.find((t) => t.id === taskId) : undefined;
  const resolvedKey = task?.id ?? taskId ?? '__new__';

  const [draft, setDraft] = useState<TaskFormDraft>(() =>
    createInitialDraft(task, initialDueDate, defaultProjectId, defaultPriority),
  );
  const [stagedSubtasks, setStagedSubtasks] = useState<StagedSubtaskItem[]>([]);
  const [isRepeatConfirmVisible, setIsRepeatConfirmVisible] = useState(false);

  const initializedKeyRef = useRef<string | null>(null);
  const initialExistingIdsRef = useRef<Set<string>>(new Set());

  useEffect(() => {
    if (!isVisible) {
      initializedKeyRef.current = null;
      return;
    }
    if (initializedKeyRef.current === resolvedKey) {
      return;
    }
    initializedKeyRef.current = resolvedKey;
    const storeTasks = useTasksStore.getState().tasks;
    const currentTask = taskId ? storeTasks.find((t) => t.id === taskId) : undefined;
    const initialSubs = loadInitialSubtasks(taskId, storeTasks);
    initialExistingIdsRef.current = new Set(initialSubs.map((s) => s.id));
    setDraft(createInitialDraft(currentTask, initialDueDate, defaultProjectId, defaultPriority));
    setStagedSubtasks(initialSubs);
    setIsRepeatConfirmVisible(false);
  }, [isVisible, resolvedKey, taskId, initialDueDate, defaultProjectId, defaultPriority]);

  const updateDraft = useCallback((patch: Partial<TaskFormDraft>) => {
    setDraft((prev) => {
      const next = { ...prev, ...patch };
      if ('dueDate' in patch || 'scheduledDate' in patch || 'hasTime' in patch) {
        const anchor = next.dueDate ?? next.scheduledDate;
        if (!anchor) next.hasTime = false;
        next.reminders = recomputeRelativeReminders(
          next.reminders,
          anchor,
          next.hasTime,
          prev.hasTime,
        );
      }
      return next;
    });
  }, []);

  const commitSaveToTarget = useCallback(
    async (targetTaskId: string | null, shouldStripRepeat: boolean) => {
      const trimmedTitle = draft.title.trim();
      if (!trimmedTitle) return;
      const payload = buildTaskSavePayload(draft, shouldStripRepeat);

      if (targetTaskId) {
        const isSameTarget = targetTaskId === taskId;
        const baseIds = isSameTarget ? initialExistingIdsRef.current : new Set<string>();
        const normalizedSubs = isSameTarget
          ? stagedSubtasks
          : stagedSubtasks.map((s) => ({ ...s, isExisting: false }));
        const ops = buildSubtaskOps(targetTaskId, baseIds, normalizedSubs);
        await saveTaskWithSubtasks(targetTaskId, { title: trimmedTitle, ...payload }, ops);
      } else {
        const createdId = onSave
          ? await onSave(trimmedTitle, payload)
          : await addTask(trimmedTitle, payload);
        if (typeof createdId === 'string' && stagedSubtasks.length > 0) {
          const ops = buildSubtaskOps(createdId, new Set<string>(), stagedSubtasks);
          await saveTaskWithSubtasks(createdId, {}, ops);
        }
      }
      onClose();
    },
    [draft, stagedSubtasks, taskId, saveTaskWithSubtasks, onSave, addTask, onClose],
  );

  const handleSave = useCallback(async () => {
    if (!draft.title.trim()) return;
    if (taskId && task?.repeatConfig && !isBaseSeriesEdit) {
      setIsRepeatConfirmVisible(true);
      return;
    }
    await commitSaveToTarget(taskId, false);
  }, [draft.title, taskId, task?.repeatConfig, isBaseSeriesEdit, commitSaveToTarget]);

  const handleConfirmInstanceOnly = useCallback(async () => {
    setIsRepeatConfirmVisible(false);
    if (!taskId) return;
    const standaloneId = await splitRecurringTask(taskId);
    await commitSaveToTarget(standaloneId ?? taskId, true);
  }, [taskId, splitRecurringTask, commitSaveToTarget]);

  const handleConfirmAllFuture = useCallback(async () => {
    setIsRepeatConfirmVisible(false);
    await commitSaveToTarget(taskId, false);
  }, [taskId, commitSaveToTarget]);

  const addDraftSubtask = useCallback((title: string, parentId?: string) => {
    setStagedSubtasks((prev) => [
      ...prev,
      { id: generateId(), title, completed: false, parentId, isExisting: false },
    ]);
  }, []);

  const toggleDraftSubtask = useCallback((id: string) => {
    setStagedSubtasks((prev) =>
      prev.map((s) => (s.id === id ? { ...s, completed: !s.completed } : s)),
    );
  }, []);

  const deleteDraftSubtask = useCallback((id: string) => {
    setStagedSubtasks((prev) => prev.filter((s) => s.id !== id && s.parentId !== id));
  }, []);

  const clearDraftSubtasks = useCallback(() => {
    setStagedSubtasks([]);
  }, []);

  return {
    task, draft, updateDraft,
    draftSubtasks: stagedSubtasks, addDraftSubtask, toggleDraftSubtask, deleteDraftSubtask, clearDraftSubtasks,
    isRepeatConfirmVisible, setIsRepeatConfirmVisible,
    handleSave, handleConfirmInstanceOnly, handleConfirmAllFuture,
    handleToggleCompleted: () => { if (taskId) void toggleTask(taskId); },
  };
}
