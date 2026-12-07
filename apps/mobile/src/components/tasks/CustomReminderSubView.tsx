import React, { useState } from 'react';
import { generateId } from '@notoplus/core';
import {
  computeDayClockReminderOffset,
  computeReminderTimestamp,
  formatLocalTime,
  type Reminder,
} from '@notoplus/tasks';
import {
  AppInput,
  AppText,
  Chip,
  ListItem,
  ModalActionFooter,
  NativeTimePicker,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { getCachedAlarmPreferences } from '@/api/alarmPreferences';
import { useMobileLocale } from '@/i18n';

type ReminderUnit = 'Minute' | 'Hour' | 'Day' | 'Week';

const UNIT_MULTIPLIER: Record<ReminderUnit, number> = {
  Minute: 1,
  Hour: 60,
  Day: 1440,
  Week: 10080,
};

const REMINDER_UNITS: ReminderUnit[] = ['Minute', 'Hour', 'Day', 'Week'];

export interface CustomReminderSubViewProps {
  dueDate?: number;
  hasTime?: boolean;
  existingReminders: Reminder[];
  onConfirm: (reminder: Reminder) => void;
  onCancel: () => void;
}

export const CustomReminderSubView: React.FC<CustomReminderSubViewProps> = ({
  dueDate,
  hasTime,
  existingReminders,
  onConfirm,
  onCancel,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const [unit, setUnit] = useState<ReminderUnit>('Minute');
  const [rawValue, setRawValue] = useState('15');
  const [clockHours, setClockHours] = useState(9);
  const [clockMinutes, setClockMinutes] = useState(0);
  const [isClockPickerOpen, setIsClockPickerOpen] = useState(false);

  const parsedNum = Math.max(0, Number.parseInt(rawValue, 10) || 0);
  const isDayOrWeek = unit === 'Day' || unit === 'Week';
  const daysBefore = unit === 'Week' ? parsedNum * 7 : parsedNum;
  const signedOffset = isDayOrWeek
    ? computeDayClockReminderOffset(dueDate, daysBefore, clockHours, clockMinutes)
    : -parsedNum * UNIT_MULTIPLIER[unit];

  const triggerTs = computeReminderTimestamp(dueDate, signedOffset, hasTime);
  const dateStr = triggerTs ? new Date(triggerTs).toLocaleDateString(intlLocale) : undefined;
  const clockDate = new Date(2026, 0, 1, clockHours, clockMinutes, 0, 0);

  const handleConfirm = () => {
    const prefs = getCachedAlarmPreferences();
    const template = existingReminders[0];
    const isConstant = template?.constant ?? false;
    onConfirm({
      id: generateId(),
      type: isConstant ? 'recurring' : 'once',
      time: triggerTs,
      reminderMode: 'relative',
      offsetMinutes: signedOffset,
      constant: isConstant,
      isAlarm: template?.isAlarm ?? prefs.isAlarmDefault,
      snoozeMinutes: template?.snoozeMinutes ?? prefs.defaultSnoozeMinutes,
      ringtonePath: template?.ringtonePath ?? prefs.defaultRingtoneUri,
      status: 'pending',
    });
  };

  return (
    <Stack gap="md" className="p-4">
      <Row isWrap gap="xs">
        {REMINDER_UNITS.map((u) => (
          <Chip
            key={u}
            label={t.reminders.units[u]}
            isSelected={unit === u}
            onPress={() => setUnit(u)}
          />
        ))}
      </Row>

      <Stack gap="xs">
        <AppText variant="label" tone="muted">
          {t.reminders.advanceLabel[unit]}
        </AppText>
        <AppInput
          value={rawValue}
          onChangeText={setRawValue}
          keyboardType="numeric"
          variant="filled"
        />
      </Stack>

      {isDayOrWeek ? (
        <ListItem
          title={t.reminders.clockTimeLabel}
          leftIcon="clock"
          rightText={formatLocalTime(clockDate.getTime())}
          hasChevron
          className="px-0"
          onPress={() => setIsClockPickerOpen(true)}
        />
      ) : null}

      <Surface variant="primarySoft" radius="md" padding="sm">
        <AppText variant="caption" weight="semibold" tone="primary">
          {t.reminders.previewAhead(parsedNum, t.reminders.units[unit])}
        </AppText>
        {triggerTs > 0 && dateStr ? (
          <AppText variant="caption" tone="muted">
            {t.reminders.previewDateTime(formatLocalTime(triggerTs), dateStr)}
          </AppText>
        ) : null}
      </Surface>

      <ModalActionFooter
        cancelLabel={t.common.cancel}
        confirmLabel={t.common.save}
        onCancel={onCancel}
        onConfirm={handleConfirm}
      />

      <NativeTimePicker
        isVisible={isClockPickerOpen}
        value={clockDate}
        onConfirmTime={(picked) => {
          setIsClockPickerOpen(false);
          setClockHours(picked.getHours());
          setClockMinutes(picked.getMinutes());
        }}
        onCancel={() => setIsClockPickerOpen(false)}
      />
    </Stack>
  );
};
