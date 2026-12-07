import { useCallback, useState } from 'react';
import {
  parseVirtualTaskId,
  useTasksStore,
  type AddTaskOptions,
  type Task,
} from '@notoplus/tasks';
import type { TaskContextAction } from '@/components/tasks/MobileTaskContextMenu';

export type QuickContextPicker = 'none' | 'project' | 'tags';

export interface TaskScreenActionCallbacks {
  onStartMultiSelect?: (taskId: string) => void;
  onMoveTaskOrder?: (taskId: string, direction: 'up' | 'down') => void;
}

export function useTaskScreenActions(callbacks?: TaskScreenActionCallbacks) {
  const addTask = useTasksStore((s) => s.addTask);
  const toggleTask = useTasksStore((s) => s.toggleTask);
  const updateTaskMetadata = useTasksStore((s) => s.updateTaskMetadata);

  const [editingTaskId, setEditingTaskId] = useState<string | null>(null);
  const [isEditModalVisible, setIsEditModalVisible] = useState(false);
  const [initialDueDate, setInitialDueDate] = useState<number | undefined>(undefined);
  const [defaultProjectId, setDefaultProjectId] = useState<string | undefined>(undefined);
  const [defaultPriority, setDefaultPriority] = useState<Task['priority']>(undefined);
  const [contextTask, setContextTask] = useState<Task | null>(null);
  const [isContextMenuVisible, setIsContextMenuVisible] = useState(false);
  const [quickPicker, setQuickPicker] = useState<QuickContextPicker>('none');

  const openCreateModal = useCallback(
    (
      dueDate?: number,
      preset?: { projectId?: string; priority?: Task['priority'] },
    ) => {
      setEditingTaskId(null);
      setInitialDueDate(dueDate);
      setDefaultProjectId(preset?.projectId);
      setDefaultPriority(preset?.priority);
      setIsEditModalVisible(true);
    },
    [],
  );

  const openEditModal = useCallback((taskId: string) => {
    const resolvedId = parseVirtualTaskId(taskId)?.sourceTaskId ?? taskId;
    setEditingTaskId(resolvedId);
    setInitialDueDate(undefined);
    setDefaultProjectId(undefined);
    setDefaultPriority(undefined);
    setIsEditModalVisible(true);
  }, []);

  const closeEditModal = useCallback(() => {
    setIsEditModalVisible(false);
    setEditingTaskId(null);
  }, []);

  const handleSaveTask = useCallback(
    async (title: string, taskData?: AddTaskOptions): Promise<string | undefined> => {
      const trimmed = title.trim();
      if (!trimmed) return undefined;
      return addTask(trimmed, taskData);
    },
    [addTask],
  );

  const handleToggleTask = useCallback(
    (task: Task) => {
      void toggleTask(task.id);
    },
    [toggleTask],
  );

  const openContextMenu = useCallback((task: Task) => {
    setContextTask(task);
    setIsContextMenuVisible(true);
  }, []);

  const closeContextMenu = useCallback(() => {
    setIsContextMenuVisible(false);
  }, []);

  const handleContextAction = useCallback(
    (action: TaskContextAction) => {
      if (!contextTask) return;
      if (action === 'edit') {
        openEditModal(contextTask.id);
      } else if (action === 'select') {
        callbacks?.onStartMultiSelect?.(contextTask.id);
      } else if (action === 'moveUp') {
        callbacks?.onMoveTaskOrder?.(contextTask.id, 'up');
      } else if (action === 'moveDown') {
        callbacks?.onMoveTaskOrder?.(contextTask.id, 'down');
      } else {
        setQuickPicker(action);
      }
    },
    [contextTask, openEditModal, callbacks],
  );

  const closeQuickPicker = useCallback(() => {
    setQuickPicker('none');
  }, []);

  const updateContextProject = useCallback(
    (projectId: string | undefined) => {
      if (contextTask) {
        const resolvedId = parseVirtualTaskId(contextTask.id)?.sourceTaskId ?? contextTask.id;
        void updateTaskMetadata(resolvedId, { projectId });
      }
    },
    [contextTask, updateTaskMetadata],
  );

  const updateContextTags = useCallback(
    (tags: string[]) => {
      if (contextTask) {
        const resolvedId = parseVirtualTaskId(contextTask.id)?.sourceTaskId ?? contextTask.id;
        void updateTaskMetadata(resolvedId, { tags });
      }
    },
    [contextTask, updateTaskMetadata],
  );

  return {
    editingTaskId,
    isEditModalVisible,
    initialDueDate,
    defaultProjectId,
    defaultPriority,
    contextTask,
    isContextMenuVisible,
    quickPicker,
    canMoveOrder: Boolean(callbacks?.onMoveTaskOrder && !contextTask?.isVirtualOccurrence),
    openCreateModal,
    openEditModal,
    closeEditModal,
    handleSaveTask,
    handleToggleTask,
    openContextMenu,
    closeContextMenu,
    handleContextAction,
    closeQuickPicker,
    updateContextProject,
    updateContextTags,
  };
}

export type TaskScreenActions = ReturnType<typeof useTaskScreenActions>;
