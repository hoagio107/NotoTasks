import React, { useMemo } from 'react';
import { useTasksStore } from '@notoplus/tasks';
import { AppLogo, AppSpinner, AppText, EmptyState, QuickActionDock, Row, Screen, Stack, Surface } from '@/components/ui';
import { MobileBulkActionBar } from '@/components/tasks/MobileBulkActionBar';
import { MobileTaskToolbar } from '@/components/tasks/MobileTaskToolbar';
import { TaskScreenModals } from '@/components/tasks/TaskScreenModals';
import { VirtualizedTaskSections } from '@/components/tasks/TimeBlockSection';
import { buildInboxSections } from '@/components/tasks/TodayScreenHeader';
import { useBulkTaskSelection } from '@/hooks/useBulkTaskSelection';
import { useSubtasksByParentId, useTaskFilterSort } from '@/hooks/useTaskFilterSort';
import { useTaskScreenActions } from '@/hooks/useTaskScreenActions';
import { useVoiceCaptureStore } from '@/hooks/useVoiceTaskCapture';
import { useAppStrings } from '@/i18n';

export const InboxScreen: React.FC = () => {
  const t = useAppStrings();
  const tasks = useTasksStore((s) => s.tasks);
  const isInitialized = useTasksStore((s) => s.isInitialized);
  const openVoiceCapture = useVoiceCaptureStore((s) => s.openVoiceCapture);
  const subtasksByParentId = useSubtasksByParentId(tasks);

  const inboxRootTasks = useMemo(
    () => tasks.filter((item) => !item.cancelled && !item.parentId && !item.dueDate && !item.scheduledDate),
    [tasks],
  );
  const { filteredTasks, showCompleted } = useTaskFilterSort(inboxRootTasks, {
    scope: 'inbox',
    showCompleted: true,
  });

  const pendingTasks = useMemo(() => filteredTasks.filter((item) => !item.completed), [filteredTasks]);
  const completedTasks = useMemo(
    () => (showCompleted ? filteredTasks.filter((item) => item.completed) : []),
    [filteredTasks, showCompleted],
  );
  const allVisible = useMemo(() => [...pendingTasks, ...completedTasks], [pendingTasks, completedTasks]);
  const sections = useMemo(
    () => buildInboxSections(pendingTasks, completedTasks, t),
    [pendingTasks, completedTasks, t],
  );

  const bulk = useBulkTaskSelection(allVisible);
  const actions = useTaskScreenActions({
    onStartMultiSelect: bulk.enterSelectionMode,
    onMoveTaskOrder: (id, dir) => void bulk.moveTaskRelative(id, dir),
  });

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
      <Surface variant="transparent" radius="none" className="px-4 pt-3 pb-1.5 gap-0.5">
        <Row justify="between" gap="sm">
          <AppText variant="title" weight="bold" isFlex>{t.inbox.title}</AppText>
          <MobileTaskToolbar
            scope="inbox"
            hideOverdueFilter
            onEnterSelectMode={() => bulk.enterSelectionMode()}
            showTimeBlockOption={false}
            showLunarOption={false}
          />
        </Row>
        <AppText variant="caption" tone="muted">{t.inbox.unplannedSubtitle}</AppText>
      </Surface>

      {allVisible.length === 0 ? (
        <EmptyState icon="inbox" title={t.inbox.emptyTitle} subtitle={t.inbox.emptySubtitle} />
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
          onAddPress={() => actions.openCreateModal()}
          voiceAccessibilityLabel={t.voice.micA11y}
          onVoicePress={() => openVoiceCapture()}
        />
      ) : null}
      <TaskScreenModals actions={actions} />
    </Screen>
  );
};
