import React, { useMemo, useState } from 'react';
import { preserveTimeOfDay, startOfDay, useTasksStore, type AddTaskOptions, type Task } from '@notoplus/tasks';
import {
  AppInput,
  BottomSheetModal,
  Checkbox,
  IconButton,
  ModalActionFooter,
  NativeTimePicker,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { PRIORITY_TONE_MAP } from '@/constants/tasks';
import { useTaskEditForm, type TaskFormDraft } from '@/hooks/useTaskEditForm';
import { useMobileLocale } from '@/i18n';
import { MobileDateTimePickerModal } from './MobileDateTimePickerModal';
import { MobilePriorityPickerModal } from './MobilePriorityPickerModal';
import { MobileProjectPickerModal } from './MobileProjectPickerModal';
import { MobileTagPickerModal } from './MobileTagPickerModal';
import { MobileTaskDetailSubtasks } from './MobileTaskDetailSubtasks';
import { TaskFormActionBar, type TaskEditPickerKind } from './TaskFormActionBar';
import { MobileRepeatEditConfirmSheet } from './repeat/MobileRepeatEditConfirmSheet';
import type { PickerView } from './useDateTimeDraft';

export interface MobileTaskEditModalProps {
  isVisible: boolean;
  taskId: string | null;
  initialDueDate?: number;
  defaultProjectId?: string;
  defaultPriority?: Task['priority'];
  isBaseSeriesEdit?: boolean;
  onClose: () => void;
  onSave?: (title: string, options?: AddTaskOptions) => Promise<string | undefined | void> | void;
}

const DATE_TIME_PICKER_VIEW_MAP: Partial<Record<TaskEditPickerKind, PickerView>> = {
  datetime: 'main',
  duration: 'duration',
  reminder: 'reminder',
  repeat: 'repeat',
};

function hasDraftContent(draft: TaskFormDraft, subtasksCount: number): boolean {
  return Boolean(
    draft.title.trim() ||
      draft.description.trim() ||
      draft.scheduledDate !== undefined ||
      draft.dueDate !== undefined ||
      draft.duration !== undefined ||
      draft.reminders.length > 0 ||
      draft.repeatConfig !== undefined ||
      draft.priority !== 'none' ||
      draft.projectId !== undefined ||
      draft.tags.length > 0 ||
      subtasksCount > 0,
  );
}

const EMPTY_DRAFT: Partial<TaskFormDraft> = {
  title: '',
  description: '',
  scheduledDate: undefined,
  dueDate: undefined,
  hasTime: false,
  duration: undefined,
  reminders: [],
  repeatConfig: undefined,
  priority: 'none',
  projectId: undefined,
  tags: [],
};

const TaskEditPickers: React.FC<{
  activePicker: TaskEditPickerKind;
  onClosePicker: () => void;
  draft: TaskFormDraft;
  onPatchDraft: (patch: Partial<TaskFormDraft>) => void;
}> = ({ activePicker, onClosePicker, draft, onPatchDraft }) => {
  const dateTimeInitialView = DATE_TIME_PICKER_VIEW_MAP[activePicker];
  const activeTimeAnchor = draft.scheduledDate ?? draft.dueDate;

  const handleConfirmQuickTime = (pickedTime: Date) => {
    const baseStart = draft.scheduledDate ? startOfDay(draft.scheduledDate) : startOfDay(Date.now());
    const nextStart = preserveTimeOfDay(baseStart, pickedTime.getTime());
    const nextEnd =
      draft.dueDate !== undefined && startOfDay(draft.dueDate) > baseStart
        ? preserveTimeOfDay(startOfDay(draft.dueDate), pickedTime.getTime())
        : nextStart;
    onPatchDraft({ scheduledDate: nextStart, dueDate: nextEnd, hasTime: true });
    onClosePicker();
  };

  return (
    <>
      <MobileDateTimePickerModal
        isVisible={Boolean(dateTimeInitialView)}
        initialView={dateTimeInitialView ?? 'main'}
        onClose={onClosePicker}
        scheduledDate={draft.scheduledDate}
        dueDate={draft.dueDate}
        hasTime={draft.hasTime}
        reminders={draft.reminders}
        repeatConfig={draft.repeatConfig}
        duration={draft.duration}
        onSave={onPatchDraft}
      />
      <NativeTimePicker
        isVisible={activePicker === 'time'}
        value={activeTimeAnchor ? new Date(activeTimeAnchor) : new Date()}
        onConfirmTime={handleConfirmQuickTime}
        onCancel={onClosePicker}
      />
      <MobilePriorityPickerModal
        isVisible={activePicker === 'priority'}
        selectedPriority={draft.priority}
        onSelect={(priority) => onPatchDraft({ priority })}
        onClose={onClosePicker}
      />
      <MobileProjectPickerModal
        isVisible={activePicker === 'project'}
        onClose={onClosePicker}
        selectedProjectId={draft.projectId}
        onSelect={(projectId) => onPatchDraft({ projectId })}
      />
      <MobileTagPickerModal
        isVisible={activePicker === 'tags'}
        onClose={onClosePicker}
        selectedTags={draft.tags}
        onSelect={(tags) => onPatchDraft({ tags })}
      />
    </>
  );
};

export const MobileTaskEditModal: React.FC<MobileTaskEditModalProps> = ({
  isVisible,
  taskId,
  initialDueDate,
  defaultProjectId,
  defaultPriority,
  isBaseSeriesEdit = false,
  onClose,
  onSave,
}) => {
  const { t } = useMobileLocale();
  const projects = useTasksStore((s) => s.projects);
  const [activePicker, setActivePicker] = useState<TaskEditPickerKind>('none');
  const [isSubtasksExpanded, setIsSubtasksExpanded] = useState(false);

  const handleCloseAll = () => {
    setActivePicker('none');
    setIsSubtasksExpanded(false);
    onClose();
  };

  const form = useTaskEditForm({
    isVisible,
    taskId,
    initialDueDate,
    defaultProjectId,
    defaultPriority,
    isBaseSeriesEdit,
    onClose: handleCloseAll,
    onSave,
  });

  const selectedProject = useMemo(
    () => (form.draft.projectId ? projects.find((p) => p.id === form.draft.projectId) : undefined),
    [projects, form.draft.projectId],
  );
  const canSave = Boolean(form.draft.title.trim());
  const showSubtasksSection = isSubtasksExpanded || form.draftSubtasks.length > 0;
  const submitLabel = taskId ? t.common.save : t.taskEdit.addTaskAction;

  const handleClearDraft = () => {
    setIsSubtasksExpanded(false);
    form.updateDraft(EMPTY_DRAFT);
    form.clearDraftSubtasks();
  };

  const hasResettableContent = hasDraftContent(form.draft, form.draftSubtasks.length);

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={handleCloseAll}
      title={taskId ? t.taskEdit.pageTitleEdit : t.taskEdit.pageTitleCreate}
      showCloseButton={false}
      isScrollable
      heightPreset="auto"
      footer={
        <ModalActionFooter
          cancelLabel={t.common.cancel}
          confirmLabel={submitLabel}
          isConfirmDisabled={!canSave}
          leftNode={
            <IconButton
              icon="rotate-ccw"
              variant="softDestructive"
              tone="destructive"
              size="lg"
              iconSize="md"
              shape="rounded"
              isDisabled={!hasResettableContent}
              accessibilityLabel={t.taskEdit.clearAction}
              onPress={handleClearDraft}
            />
          }
          onCancel={handleCloseAll}
          onConfirm={() => void form.handleSave()}
        />
      }
      overlays={
        <>
          <TaskEditPickers
            activePicker={activePicker}
            onClosePicker={() => setActivePicker('none')}
            draft={form.draft}
            onPatchDraft={form.updateDraft}
          />
          <MobileRepeatEditConfirmSheet
            isVisible={form.isRepeatConfirmVisible}
            onClose={() => form.setIsRepeatConfirmVisible(false)}
            onEditInstanceOnly={() => void form.handleConfirmInstanceOnly()}
            onEditAllFuture={() => void form.handleConfirmAllFuture()}
          />
        </>
      }
    >
      <Stack gap="md" className="p-4">
        <Row align="start" gap="sm">
          {form.task ? (
            <Checkbox
              isChecked={form.task.completed}
              tone={PRIORITY_TONE_MAP[form.draft.priority]}
              onToggle={form.handleToggleCompleted}
              className="mt-2"
            />
          ) : null}
          <AppInput
            value={form.draft.title}
            onChangeText={(title) => form.updateDraft({ title })}
            placeholder={t.taskEdit.titlePlaceholder}
            size="lg"
            isAutoFocus={!taskId}
            isStrikethrough={Boolean(form.task?.completed)}
            className="flex-1"
          />
        </Row>

        <AppInput
          value={form.draft.description}
          onChangeText={(description) => form.updateDraft({ description })}
          placeholder={t.taskEdit.descriptionPlaceholder}
          variant="filled"
          isMultiline
        />

        <TaskFormActionBar
          draft={form.draft}
          projectName={selectedProject?.name}
          projectColor={selectedProject?.color}
          subtasksCount={form.draftSubtasks.length}
          isSubtasksExpanded={isSubtasksExpanded}
          onOpenPicker={setActivePicker}
          onToggleSubtasks={() => setIsSubtasksExpanded((prev) => !prev)}
          onPatchDraft={form.updateDraft}
        />

        {showSubtasksSection ? (
          <Surface variant="muted" radius="xl" padding="md">
            <MobileTaskDetailSubtasks
              draftSubtasks={form.draftSubtasks}
              onAddDraftSubtask={form.addDraftSubtask}
              onToggleDraftSubtask={form.toggleDraftSubtask}
              onDeleteDraftSubtask={form.deleteDraftSubtask}
            />
          </Surface>
        ) : null}
      </Stack>
    </BottomSheetModal>
  );
};
