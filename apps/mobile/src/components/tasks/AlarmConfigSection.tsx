import React, { useEffect, useState } from 'react';
import {
  getAlarmPermissionStatus,
  openExactAlarmSettings,
  openFullScreenIntentSettings,
  requestNotificationPermission,
  triggerTestNativeAlarm,
  type AlarmPermissionStatus,
} from '@/api/alarmManager';
import {
  AppButton,
  AppSwitch,
  AppText,
  Chip,
  Divider,
  ListItem,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';
import { MobileRingtonePickerModal } from './MobileRingtonePickerModal';

const SNOOZE_OPTIONS = [5, 10, 15, 30] as const;

export interface AlarmConfigSectionProps {
  isAlarm: boolean;
  snoozeMinutes: number;
  ringtoneUri: string;
  ringtoneTitle: string;
  onToggleAlarm: (enabled: boolean) => void;
  onChangeSnoozeMinutes: (mins: number) => void;
  onSelectRingtone: (uri: string, title: string) => void;
}

export const AlarmConfigSection: React.FC<AlarmConfigSectionProps> = ({
  isAlarm,
  snoozeMinutes,
  ringtoneUri,
  ringtoneTitle,
  onToggleAlarm,
  onChangeSnoozeMinutes,
  onSelectRingtone,
}) => {
  const t = useAppStrings();
  const [isRingtonePickerOpen, setIsRingtonePickerOpen] = useState(false);
  const [permStatus, setPermStatus] = useState<AlarmPermissionStatus>(() =>
    getAlarmPermissionStatus(),
  );

  useEffect(() => {
    if (isAlarm) {
      setPermStatus(getAlarmPermissionStatus());
    }
  }, [isAlarm]);

  const hasMissingPerms =
    !permStatus.hasNotificationPermission ||
    !permStatus.canScheduleExactAlarms ||
    !permStatus.canUseFullScreenIntent;

  const handleToggle = (next: boolean) => {
    onToggleAlarm(next);
    if (next) {
      void requestNotificationPermission().then(() => {
        setPermStatus(getAlarmPermissionStatus());
      });
    }
  };

  return (
    <Stack gap="sm">
      <ListItem
        title={t.reminders.alarmModeTitle}
        subtitle={t.reminders.alarmModeDesc}
        leftIcon="alarm-clock"
        leftIconTone={isAlarm ? 'warning' : 'muted'}
        rightNode={<AppSwitch value={isAlarm} onValueChange={handleToggle} />}
      />

      {isAlarm ? (
        <Stack gap="sm" className="px-4 pb-2">
          <Stack gap="xs">
            <AppText variant="caption" tone="muted">
              {t.reminders.snoozeDurationLabel}
            </AppText>
            <Row isWrap gap="xs">
              {SNOOZE_OPTIONS.map((mins) => (
                <Chip
                  key={mins}
                  label={t.reminders.snoozeMinutesChip(mins)}
                  isSelected={snoozeMinutes === mins}
                  onPress={() => onChangeSnoozeMinutes(mins)}
                />
              ))}
            </Row>
          </Stack>

          <Divider />

          <ListItem
            title={t.reminders.ringtoneLabel}
            leftIcon="music"
            leftIconTone="primary"
            rightText={ringtoneTitle || t.reminders.ringtoneDefault}
            hasChevron
            className="px-0 py-2"
            onPress={() => setIsRingtonePickerOpen(true)}
          />

          <AppButton
            label={t.reminders.testAlarmAction}
            icon="alarm-clock"
            variant="softPrimary"
            size="sm"
            onPress={() =>
              triggerTestNativeAlarm(t.reminders.testAlarmTitle, ringtoneUri, snoozeMinutes)
            }
          />

          {hasMissingPerms ? (
            <Surface variant="warningSoft" radius="md" padding="sm">
              <Stack gap="xs">
                <AppText variant="caption" weight="semibold" tone="warning">
                  {t.reminders.permissionBannerTitle}
                </AppText>
                <Row isWrap gap="xs">
                  {!permStatus.hasNotificationPermission ? (
                    <AppButton
                      label={t.reminders.permissionNotifAction}
                      variant="outline"
                      size="xs"
                      onPress={() =>
                        void requestNotificationPermission().then(() =>
                          setPermStatus(getAlarmPermissionStatus()),
                        )
                      }
                    />
                  ) : null}
                  {!permStatus.canScheduleExactAlarms ? (
                    <AppButton
                      label={t.reminders.permissionExactAction}
                      variant="outline"
                      size="xs"
                      onPress={openExactAlarmSettings}
                    />
                  ) : null}
                  {!permStatus.canUseFullScreenIntent ? (
                    <AppButton
                      label={t.reminders.permissionFullScreenAction}
                      variant="outline"
                      size="xs"
                      onPress={openFullScreenIntentSettings}
                    />
                  ) : null}
                </Row>
              </Stack>
            </Surface>
          ) : null}
        </Stack>
      ) : null}

      <MobileRingtonePickerModal
        isVisible={isRingtonePickerOpen}
        selectedUri={ringtoneUri}
        onSelect={onSelectRingtone}
        onClose={() => setIsRingtonePickerOpen(false)}
      />
    </Stack>
  );
};
