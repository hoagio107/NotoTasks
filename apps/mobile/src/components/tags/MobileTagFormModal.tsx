import React, { useEffect, useState } from 'react';
import type { GlobalTag } from '@notoplus/tasks';
import {
  AppButton,
  AppInput,
  AppText,
  BottomSheetModal,
  ColorPalettePicker,
  Row,
  Stack,
} from '@/components/ui';
import { COLOR_SWATCH_PALETTE } from '@/constants/theme';
import { useAppStrings } from '@/i18n';

export interface MobileTagFormModalProps {
  isVisible: boolean;
  editingTag?: GlobalTag | null;
  onClose: () => void;
  onSubmit: (payload: { name: string; color: string }) => Promise<void> | void;
}

export const MobileTagFormModal: React.FC<MobileTagFormModalProps> = ({
  isVisible,
  editingTag,
  onClose,
  onSubmit,
}) => {
  const t = useAppStrings();
  const [name, setName] = useState('');
  const [selectedColor, setSelectedColor] = useState<string>(COLOR_SWATCH_PALETTE[0]);

  useEffect(() => {
    if (!isVisible) return;
    if (editingTag) {
      setName(editingTag.name);
      setSelectedColor(editingTag.color || COLOR_SWATCH_PALETTE[0]);
    } else {
      setName('');
      setSelectedColor(COLOR_SWATCH_PALETTE[0]);
    }
  }, [isVisible, editingTag]);

  const sanitizedName = name.replace(/^#+/, '').trim();
  const canSave = sanitizedName.length > 0;

  const handleSave = async () => {
    if (!sanitizedName) return;
    await onSubmit({ name: sanitizedName, color: selectedColor });
    onClose();
  };

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={editingTag ? t.tagsWorkspace.editTag : t.tagsWorkspace.newTag}
      footer={
        <Row gap="sm">
          <AppButton
            label={t.common.cancel}
            variant="secondary"
            size="md"
            onPress={onClose}
            className="flex-1"
          />
          <AppButton
            label={t.common.save}
            variant="primary"
            size="md"
            isDisabled={!canSave}
            onPress={() => void handleSave()}
            className="flex-1"
          />
        </Row>
      }
    >
      <Stack gap="md" className="p-4">
        <AppInput
          value={name}
          onChangeText={setName}
          placeholder={t.tagsWorkspace.namePlaceholder}
          variant="filled"
          leadingIcon="hash"
          autoCapitalize="none"
          isAutoFocus
          onSubmitEditing={canSave ? () => void handleSave() : undefined}
        />
        <Stack gap="xs">
          <AppText variant="label" tone="muted">
            {t.projects.colorLabel}
          </AppText>
          <ColorPalettePicker selectedColor={selectedColor} onSelectColor={setSelectedColor} />
        </Stack>
      </Stack>
    </BottomSheetModal>
  );
};

