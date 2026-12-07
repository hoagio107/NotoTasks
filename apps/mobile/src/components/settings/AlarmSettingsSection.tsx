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
  DEFAULT_ALARM_PREFERENCES,
  loadAlarmPreferences,
  saveAlarmPreferences,
  type AlarmPreferences,
} from '@/api/alarmPreferences';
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
import { MobileRingtonePickerModal } from '@/components/tasks/MobileRingtonePickerModal';
import { useAppStrings } from '@/i18n';

const SNOOZE_OPTIONS = [5, 10, 15, 30] as const;

export const AlarmSettingsSection: React.FC = () => {
  const t = useAppStrings();
  const [prefs, setPrefs] = useState<AlarmPreferences>(DEFAULT_ALARM_PREFERENCES);
  const [isRingtoneOpen, setIsRingtoneOpen] = useState(false);
  const [permStatus, setPermStatus] = useState<AlarmPermissionStatus>(() =>
    getAlarmPermissionStatus(),
  );

  useEffect(() => {
    void loadAlarmPreferences().then(setPrefs);
    setPermStatus(getAlarmPermissionStatus());
  }, []);

  const updatePrefs = (patch: Partial<AlarmPreferences>) => {
    void saveAlarmPreferences(patch).then(setPrefs);
  };

  const hasMissingPerms =
    !permStatus.hasNotificationPermission ||
    !permStatus.canScheduleExactAlarms ||
    !permStatus.canUseFullScreenIntent;

  return (
    <Stack gap="xs" className="py-2">
      <ListItem
        title={t.settings.alarmDefaultTitle}
        subtitle={t.settings.alarmDefaultSubtitle}
        leftIcon="alarm-clock"
        leftIconTone={prefs.isAlarmDefault ? 'warning' : 'muted'}
        rightNode={
          <AppSwitch
            value={prefs.isAlarmDefault}
            onValueChange={(val) => {
              updatePrefs({ isAlarmDefault: val });
              if (val) {
                void requestNotificationPermission().then(() =>
                  setPermStatus(getAlarmPermissionStatus()),
                );
              }
            }}
          />
        }
      />

      <Divider inset="md" />

      <ListItem
        title={t.reminders.ringtoneLabel}
        leftIcon="music"
        leftIconTone="primary"
        rightText={prefs.defaultRingtoneTitle || t.reminders.ringtoneDefault}
        hasChevron
        onPress={() => setIsRingtoneOpen(true)}
      />

      <Stack gap="xs" className="px-4 py-2">
        <AppText variant="caption" tone="muted">
          {t.reminders.snoozeDurationLabel}
        </AppText>
        <Row isWrap gap="xs">
          {SNOOZE_OPTIONS.map((mins) => (
            <Chip
              key={mins}
              label={t.reminders.snoozeMinutesChip(mins)}
              isSelected={prefs.defaultSnoozeMinutes === mins}
              onPress={() => updatePrefs({ defaultSnoozeMinutes: mins })}
            />
          ))}
        </Row>
      </Stack>

      <Stack gap="sm" className="px-4 py-2">
        <AppButton
          label={t.reminders.testAlarmAction}
          icon="alarm-clock"
          variant="softPrimary"
          size="sm"
          onPress={() =>
            triggerTestNativeAlarm(
              t.reminders.testAlarmTitle,
              prefs.defaultRingtoneUri,
              prefs.defaultSnoozeMinutes,
            )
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
        ) : (
          <Row gap="xs">
            <AppText variant="caption" tone="success">
              {t.settings.alarmReadyStatus}
            </AppText>
          </Row>
        )}
      </Stack>

      <MobileRingtonePickerModal
        isVisible={isRingtoneOpen}
        selectedUri={prefs.defaultRingtoneUri}
        onSelect={(uri, title) =>
          updatePrefs({ defaultRingtoneUri: uri, defaultRingtoneTitle: title })
        }
        onClose={() => setIsRingtoneOpen(false)}
      />
    </Stack>
  );
};
