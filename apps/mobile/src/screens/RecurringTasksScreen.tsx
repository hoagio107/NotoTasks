import React, { useMemo, useState } from 'react';
import { partitionRecurringTasks, useTasksStore, type Task } from '@notoplus/tasks';
import {
  AppScrollView,
  Badge,
  Box,
  ConfirmDialog,
  Divider,
  EmptyState,
  Fab,
  ListItem,
  MoreMenuButton,
  Row,
  Screen,
  SegmentedControl,
  Stack,
} from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { MobileTaskEditModal } from '@/components/tasks/MobileTaskEditModal';
import { formatRepeatConfigSummary } from '@/constants/tasks';
import { useAppStrings } from '@/i18n';

export interface RecurringTasksScreenProps {
  onBack?: () => void;
}

type RecurringTab = 'ongoing' | 'finished';

export const RecurringTasksScreen: React.FC<RecurringTasksScreenProps> = ({ onBack }) => {
  const t = useAppStrings();
  const tasks = useTasksStore((s) => s.tasks);
  const addTask = useTasksStore((s) => s.addTask);
  const deleteTask = useTasksStore((s) => s.deleteTask);

  const [tab, setTab] = useState<RecurringTab>('ongoing');
  const [editingTaskId, setEditingTaskId] = useState<string | null>(null);
  const [isModalVisible, setIsModalVisible] = useState(false);
  const [deletingTask, setDeletingTask] = useState<Task | null>(null);

  const { ongoing, finished } = useMemo(() => partitionRecurringTasks(tasks), [tasks]);
  const activeList = tab === 'ongoing' ? ongoing : finished;

  return (
    <Screen>
      <WorkspaceSubHeader
        title={t.recurringWorkspace.title}
        subtitle={t.workspace.recurringDesc}
        onBack={onBack}
      />

      <Box className="px-4 py-1.5">
        <SegmentedControl
          value={tab}
          onChange={setTab}
          options={[
            { id: 'ongoing', label: t.recurringWorkspace.ongoingTab(ongoing.length), icon: 'repeat' },
            { id: 'finished', label: t.recurringWorkspace.finishedTab(finished.length), icon: 'check-circle' },
          ]}
        />
      </Box>

      {activeList.length === 0 ? (
        <EmptyState
          icon="repeat"
          title={tab === 'ongoing' ? t.recurringWorkspace.emptyOngoing : t.recurringWorkspace.emptyFinished}
        />
      ) : (
        <AppScrollView className="pt-1" contentContainerClassName="pb-24">
          <Stack>
            {activeList.map((task, idx) => (
              <React.Fragment key={task.id}>
                {idx > 0 ? <Divider inset="md" /> : null}
                <ListItem
                  title={task.title}
                  subtitle={formatRepeatConfigSummary(task.repeatConfig)}
                  leftIcon={task.repeatConfig?.calendarType === 'lunar' ? 'moon' : 'repeat'}
                  leftIconTone="primary"
                  onPress={() => { setEditingTaskId(task.id); setIsModalVisible(true); }}
                  rightNode={
                    <Row gap="xs">
                      <Badge label={t.recurringWorkspace.occurrencesBadge(task.occurrencesCount ?? 0)} tone="info" size="xs" />
                      <MoreMenuButton
                        menuTitle={task.title}
                        accessibilityLabel={t.common.moreOptionsA11y}
                        size="sm"
                        iconSize="sm"
                        variant="ghost"
                        options={[
                          {
                            id: 'edit',
                            label: t.common.edit,
                            icon: 'edit',
                            onPress: () => { setEditingTaskId(task.id); setIsModalVisible(true); },
                          },
                          {
                            id: 'delete',
                            label: t.common.delete,
                            icon: 'trash',
                            isDestructive: true,
                            onPress: () => setDeletingTask(task),
                          },
                        ]}
                      />
                    </Row>
                  }
                />
              </React.Fragment>
            ))}
          </Stack>
        </AppScrollView>
      )}

      <Fab accessibilityLabel={t.today.addTaskA11y} onPress={() => { setEditingTaskId(null); setIsModalVisible(true); }} />

      <MobileTaskEditModal
        isVisible={isModalVisible}
        taskId={editingTaskId}
        isBaseSeriesEdit
        onClose={() => { setIsModalVisible(false); setEditingTaskId(null); }}
        onSave={async (title, opts) =>
          addTask(title, {
            ...opts,
            repeatConfig: opts?.repeatConfig ?? {
              repeatUnit: 'Day',
              repeatInterval: 1,
              startDate: opts?.scheduledDate ?? Date.now(),
              endMode: 'never',
              calendarType: 'solar',
            },
          })
        }
      />

      <ConfirmDialog
        isVisible={Boolean(deletingTask)}
        title={t.contextMenu.deleteConfirmTitle}
        message={t.contextMenu.deleteConfirmMessage}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onCancel={() => setDeletingTask(null)}
        onConfirm={() => {
          if (deletingTask) void deleteTask(deletingTask.id, 'series');
          setDeletingTask(null);
        }}
      />
    </Screen>
  );
};
