import React, { useMemo, useState } from 'react';
import {
  addDays,
  collectTaskDateKeysInRange,
  endOfDay,
  isTaskSpanningDate,
  projectRecurringTasksForDateRange,
  startOfDayDate,
  useTasksStore,
  type Task,
} from '@notoplus/tasks';
import { AppLogo, AppSpinner, AppText, EmptyState, QuickActionDock, Screen, Stack } from '@/components/ui';
import { CalendarScreenHeader } from '@/components/calendar/CalendarScreenHeader';
import { MobileBulkActionBar } from '@/components/tasks/MobileBulkActionBar';
import { TaskScreenModals } from '@/components/tasks/TaskScreenModals';
import {
  VirtualizedTaskSections,
  type TaskListSectionDescriptor,
} from '@/components/tasks/TimeBlockSection';
import { groupTasksByTimeBlock } from '@/constants/tasks';
import { useBulkTaskSelection } from '@/hooks/useBulkTaskSelection';
import { useCalendar } from '@/hooks/useCalendar';
import { useSubtasksByParentId, useTaskFilterSort } from '@/hooks/useTaskFilterSort';
import { useTaskScreenActions } from '@/hooks/useTaskScreenActions';
import { useVoiceCaptureStore } from '@/hooks/useVoiceTaskCapture';
import { useMobileLocale } from '@/i18n';

function computeDayTasksWithVirtual(tasks: Task[], dayStart: number, dayEnd: number): Task[] {
  const concrete = tasks.filter(
    (t) => !t.cancelled && !t.parentId && isTaskSpanningDate(t, dayStart, dayEnd),
  );
  const virtual = projectRecurringTasksForDateRange(tasks, dayStart, dayEnd);
  return virtual.length > 0 ? [...concrete, ...virtual] : concrete;
}

export const CalendarScreen: React.FC = () => {
  const { intlLocale, t } = useMobileLocale();
  const openVoiceCapture = useVoiceCaptureStore((s) => s.openVoiceCapture);
  const tasks = useTasksStore((s) => s.tasks);
  const isInitialized = useTasksStore((s) => s.isInitialized);
  const showLunarCalendar = useTasksStore((s) => s.showLunarCalendar);
  const groupByTimeBlock = useTasksStore((s) => s.groupByTimeBlock);

  const [selectedDate, setSelectedDate] = useState<Date>(() => startOfDayDate(new Date()));
  const { calendarGrid, setCurrentDate } = useCalendar(selectedDate);

  const selectedDayStart = startOfDayDate(selectedDate).getTime();
  const selectedDayEnd = endOfDay(selectedDayStart);
  const subtasksByParentId = useSubtasksByParentId(tasks);

  const taskDateKeys = useMemo(() => {
    const gridFirst = calendarGrid[0]?.date.getTime() ?? selectedDayStart;
    const gridLast = calendarGrid[calendarGrid.length - 1]?.date.getTime() ?? selectedDayEnd;
    const fromMs = Math.min(gridFirst, addDays(selectedDayStart, -7));
    const toMs = endOfDay(Math.max(gridLast, addDays(selectedDayStart, 14)));
    return collectTaskDateKeysInRange(tasks, fromMs, toMs);
  }, [tasks, calendarGrid, selectedDayStart, selectedDayEnd]);

  const daySourceTasks = useMemo(
    () => computeDayTasksWithVirtual(tasks, selectedDayStart, selectedDayEnd),
    [tasks, selectedDayStart, selectedDayEnd],
  );
  const { filteredTasks } = useTaskFilterSort(daySourceTasks, { scope: 'calendar' });
  const dayHeader = selectedDate.toLocaleDateString(intlLocale, { weekday: 'short', day: 'numeric', month: 'long' });
  const activeTasks = useMemo(() => filteredTasks.filter((task) => !task.completed), [filteredTasks]);
  const completedTasks = useMemo(() => filteredTasks.filter((task) => task.completed), [filteredTasks]);
  const timeBlocks = useMemo(() => groupTasksByTimeBlock(activeTasks), [activeTasks]);
  const sections: TaskListSectionDescriptor[] = useMemo(() => {
    const result: TaskListSectionDescriptor[] = groupByTimeBlock
      ? timeBlocks.map((b) => ({
        id: `tb:${b.id}`,
        title: b.title,
        timeStr: b.timeStr,
        dotTone: b.tone,
        tasks: b.tasks,
      }))
      : activeTasks.length > 0
        ? [{ id: 'day', title: t.calendar.todoSectionTitle, dotTone: 'primary', tasks: activeTasks }]
        : [];
    if (completedTasks.length > 0) {
      result.push({
        id: 'completed',
        title: t.calendar.completedSectionTitle,
        dotTone: 'success',
        tasks: completedTasks,
      });
    }
    return result;
  }, [
    groupByTimeBlock,
    timeBlocks,
    activeTasks,
    completedTasks,
    t.calendar.todoSectionTitle,
    t.calendar.completedSectionTitle,
  ]);

  const bulk = useBulkTaskSelection(filteredTasks);
  const actions = useTaskScreenActions({
    onStartMultiSelect: bulk.enterSelectionMode,
    onMoveTaskOrder: (id, dir) => void bulk.moveTaskRelative(id, dir),
  });

  const handleSelectDate = (nextDate: Date) => {
    setSelectedDate(nextDate);
    setCurrentDate(nextDate);
  };

  if (!isInitialized) {
    return (
      <Screen>
        <Stack isFlex className="items-center justify-center gap-3">
          <AppLogo size="xl" />
          <AppText variant="heading" weight="bold">{t.settings.appTitle}</AppText>
          <AppSpinner size="large" />
          <AppText variant="caption" tone="muted">{t.common.loading}</AppText>
        </Stack>
      </Screen>
    );
  }

  return (
    <Screen>
      <CalendarScreenHeader
        selectedDate={selectedDate}
        selectedDayStart={selectedDayStart}
        dayHeader={dayHeader}
        taskDateKeys={taskDateKeys}
        showLunarCalendar={showLunarCalendar}
        onSelectDate={handleSelectDate}
        onEnterSelectMode={() => bulk.enterSelectionMode()}
      />

      {filteredTasks.length === 0 ? (
        <EmptyState icon="calendar" title={t.calendar.emptyTitle} subtitle={t.calendar.emptySubtitle} />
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
          onAddPress={() => actions.openCreateModal(selectedDayStart)}
          voiceAccessibilityLabel={t.voice.micA11y}
          onVoicePress={() => openVoiceCapture()}
        />
      ) : null}
      <TaskScreenModals actions={actions} />
    </Screen>
  );
};
