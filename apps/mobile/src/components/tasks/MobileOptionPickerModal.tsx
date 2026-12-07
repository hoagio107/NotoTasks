import React from 'react';
import {
  BottomSheetModal,
  Divider,
  ListItem,
  Stack,
  type AppIconName,
} from '@/components/ui';
import type { SemanticTone } from '@/constants/theme';

export interface PickerOptionItem {
  id: string;
  label: string;
  icon?: AppIconName;
  tone?: SemanticTone;
}

export interface MobileOptionPickerModalProps {
  isVisible: boolean;
  onClose: () => void;
  title: string;
  options: PickerOptionItem[];
  onSelect: (optionId: string) => void;
  selectedId?: string;
}

export const MobileOptionPickerModal: React.FC<MobileOptionPickerModalProps> = ({
  isVisible,
  onClose,
  title,
  options,
  onSelect,
  selectedId,
}) => (
  <BottomSheetModal isVisible={isVisible} onClose={onClose} title={title} isScrollable>
    <Stack className="py-1">
      {options.map((option, idx) => (
        <React.Fragment key={option.id}>
          {idx > 0 ? <Divider inset="md" /> : null}
          <ListItem
            title={option.label}
            leftIcon={option.icon}
            leftIconTone={option.tone ?? 'muted'}
            isSelected={option.id === selectedId}
            onPress={() => onSelect(option.id)}
          />
        </React.Fragment>
      ))}
    </Stack>
  </BottomSheetModal>
);
