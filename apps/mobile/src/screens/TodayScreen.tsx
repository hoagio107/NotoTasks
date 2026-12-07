import React, { useMemo } from 'react';
import { endOfDay, startOfDay, useTasksStore } from '@notoplus/tasks';
import { AppSpinner, AppText, EmptyState, QuickActionDock, Screen, Stack } from '@/components/ui';
import { MobileBulkActionBar } from '@/components/tasks/MobileBulkActionBar';
import { TaskScreenModals } from '@/components/tasks/TaskScreenModals';
import {
  VirtualizedTaskSections,
  type TaskListSectionDescriptor,
} from '@/components/tasks/TimeBlockSection';
import { TodayScreenHeader, partitionTodayTasks } from '@/components/tasks/TodayScreenHeader';
import { groupTasksByTimeBlock } from '@/constants/tasks';
import { useDayAnchorStore } from '@/hooks/useAppLifecycle';
import { useBulkTaskSelection } from '@/hooks/useBulkTaskSelection';
import { useSubtasksByParentId, useTaskFilterSort } from '@/hooks/useTaskFilterSort';
import { useTaskScreenActions } from '@/hooks/useTaskScreenActions';
import { useVoiceCaptureStore } from '@/hooks/useVoiceTaskCapture';
import { useAppStrings } from '@/i18n';

export const TodayScreen: React.FC = () => {
  const t = useAppStrings();
  const tasks = useTasksStore((s) => s.tasks);
  const isInitialized = useTasksStore((s) => s.isInitialized);
  const showLunarCalendar = useTasksStore((s) => s.showLunarCalendar);
  const groupByTimeBlock = useTasksStore((s) => s.groupByTimeBlock);
  const todayStart = useDayAnchorStore((s) => s.todayStartMs);
  const openVoiceCapture = useVoiceCaptureStore((s) => s.openVoiceCapture);

  const todayDate = useMemo(() => new Date(todayStart), [todayStart]);
  const todayEnd = endOfDay(todayStart);
  const subtasksByParentId = useSubtasksByParentId(tasks);

  const { filteredTasks, showCompleted } = useTaskFilterSort(tasks, {
    scope: 'today',
    showCompleted: true,
  });
  const { overdueTasks, todayTasks, completedToday } = useMemo(
    () => partitionTodayTasks(filteredTasks, todayStart, todayEnd, Date.now()),
    [filteredTasks, todayStart, todayEnd],
  );
  const visibleCompleted = useMemo(
    () => (showCompleted ? completedToday : []),
    [showCompleted, completedToday],
  );
  const allVisible = useMemo(
    () => [...overdueTasks, ...todayTasks, ...visibleCompleted],
    [overdueTasks, todayTasks, visibleCompleted],
  );

  const timeBlocks = useMemo(() => groupTasksByTimeBlock(todayTasks), [todayTasks]);
  const sections: TaskListSectionDescriptor[] = useMemo(() => {
    const middleSections: TaskListSectionDescriptor[] = groupByTimeBlock
      ? timeBlocks.map((b) => ({
          id: `tb:${b.id}`,
          title: b.title,
          timeStr: b.timeStr,
          dotTone: b.tone,
          tasks: b.tasks,
        }))
      : [{ id: 'today', title: t.today.title, dotTone: 'info', tasks: todayTasks }];

    return [
      {
        id: 'overdue',
        title: t.today.overdueSection(overdueTasks.length),
        dotTone: 'destructive',
        titleTone: 'destructive',
        tasks: overdueTasks,
        isOverdue: true,
        showDateLabel: true,
      },
      ...middleSections,
      {
        id: 'completed',
        title: t.today.completedSection(visibleCompleted.length),
        dotTone: 'success',
        titleTone: 'muted',
        tasks: visibleCompleted,
        defaultCollapsed: true,
      },
    ];
  }, [groupByTimeBlock, timeBlocks, todayTasks, overdueTasks, visibleCompleted, t.today]);

  const bulk = useBulkTaskSelection(allVisible);
  const actions = useTaskScreenActions({
    onStartMultiSelect: bulk.enterSelectionMode,
    onMoveTaskOrder: (id, dir) => void bulk.moveTaskRelative(id, dir),
  });

  if (!isInitialized) {
    return (
      <Screen>
        <Stack isFlex className="items-center justify-center gap-2">
          <AppSpinner size="large" />
          <AppText variant="caption" tone="muted">{t.common.loading}</AppText>
        </Stack>
      </Screen>
    );
  }

  return (
    <Screen>
      <TodayScreenHeader
        todayDate={todayDate}
        showLunar={showLunarCalendar}
        onEnterSelectMode={() => bulk.enterSelectionMode()}
      />

      {allVisible.length === 0 ? (
        <EmptyState icon="check-circle" title={t.today.emptyTitle} subtitle={t.today.emptySubtitle} />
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
      {!bulk.isSelectionMode ? (
        <QuickActionDock
          addAccessibilityLabel={t.today.addTaskA11y}
          onAddPress={() => actions.openCreateModal(startOfDay(todayStart))}
          voiceAccessibilityLabel={t.voice.micA11y}
          onVoicePress={() => openVoiceCapture()}
        />
      ) : null}
      <TaskScreenModals actions={actions} />
    </Screen>
  );
};
