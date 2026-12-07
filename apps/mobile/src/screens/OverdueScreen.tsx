import React, { useMemo } from 'react';
import { isTaskOverdue, useTasksStore } from '@notoplus/tasks';
import { EmptyState, Screen } from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { MobileBulkActionBar } from '@/components/tasks/MobileBulkActionBar';
import { MobileTaskToolbar } from '@/components/tasks/MobileTaskToolbar';
import { TaskScreenModals } from '@/components/tasks/TaskScreenModals';
import {
  VirtualizedTaskSections,
  type TaskListSectionDescriptor,
} from '@/components/tasks/TimeBlockSection';
import { useDayAnchorStore } from '@/hooks/useAppLifecycle';
import { useBulkTaskSelection } from '@/hooks/useBulkTaskSelection';
import { useSubtasksByParentId, useTaskFilterSort } from '@/hooks/useTaskFilterSort';
import { useTaskScreenActions } from '@/hooks/useTaskScreenActions';
import { useAppStrings } from '@/i18n';

export interface OverdueScreenProps {
  onBack?: () => void;
}

export const OverdueScreen: React.FC<OverdueScreenProps> = ({ onBack }) => {
  const t = useAppStrings();
  const tasks = useTasksStore((s) => s.tasks);
  const todayStart = useDayAnchorStore((s) => s.todayStartMs);
  const subtasksByParentId = useSubtasksByParentId(tasks);

  const overdueSource = useMemo(() => {
    const now = Math.max(Date.now(), todayStart);
    return tasks.filter((item) => !item.cancelled && !item.parentId && isTaskOverdue(item, now));
  }, [tasks, todayStart]);

  const { filteredTasks } = useTaskFilterSort(overdueSource, {
    scope: 'overdue',
    showCompleted: false,
  });
  const sections: TaskListSectionDescriptor[] = useMemo(
    () => [
      {
        id: 'overdue',
        title: t.today.overdueSection(filteredTasks.length),
        dotTone: 'destructive',
        titleTone: 'destructive',
        tasks: filteredTasks,
        isOverdue: true,
        showDateLabel: true,
      },
    ],
    [filteredTasks, t.today],
  );

  const bulk = useBulkTaskSelection(filteredTasks);
  const actions = useTaskScreenActions({
    onStartMultiSelect: bulk.enterSelectionMode,
    onMoveTaskOrder: (id, dir) => void bulk.moveTaskRelative(id, dir),
  });

  return (
    <Screen>
      <WorkspaceSubHeader
        title={t.overdueScreen.title}
        subtitle={t.overdueScreen.subtitle(overdueSource.length)}
        onBack={onBack}
        rightNode={
          <MobileTaskToolbar
            scope="overdue"
            hideOverdueFilter
            onEnterSelectMode={() => bulk.enterSelectionMode()}
            showTimeBlockOption={false}
            showLunarOption={false}
          />
        }
      />

      {filteredTasks.length === 0 ? (
        <EmptyState
          icon="check-circle"
          title={t.overdueScreen.emptyTitle}
          subtitle={t.overdueScreen.emptySubtitle}
        />
      ) : (
        <VirtualizedTaskSections
          sections={sections}
          subtasksByParentId={subtasksByParentId}
          isSelectionMode={bulk.isSelectionMode}
          selectedIds={bulk.selectedIds}
          onToggleSelectTask={bulk.toggleSelectTask}
          onPressTask={(item) => actions.openEditModal(item.id)}
          onToggleTask={actions.handleToggleTask}
          onLongPressTask={actions.openContextMenu}
        />
      )}

      <MobileBulkActionBar controller={bulk} />
      <TaskScreenModals actions={actions} />
    </Screen>
  );
};
