/**
 * RepeatPresetList.tsx
 *
 * The "main" view of TaskRepeatPopover — shows preset options and a
 * "Custom" entry to switch to the custom form.
 */
import React from 'react';
import { IconCheck } from '@tabler/icons-react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import type { RepeatConfig } from '@notoplus/tasks';

interface RepeatPreset {
  label: string;
  unit: string;
  config: Partial<RepeatConfig>;
}

interface RepeatPresetListProps {
  repeatConfig?: RepeatConfig;
  scheduledDate?: number;
  onSelect: (config?: RepeatConfig) => void;
  onCustom: () => void;
}

export function RepeatPresetList({ repeatConfig, scheduledDate, onSelect, onCustom }: RepeatPresetListProps) {
  const d = new Date(scheduledDate ?? Date.now());
  const dayOfWeek = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'][d.getDay()];
  const dayOfMonth = d.getDate();
  const monthName = d.toLocaleString('default', { month: 'short' });
  const ordinal = ['st','nd','rd'][((dayOfMonth+90)%100-10)%10-1] || 'th';

  const presets: RepeatPreset[] = [
    { label: 'Daily', unit: 'Day', config: { repeatUnit: 'Day', repeatInterval: 1 } },
    { label: `Weekly (${dayOfWeek})`, unit: 'Week', config: { repeatUnit: 'Week', repeatInterval: 1, selectedWeekDays: [d.getDay()] } },
    { label: `Monthly (${dayOfMonth}${ordinal})`, unit: 'Month', config: { repeatUnit: 'Month', repeatInterval: 1, monthRepeatMode: 'each', selectedMonthDays: [dayOfMonth] } },
    { label: `Yearly (${monthName} ${dayOfMonth})`, unit: 'Year', config: { repeatUnit: 'Year', repeatInterval: 1, yearRepeatMode: 'each', yearEachRows: [{ id: '1', month: d.getMonth() + 1, days: [dayOfMonth] }] } },
    { label: 'Every Weekday (Mon - Fri)', unit: 'Week', config: { repeatUnit: 'Week', repeatInterval: 1, selectedWeekDays: [1,2,3,4,5] } },
  ];

  const rowClass = "w-full font-normal hover:bg-muted text-foreground px-2 py-1.5 rounded-sm text-sm active:scale-95 cursor-pointer transition-colors";

  return (
    <Flex direction="col" className="w-full gap-0.5">
      {/* Does not repeat */}
      <Flex align="center" justify="between" className={rowClass} onClick={() => onSelect(undefined)}>
        <Text className="text-sm">Does not repeat</Text>
        {!repeatConfig && <Box className="text-primary leading-none flex items-center justify-center"><IconCheck className="w-4 h-4" /></Box>}
      </Flex>

      {/* Presets */}
      {presets.map((preset) => {
        const isSelected =
          repeatConfig?.repeatUnit === preset.config.repeatUnit &&
          repeatConfig?.repeatInterval === preset.config.repeatInterval &&
          (!preset.config.selectedWeekDays || JSON.stringify(preset.config.selectedWeekDays) === JSON.stringify(repeatConfig?.selectedWeekDays)) &&
          (!preset.config.selectedMonthDays || JSON.stringify(preset.config.selectedMonthDays) === JSON.stringify(repeatConfig?.selectedMonthDays));

        return (
          <Flex
            key={preset.label}
            align="center"
            justify="between"
            className={rowClass}
            onClick={() => onSelect(preset.config as RepeatConfig)}
          >
            <Text className="text-sm">{preset.label}</Text>
            {isSelected && <Box className="text-primary leading-none flex items-center justify-center"><IconCheck className="w-4 h-4" /></Box>}
          </Flex>
        );
      })}

      <Box className="w-full -mx-2.5 h-px bg-border my-1" />

      {/* Custom */}
      <Flex align="center" justify="between" className={rowClass} onClick={onCustom}>
        <Text className="text-sm">Custom</Text>
      </Flex>
    </Flex>
  );
}
