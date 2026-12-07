import React, { useEffect, useState } from 'react';
import type { Project } from '@notoplus/tasks';
import {
  AppButton,
  AppInput,
  AppText,
  BottomSheetModal,
  Chip,
  ColorPalettePicker,
  Row,
  Stack,
  type AppIconName,
} from '@/components/ui';
import { PROJECT_ICON_OPTIONS, type ProjectIconOption } from '@/constants/tasks';
import { COLOR_SWATCH_PALETTE, resolveProjectColor } from '@/constants/theme';
import { useAppStrings } from '@/i18n';

export function resolveProjectIcon(icon?: string): ProjectIconOption {
  if (icon && (PROJECT_ICON_OPTIONS as readonly string[]).includes(icon)) {
    return icon as ProjectIconOption;
  }
  return 'folder';
}

export interface MobileProjectFormModalProps {
  isVisible: boolean;
  editingProject?: Project | null;
  onClose: () => void;
  onSubmit: (payload: { name: string; colorClass: string; icon: string }) => Promise<void> | void;
}

export const MobileProjectFormModal: React.FC<MobileProjectFormModalProps> = ({
  isVisible,
  editingProject,
  onClose,
  onSubmit,
}) => {
  const t = useAppStrings();
  const [name, setName] = useState('');
  const [selectedColor, setSelectedColor] = useState<string>(COLOR_SWATCH_PALETTE[0]);
  const [selectedIcon, setSelectedIcon] = useState<ProjectIconOption>('folder');

  useEffect(() => {
    if (!isVisible) return;
    if (editingProject) {
      setName(editingProject.name);
      setSelectedColor(resolveProjectColor(editingProject.colorClass));
      setSelectedIcon(resolveProjectIcon(editingProject.icon));
    } else {
      setName('');
      setSelectedColor(COLOR_SWATCH_PALETTE[0]);
      setSelectedIcon('folder');
    }
  }, [isVisible, editingProject]);

  const canSave = name.trim().length > 0;

  const handleSave = async () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    await onSubmit({
      name: trimmed,
      colorClass: selectedColor,
      icon: selectedIcon,
    });
    onClose();
  };

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={editingProject ? t.projects.editProject : t.projects.newProject}
      isScrollable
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
          placeholder={t.projects.namePlaceholder}
          variant="filled"
          leadingIcon={selectedIcon as AppIconName}
          isAutoFocus
          onSubmitEditing={canSave ? () => void handleSave() : undefined}
        />

        <Stack gap="xs">
          <AppText variant="label" tone="muted">
            {t.projects.colorLabel}
          </AppText>
          <ColorPalettePicker selectedColor={selectedColor} onSelectColor={setSelectedColor} />
        </Stack>

        <Stack gap="xs">
          <AppText variant="label" tone="muted">
            {t.projects.iconLabel}
          </AppText>
          <Row isWrap gap="xs">
            {PROJECT_ICON_OPTIONS.map((iconName) => (
              <Chip
                key={iconName}
                label={t.projects.iconNames[iconName]}
                icon={iconName}
                isSelected={selectedIcon === iconName}
                onPress={() => setSelectedIcon(iconName)}
              />
            ))}
          </Row>
        </Stack>
      </Stack>
    </BottomSheetModal>
  );
};
