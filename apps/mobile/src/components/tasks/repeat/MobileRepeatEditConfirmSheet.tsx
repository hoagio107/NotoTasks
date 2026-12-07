import React from 'react';
import { AppButton, AppText, BottomSheetModal, Stack } from '@/components/ui';
import { useAppStrings } from '@/i18n';

export interface MobileRepeatEditConfirmSheetProps {
  isVisible: boolean;
  onClose: () => void;
  onEditInstanceOnly: () => void;
  onEditAllFuture: () => void;
}

export const MobileRepeatEditConfirmSheet: React.FC<MobileRepeatEditConfirmSheetProps> = ({
  isVisible,
  onClose,
  onEditInstanceOnly,
  onEditAllFuture,
}) => {
  const t = useAppStrings();
  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.repeat.editSeriesTitle}
    >
      <Stack gap="md" className="p-4">
        <AppText variant="body" tone="muted">
          {t.repeat.editSeriesMessage}
        </AppText>
        <Stack gap="sm">
          <AppButton
            label={t.repeat.editInstanceOnly}
            variant="primary"
            onPress={onEditInstanceOnly}
          />
          <AppButton
            label={t.repeat.editAllFuture}
            variant="secondary"
            onPress={onEditAllFuture}
          />
        </Stack>
      </Stack>
    </BottomSheetModal>
  );
};

