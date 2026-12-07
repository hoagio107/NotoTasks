import React, { useMemo, useState } from 'react';
import { generateId } from '@notoplus/core';
import {
  DEFAULT_REMINDER_MORNING_MINUTES,
  computeReminderTimestamp,
  formatLocalTime,
  hasExplicitTime,
  normalizeSignedReminderOffset,
  type Reminder,
} from '@notoplus/tasks';
import { AppSwitch, Divider, ListItem, Stack } from '@/components/ui';
import { getCachedAlarmPreferences } from '@/api/alarmPreferences';
import {
  DATE_ONLY_REMINDER_PRESETS,
  SNOOZE_DEFAULT_MINUTES,
  TIMED_REMINDER_PRESETS,
} from '@/constants/tasks';
import { useMobileLocale, type AppStrings } from '@/i18n';
import { AlarmConfigSection } from './AlarmConfigSection';

export { RepeatSubView, type RepeatSubViewProps } from './RepeatDurationSubViews';
export { DurationSubView, type DurationSubViewProps } from './DurationSubView';
export {
  CustomReminderSubView,
  type CustomReminderSubViewProps,
} from './CustomReminderSubView';

function formatCustomReminderTitle(
  reminder: Reminder,
  dueDate: number | undefined,
  intlLocale: 'vi-VN' | 'en-US',
  t: AppStrings,
): string {
  if (reminder.reminderMode === 'relative') {
    const mins = Math.abs(normalizeSignedReminderOffset(reminder, dueDate));
    if (mins >= 10080 && mins % 10080 === 0) {
      return t.reminders.customItemPrefix(
        t.reminders.previewAhead(mins / 10080, t.reminders.units.Week),
      );
    }
    if (mins >= 1440 && mins % 1440 === 0) {
      return t.reminders.customItemPrefix(
        t.reminders.previewAhead(mins / 1440, t.reminders.units.Day),
      );
    }
    if (mins >= 60 && mins % 60 === 0) {
      return t.reminders.customItemPrefix(
        t.reminders.previewAhead(mins / 60, t.reminders.units.Hour),
      );
    }
    return t.reminders.customItemPrefix(t.reminders.previewAhead(mins, t.reminders.units.Minute));
  }
  const dt = new Date(reminder.time ?? 0);
  const datePart = dt.toLocaleDateString(intlLocale);
  return t.reminders.customItemPrefix(`${datePart} · ${formatLocalTime(dt.getTime())}`);
}

export interface ReminderSubViewProps {
  reminders: Reminder[];
  dueDate?: number;
  hasTime?: boolean;
  onChangeReminders: (reminders: Reminder[]) => void;
  onOpenCustom: () => void;
}

export const ReminderSubView: React.FC<ReminderSubViewProps> = ({
  reminders,
  dueDate,
  hasTime,
  onChangeReminders,
  onOpenCustom,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const prefs = getCachedAlarmPreferences();
  const [ringtoneTitle, setRingtoneTitle] = useState<string>(prefs.defaultRingtoneTitle);

  const hasClockTime = hasTime ?? hasExplicitTime(dueDate);
  const presets = hasClockTime ? TIMED_REMINDER_PRESETS : DATE_ONLY_REMINDER_PRESETS;
  const presetOffsets = useMemo(() => new Set(presets.map((p) => p.minutes)), [presets]);

  const isConstant = reminders[0]?.constant ?? false;
  const isAlarm = reminders.length > 0 ? Boolean(reminders[0]?.isAlarm) : prefs.isAlarmDefault;
  const snoozeMinutes =
    reminders[0]?.snoozeMinutes ?? prefs.defaultSnoozeMinutes ?? SNOOZE_DEFAULT_MINUTES;
  const ringtoneUri = reminders[0]?.ringtonePath ?? prefs.defaultRingtoneUri;

  const customReminders = useMemo(
    () =>
      reminders.filter(
        (r) =>
          r.reminderMode !== 'relative' ||
          !presetOffsets.has(normalizeSignedReminderOffset(r, dueDate)),
      ),
    [reminders, presetOffsets, dueDate],
  );

  const buildReminder = (offsetMinutes: number, alarmOverride?: boolean): Reminder => ({
    id: generateId(),
    type: isConstant ? 'recurring' : 'once',
    time: computeReminderTimestamp(dueDate, offsetMinutes, hasClockTime),
    reminderMode: 'relative',
    offsetMinutes,
    constant: isConstant,
    isAlarm: alarmOverride ?? isAlarm,
    snoozeMinutes,
    ringtonePath: ringtoneUri,
    status: 'pending',
  });

  const togglePreset = (minutes: number) => {
    const hasExisting = reminders.some(
      (r) => r.reminderMode === 'relative' && normalizeSignedReminderOffset(r, dueDate) === minutes,
    );
    if (hasExisting) {
      onChangeReminders(
        reminders.filter(
          (r) =>
            !(r.reminderMode === 'relative' && normalizeSignedReminderOffset(r, dueDate) === minutes),
        ),
      );
      return;
    }
    onChangeReminders([...reminders, buildReminder(minutes)]);
  };

  const handleToggleAlarm = (enabled: boolean) => {
    if (reminders.length === 0 && enabled) {
      const defaultOffset = hasClockTime ? 0 : DEFAULT_REMINDER_MORNING_MINUTES;
      onChangeReminders([buildReminder(defaultOffset, true)]);
      return;
    }
    onChangeReminders(reminders.map((r) => ({ ...r, isAlarm: enabled })));
  };

  return (
    <Stack gap="sm" className="py-1">
      <Stack>
        {presets.map((preset, idx) => {
          const isSelected = reminders.some(
            (r) =>
              r.reminderMode === 'relative' &&
              normalizeSignedReminderOffset(r, dueDate) === preset.minutes,
          );
          return (
            <React.Fragment key={preset.minutes}>
              {idx > 0 ? <Divider inset="md" /> : null}
              <ListItem
                title={preset.label}
                isSelected={isSelected}
                onPress={() => togglePreset(preset.minutes)}
              />
            </React.Fragment>
          );
        })}

        {customReminders.map((rem) => (
          <React.Fragment key={rem.id}>
            <Divider inset="md" />
            <ListItem
              title={formatCustomReminderTitle(rem, dueDate, intlLocale, t)}
              isSelected
              onPress={() => onChangeReminders(reminders.filter((r) => r.id !== rem.id))}
            />
          </React.Fragment>
        ))}

        <Divider inset="md" />
        <ListItem
          title={t.reminders.customTimeItem}
          leftIcon="sliders"
          leftIconTone="primary"
          hasChevron
          onPress={onOpenCustom}
        />
      </Stack>

      <Divider inset="md" />
      <ListItem
        title={t.reminders.constantTitle}
        subtitle={t.reminders.constantDesc}
        rightNode={
          <AppSwitch
            value={isConstant}
            onValueChange={(val) =>
              onChangeReminders(
                reminders.map((r) => ({ ...r, constant: val, type: val ? 'recurring' : 'once' })),
              )
            }
          />
        }
      />

      <Divider inset="md" />
      <AlarmConfigSection
        isAlarm={isAlarm && reminders.length > 0}
        snoozeMinutes={snoozeMinutes}
        ringtoneUri={ringtoneUri}
        ringtoneTitle={ringtoneTitle}
        onToggleAlarm={handleToggleAlarm}
        onChangeSnoozeMinutes={(mins) =>
          onChangeReminders(reminders.map((r) => ({ ...r, snoozeMinutes: mins })))
        }
        onSelectRingtone={(uri, title) => {
          setRingtoneTitle(title);
          onChangeReminders(reminders.map((r) => ({ ...r, ringtonePath: uri })));
        }}
      />
    </Stack>
  );
};
