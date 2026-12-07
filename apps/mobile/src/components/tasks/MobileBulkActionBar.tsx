import React, { useState } from 'react';
import type { Task } from '@notoplus/tasks';
import {
  AppButton,
  AppText,
  ConfirmDialog,
  IconButton,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { PRIORITY_OPTIONS } from '@/constants/tasks';
import type { BulkTaskSelectionController } from '@/hooks/useBulkTaskSelection';
import { useAppStrings } from '@/i18n';
import { MobileOptionPickerModal } from './MobileOptionPickerModal';
import { MobileProjectPickerModal } from './MobileProjectPickerModal';

export interface MobileBulkActionBarProps {
  controller: BulkTaskSelectionController;
}

export const MobileBulkActionBar: React.FC<MobileBulkActionBarProps> = ({ controller }) => {
  const t = useAppStrings();
  const [activeSheet, setActiveSheet] = useState<'none' | 'project' | 'priority' | 'delete'>('none');

  if (!controller.isSelectionMode) return null;

  const count = controller.selectedIds.length;
  const hasSelection = count > 0;

  return (
    <>
      <Surface variant="card" radius="none" className="border-t border-x-0 border-b-0 px-4 py-2.5">
        <Stack gap="sm">
          <Row justify="between">
            <AppText variant="body" weight="semibold">
              {t.bulk.selectedCount(count)}
            </AppText>
            <Row gap="xs">
              <AppButton
                label={t.bulk.selectAll}
                variant="softPrimary"
                size="xs"
                onPress={controller.selectAllVisible}
              />
              <IconButton
                icon="x"
                size="sm"
                iconSize="sm"
                variant="secondary"
                accessibilityLabel={t.common.close}
                onPress={controller.exitSelectionMode}
              />
            </Row>
          </Row>

          <Row justify="around" gap="sm">
            <IconButton
              icon="check-circle"
              size="md"
              iconSize="md"
              shape="rounded"
              variant="softPrimary"
              tone="primary"
              isDisabled={!hasSelection}
              accessibilityLabel={t.bulk.completeAction}
              onPress={() => void controller.handleBulkComplete()}
              className="flex-1"
            />
            <IconButton
              icon="folder"
              size="md"
              iconSize="md"
              shape="rounded"
              variant="secondary"
              isDisabled={!hasSelection}
              accessibilityLabel={t.bulk.projectAction}
              onPress={() => setActiveSheet('project')}
              className="flex-1"
            />
            <IconButton
              icon="flag"
              size="md"
              iconSize="md"
              shape="rounded"
              variant="secondary"
              isDisabled={!hasSelection}
              accessibilityLabel={t.bulk.priorityAction}
              onPress={() => setActiveSheet('priority')}
              className="flex-1"
            />
            <IconButton
              icon="trash"
              size="md"
              iconSize="md"
              shape="rounded"
              variant="softDestructive"
              tone="destructive"
              isDisabled={!hasSelection}
              accessibilityLabel={t.bulk.deleteAction}
              onPress={() => setActiveSheet('delete')}
              className="flex-1"
            />
          </Row>
        </Stack>
      </Surface>

      <MobileProjectPickerModal
        isVisible={activeSheet === 'project'}
        onClose={() => setActiveSheet('none')}
        onSelect={(projectId) => void controller.handleBulkMoveProject(projectId)}
      />

      <MobileOptionPickerModal
        isVisible={activeSheet === 'priority'}
        onClose={() => setActiveSheet('none')}
        title={t.priorities.title}
        options={PRIORITY_OPTIONS.map((opt) => ({ ...opt, icon: 'flag' }))}
        onSelect={(id) => {
          setActiveSheet('none');
          void controller.handleBulkPriority(id as NonNullable<Task['priority']>);
        }}
      />

      <ConfirmDialog
        isVisible={activeSheet === 'delete'}
        title={t.bulk.deleteConfirmTitle}
        message={t.bulk.deleteConfirmMessage(count)}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onCancel={() => setActiveSheet('none')}
        onConfirm={() => {
          setActiveSheet('none');
          void controller.handleBulkDelete();
        }}
      />
    </>
  );
};

