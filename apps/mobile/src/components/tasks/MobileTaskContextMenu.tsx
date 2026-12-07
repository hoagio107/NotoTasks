import React, { useState } from 'react';
import {
  parseVirtualTaskId,
  useTasksStore,
  type RecurringDeleteScope,
  type Task,
} from '@notoplus/tasks';
import { AppText, BottomSheetModal, ConfirmDialog, Divider, ListItem, Stack } from '@/components/ui';
import { useAppStrings } from '@/i18n';

export type TaskContextAction = 'edit' | 'project' | 'tags' | 'select' | 'moveUp' | 'moveDown';

export interface MobileTaskContextMenuProps {
  isVisible: boolean;
  onClose: () => void;
  task?: Task;
  canMoveOrder?: boolean;
  onAction: (action: TaskContextAction) => void;
}

export const MobileTaskContextMenu: React.FC<MobileTaskContextMenuProps> = ({
  isVisible,
  onClose,
  task,
  canMoveOrder = false,
  onAction,
}) => {
  const t = useAppStrings();
  const cancelTask = useTasksStore((s) => s.cancelTask);
  const duplicateTask = useTasksStore((s) => s.duplicateTask);
  const deleteTask = useTasksStore((s) => s.deleteTask);

  const [isConfirmDeleteVisible, setIsConfirmDeleteVisible] = useState(false);

  if (!task) return null;

  const canSplitRecurringDelete = Boolean(
    (task.repeatConfig || task.isVirtualOccurrence) && !task.completed,
  );

  const handleDuplicate = async () => {
    const sourceId = parseVirtualTaskId(task.id)?.sourceTaskId ?? task.id;
    await duplicateTask(sourceId);
    onClose();
  };

  const handleToggleWontDo = async () => {
    await cancelTask(task.id);
    onClose();
  };

  const handleAction = (action: TaskContextAction) => {
    onClose();
    onAction(action);
  };

  const handleConfirmDelete = async (scope?: RecurringDeleteScope) => {
    setIsConfirmDeleteVisible(false);
    await deleteTask(task.id, scope);
    onClose();
  };

  return (
    <>
      <BottomSheetModal
        isVisible={isVisible && !isConfirmDeleteVisible}
        onClose={onClose}
        title={task.title || t.taskEdit.untitled}
        isKeyboardAvoiding={false}
        isScrollable
      >
        <Stack className="py-1">
          <ListItem title={t.contextMenu.edit} leftIcon="edit" onPress={() => handleAction('edit')} />
          <Divider inset="md" />
          <ListItem
            title={t.contextMenu.selectMultiple}
            leftIcon="check-square"
            onPress={() => handleAction('select')}
          />
          {canMoveOrder ? (
            <>
              <Divider inset="md" />
              <ListItem title={t.contextMenu.moveUp} leftIcon="arrow-up" onPress={() => handleAction('moveUp')} />
              <Divider inset="md" />
              <ListItem title={t.contextMenu.moveDown} leftIcon="arrow-down" onPress={() => handleAction('moveDown')} />
            </>
          ) : null}
          <Divider inset="md" />
          <ListItem title={t.contextMenu.moveProject} leftIcon="folder" onPress={() => handleAction('project')} />
          <Divider inset="md" />
          <ListItem title={t.contextMenu.editTags} leftIcon="tag" onPress={() => handleAction('tags')} />
          <Divider inset="md" />
          <ListItem title={t.contextMenu.duplicate} leftIcon="copy" onPress={() => void handleDuplicate()} />
          <Divider inset="md" />
          <ListItem
            title={task.cancelled ? t.contextMenu.restore : t.contextMenu.wontDo}
            leftIcon={task.cancelled ? 'rotate-ccw' : 'x-circle'}
            onPress={() => void handleToggleWontDo()}
          />
          <Divider inset="md" />
          <ListItem
            title={t.contextMenu.delete}
            leftIcon="trash"
            isDestructive
            onPress={() => setIsConfirmDeleteVisible(true)}
          />
        </Stack>
      </BottomSheetModal>

      {canSplitRecurringDelete ? (
        <BottomSheetModal
          isVisible={isConfirmDeleteVisible}
          onClose={() => setIsConfirmDeleteVisible(false)}
          title={t.contextMenu.deleteRecurringTitle}
          isKeyboardAvoiding={false}
        >
          <Stack className="px-4 pt-1 pb-2 gap-2">
            <AppText variant="body" tone="muted">{t.contextMenu.deleteRecurringMessage}</AppText>
          </Stack>
          <Stack className="pb-2">
            <ListItem
              title={t.contextMenu.deleteInstanceOnly}
              leftIcon="calendar"
              onPress={() => void handleConfirmDelete('instance')}
            />
            <Divider inset="md" />
            <ListItem
              title={t.contextMenu.deleteEntireSeries}
              leftIcon="trash"
              isDestructive
              onPress={() => void handleConfirmDelete('series')}
            />
          </Stack>
        </BottomSheetModal>
      ) : (
        <ConfirmDialog
          isVisible={isConfirmDeleteVisible}
          title={t.contextMenu.deleteConfirmTitle}
          message={t.contextMenu.deleteConfirmMessage}
          confirmLabel={t.common.delete}
          cancelLabel={t.common.cancel}
          isDestructive
          onCancel={() => setIsConfirmDeleteVisible(false)}
          onConfirm={() => void handleConfirmDelete()}
        />
      )}
    </>
  );
};
