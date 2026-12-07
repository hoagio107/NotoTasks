import React from 'react';
import type { RepeatConfig } from '@notoplus/tasks';
import { AppSwitch, Divider, ListItem, Stack } from '@/components/ui';
import { STRINGS, useAppStrings } from '@/i18n';

interface RepeatPresetItem {
  id: string;
  label: string;
  config?: RepeatConfig;
}

function isSameNumberArray(a?: number[], b?: number[]): boolean {
  if (!a && !b) return true;
  if (!a || !b || a.length !== b.length) return false;
  const sortedA = [...a].sort((x, y) => x - y);
  const sortedB = [...b].sort((x, y) => x - y);
  return sortedA.every((val, idx) => val === sortedB[idx]);
}

function isPresetSelected(preset: RepeatPresetItem, current?: RepeatConfig): boolean {
  if (!preset.config) return !current;
  if (!current) return false;
  if (current.repeatUnit !== preset.config.repeatUnit) return false;
  if (current.repeatInterval !== preset.config.repeatInterval) return false;
  if (preset.config.selectedWeekDays && !isSameNumberArray(current.selectedWeekDays, preset.config.selectedWeekDays)) {
    return false;
  }
  if (preset.config.selectedMonthDays && !isSameNumberArray(current.selectedMonthDays, preset.config.selectedMonthDays)) {
    return false;
  }
  return true;
}

export function buildSmartRepeatPresets(anchorTs?: number): RepeatPresetItem[] {
  const date = new Date(anchorTs ?? Date.now());
  const weekdayIdx = date.getDay();
  const dayName = STRINGS.calendar.weekdaysFull[weekdayIdx] ?? '';
  const dayNum = date.getDate();
  const monthNum = date.getMonth() + 1;

  return [
    { id: 'none', label: STRINGS.repeat.none, config: undefined },
    {
      id: 'daily',
      label: STRINGS.repeat.daily,
      config: { repeatUnit: 'Day', repeatInterval: 1, endMode: 'never' },
    },
    {
      id: 'weekly',
      label: STRINGS.repeat.weeklyOn(dayName),
      config: {
        repeatUnit: 'Week',
        repeatInterval: 1,
        selectedWeekDays: [weekdayIdx],
        endMode: 'never',
      },
    },
    {
      id: 'monthly',
      label: STRINGS.repeat.monthlyOn(dayNum),
      config: {
        repeatUnit: 'Month',
        repeatInterval: 1,
        monthRepeatMode: 'each',
        selectedMonthDays: [dayNum],
        endMode: 'never',
      },
    },
    {
      id: 'yearly',
      label: STRINGS.repeat.yearlyOn(dayNum, monthNum),
      config: {
        repeatUnit: 'Year',
        repeatInterval: 1,
        yearRepeatMode: 'each',
        yearEachRows: [{ id: '1', month: monthNum, days: [dayNum] }],
        endMode: 'never',
      },
    },
    {
      id: 'weekdays',
      label: STRINGS.repeat.weekdays,
      config: {
        repeatUnit: 'Week',
        repeatInterval: 1,
        selectedWeekDays: [1, 2, 3, 4, 5],
        endMode: 'never',
      },
    },
  ];
}

export interface RepeatSubViewProps {
  repeatConfig?: RepeatConfig;
  scheduledDate?: number;
  onSelect: (config?: RepeatConfig) => void;
  onOpenCustomRepeat?: () => void;
}

export const RepeatSubView: React.FC<RepeatSubViewProps> = ({
  repeatConfig,
  scheduledDate,
  onSelect,
  onOpenCustomRepeat,
}) => {
  const t = useAppStrings();
  const calendarType = repeatConfig?.calendarType ?? 'solar';
  const isLunar = calendarType === 'lunar';
  const presets = buildSmartRepeatPresets(scheduledDate);

  return (
    <Stack gap="sm" className="py-1">
      <Stack>
        {presets.map((preset, idx) => (
          <React.Fragment key={preset.id}>
            {idx > 0 ? <Divider inset="md" /> : null}
            <ListItem
              title={preset.label}
              isSelected={isPresetSelected(preset, repeatConfig)}
              onPress={() =>
                onSelect(
                  preset.config
                    ? { ...preset.config, startDate: scheduledDate ?? Date.now(), calendarType }
                    : undefined,
                )
              }
            />
          </React.Fragment>
        ))}
        {onOpenCustomRepeat ? (
          <>
            <Divider inset="md" />
            <ListItem
              title={t.repeat.customOption}
              leftIcon="sliders"
              leftIconTone="primary"
              hasChevron
              onPress={onOpenCustomRepeat}
            />
          </>
        ) : null}
      </Stack>

      {repeatConfig ? (
        <>
          <Divider inset="md" />
          <ListItem
            title={t.datePicker.lunarMode}
            leftIcon="moon"
            leftIconTone={isLunar ? 'primary' : 'muted'}
            rightNode={
              <AppSwitch
                value={isLunar}
                onValueChange={(nextLunar) =>
                  onSelect({ ...repeatConfig, calendarType: nextLunar ? 'lunar' : 'solar' })
                }
              />
            }
          />
        </>
      ) : null}
    </Stack>
  );
};
