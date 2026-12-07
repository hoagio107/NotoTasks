import React from 'react';
import {
  AppButton,
  AppIcon,
  AppText,
  BottomSheetModal,
  Stack,
  Surface,
} from '@/components/ui';
import type { ActiveRingingAlarm } from '@/hooks/useForegroundAlarmMonitor';
import { useAppStrings } from '@/i18n';

export interface MobileAlarmRingingModalProps {
  alarm: ActiveRingingAlarm | null;
  onSnooze: () => void;
  onDismiss: () => void;
}

export const MobileAlarmRingingModal: React.FC<MobileAlarmRingingModalProps> = ({
  alarm,
  onSnooze,
  onDismiss,
}) => {
  const t = useAppStrings();
  return (
    <BottomSheetModal
      isVisible={Boolean(alarm)}
      onClose={onDismiss}
      variant="dialog"
      isKeyboardAvoiding={false}
    >
      <Stack gap="md" className="p-5 items-center">
        <Surface variant="warningSoft" radius="full" className="p-4">
          <AppIcon name="alarm-clock" size="xl" tone="warning" />
        </Surface>
        <AppText variant="caption" weight="semibold" tone="muted" align="center">
          {t.reminders.ringingTitle}
        </AppText>
        <AppText variant="heading" weight="bold" align="center">
          {alarm?.taskTitle ?? ''}
        </AppText>
        <Stack gap="sm" className="w-full pt-2">
          <AppButton
            label={t.reminders.stopAction}
            variant="destructive"
            size="lg"
            icon="bell"
            isFullWidth
            onPress={onDismiss}
          />
          <AppButton
            label={t.reminders.snoozeAction(alarm?.snoozeMinutes ?? 5)}
            variant="secondary"
            size="md"
            icon="clock"
            isFullWidth
            onPress={onSnooze}
          />
        </Stack>
      </Stack>
    </BottomSheetModal>
  );
};

