import React from 'react';
import type { Task } from '@notoplus/tasks';
import { BottomSheetModal, IconButton, Row } from '@/components/ui';
import { PRIORITY_OPTIONS } from '@/constants/tasks';
import { PRIORITY_URGENT_COLOR } from '@/constants/theme';
import { useAppStrings } from '@/i18n';

export interface MobilePriorityPickerModalProps {
  isVisible: boolean;
  selectedPriority: NonNullable<Task['priority']>;
  onSelect: (priority: NonNullable<Task['priority']>) => void;
  onClose: () => void;
}

export const MobilePriorityPickerModal: React.FC<MobilePriorityPickerModalProps> = ({
  isVisible,
  selectedPriority,
  onSelect,
  onClose,
}) => {
  const t = useAppStrings();
  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.taskEdit.priorityFieldLabel}
      heightPreset="auto"
      isKeyboardAvoiding={false}
    >
      <Row justify="around" className="px-4 py-5">
        {PRIORITY_OPTIONS.map((opt) => {
          const isSelected = selectedPriority === opt.id;
          return (
            <IconButton
              key={opt.id}
              icon="flag"
              size="lg"
              iconSize="md"
              shape="rounded"
              variant={isSelected ? 'softPrimary' : 'secondary'}
              tone={opt.tone}
              customIconColor={opt.id === 'urgent' ? PRIORITY_URGENT_COLOR : undefined}
              isIconFilled={opt.id !== 'none'}
              accessibilityLabel={opt.label}
              onPress={() => {
                onSelect(opt.id);
                onClose();
              }}
            />
          );
        })}
      </Row>
    </BottomSheetModal>
  );
};
