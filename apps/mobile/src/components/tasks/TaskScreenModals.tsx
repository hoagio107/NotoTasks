import React from 'react';
import type { TaskScreenActions } from '@/hooks/useTaskScreenActions';
import { MobileProjectPickerModal } from './MobileProjectPickerModal';
import { MobileTagPickerModal } from './MobileTagPickerModal';
import { MobileTaskContextMenu } from './MobileTaskContextMenu';
import { MobileTaskEditModal } from './MobileTaskEditModal';

export interface TaskScreenModalsProps {
  actions: TaskScreenActions;
}

export const TaskScreenModals: React.FC<TaskScreenModalsProps> = ({ actions }) => (
  <>
    <MobileTaskEditModal
      isVisible={actions.isEditModalVisible}
      taskId={actions.editingTaskId}
      initialDueDate={actions.initialDueDate}
      defaultProjectId={actions.defaultProjectId}
      defaultPriority={actions.defaultPriority}
      onClose={actions.closeEditModal}
      onSave={actions.handleSaveTask}
    />

    <MobileTaskContextMenu
      isVisible={actions.isContextMenuVisible}
      task={actions.contextTask ?? undefined}
      canMoveOrder={actions.canMoveOrder}
      onClose={actions.closeContextMenu}
      onAction={actions.handleContextAction}
    />

    <MobileProjectPickerModal
      isVisible={actions.quickPicker === 'project'}
      selectedProjectId={actions.contextTask?.projectId}
      onSelect={actions.updateContextProject}
      onClose={actions.closeQuickPicker}
    />

    <MobileTagPickerModal
      isVisible={actions.quickPicker === 'tags'}
      selectedTags={actions.contextTask?.tags ?? []}
      onSelect={actions.updateContextTags}
      onClose={actions.closeQuickPicker}
    />
  </>
);
