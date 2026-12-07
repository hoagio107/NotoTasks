import { useCallback, useState } from 'react';
import { parseVirtualTaskId, useTasksStore, type Task } from '@notoplus/tasks';

export function useBulkTaskSelection(visibleTasks: Task[]) {
  const bulkCompleteTasks = useTasksStore((s) => s.bulkCompleteTasks);
  const bulkMoveTasksToProject = useTasksStore((s) => s.bulkMoveTasksToProject);
  const bulkUpdatePriority = useTasksStore((s) => s.bulkUpdatePriority);
  const bulkDeleteTasks = useTasksStore((s) => s.bulkDeleteTasks);
  const reorderTasksForSubset = useTasksStore((s) => s.reorderTasksForSubset);

  const [isSelectionMode, setIsSelectionMode] = useState(false);
  const [selectedIds, setSelectedIds] = useState<string[]>([]);

  const enterSelectionMode = useCallback((initialTaskId?: string) => {
    setIsSelectionMode(true);
    setSelectedIds(initialTaskId ? [initialTaskId] : []);
  }, []);

  const exitSelectionMode = useCallback(() => {
    setIsSelectionMode(false);
    setSelectedIds([]);
  }, []);

  const toggleSelectTask = useCallback((task: Task) => {
    setSelectedIds((prev) =>
      prev.includes(task.id) ? prev.filter((id) => id !== task.id) : [...prev, task.id],
    );
  }, []);

  const selectAllVisible = useCallback(() => {
    const allIds = visibleTasks.map((t) => t.id);
    setSelectedIds((prev) => (prev.length === allIds.length ? [] : allIds));
  }, [visibleTasks]);

  const handleBulkComplete = useCallback(async () => {
    if (selectedIds.length === 0) return;
    await bulkCompleteTasks(selectedIds, true);
    exitSelectionMode();
  }, [selectedIds, bulkCompleteTasks, exitSelectionMode]);

  const handleBulkMoveProject = useCallback(
    async (projectId: string | undefined) => {
      if (selectedIds.length === 0) return;
      await bulkMoveTasksToProject(selectedIds, projectId);
      exitSelectionMode();
    },
    [selectedIds, bulkMoveTasksToProject, exitSelectionMode],
  );

  const handleBulkPriority = useCallback(
    async (priority: NonNullable<Task['priority']>) => {
      if (selectedIds.length === 0) return;
      const resolvedIds = Array.from(
        new Set(selectedIds.map((id) => parseVirtualTaskId(id)?.sourceTaskId ?? id)),
      );
      await bulkUpdatePriority(resolvedIds, priority);
      exitSelectionMode();
    },
    [selectedIds, bulkUpdatePriority, exitSelectionMode],
  );

  const handleBulkDelete = useCallback(async () => {
    if (selectedIds.length === 0) return;
    await bulkDeleteTasks(selectedIds);
    exitSelectionMode();
  }, [selectedIds, bulkDeleteTasks, exitSelectionMode]);

  const moveTaskRelative = useCallback(
    async (taskId: string, direction: 'up' | 'down') => {
      const nonVirtualIds = visibleTasks
        .filter((t) => !t.isVirtualOccurrence)
        .map((t) => t.id);
      const idx = nonVirtualIds.indexOf(taskId);
      if (idx === -1) return;
      const targetIdx = direction === 'up' ? idx - 1 : idx + 1;
      if (targetIdx < 0 || targetIdx >= nonVirtualIds.length) return;
      const reordered = [...nonVirtualIds];
      const [moved] = reordered.splice(idx, 1);
      reordered.splice(targetIdx, 0, moved);
      await reorderTasksForSubset(reordered);
    },
    [visibleTasks, reorderTasksForSubset],
  );

  return {
    isSelectionMode,
    selectedIds,
    enterSelectionMode,
    exitSelectionMode,
    toggleSelectTask,
    selectAllVisible,
    handleBulkComplete,
    handleBulkMoveProject,
    handleBulkPriority,
    handleBulkDelete,
    moveTaskRelative,
  };
}

export type BulkTaskSelectionController = ReturnType<typeof useBulkTaskSelection>;
