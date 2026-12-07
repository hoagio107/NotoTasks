/**
 * RepeatPreviewText.tsx
 *
 * Generates a human-readable summary of the configured custom repeat rule.
 */
import React from 'react';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { formatDateStr } from '@/utils/taskFormatters';

const POS_NAMES: Record<string, string> = {
  '1': 'First',
  '2': 'Second',
  '3': 'Third',
  '4': 'Fourth',
  '5': 'Fifth',
  '-1': 'Last',
};

const DAY_NAMES: Record<string, string> = {
  '0': 'Sun',
  '1': 'Mon',
  '2': 'Tue',
  '3': 'Wed',
  '4': 'Thu',
  '5': 'Fri',
  '6': 'Sat',
};

const WEEKDAY_SHORT = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

const MONTH_NAMES = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
];

interface RepeatPreviewTextProps {
  customInterval: number;
  customUnit: 'Day' | 'Week' | 'Month' | 'Year';
  selectedWeekDays: number[];
  skipWeekends?: boolean;
  monthTab: 'each' | 'on_the';
  monthEachDays: number[];
  monthOnTheRows: Array<{ id: string; position: number; day: number }>;
  yearTab: 'each' | 'on_the';
  yearOnTheRows: Array<{ id: string; month: number; position: number; day: number }>;
  endMode: 'never' | 'occurrences' | 'date';
  endOccurrences: number;
  customEnd?: number;
}

function getMonthClause(
  monthTab: 'each' | 'on_the',
  monthEachDays: number[],
  monthOnTheRows: Array<{ id: string; position: number; day: number }>,
  skipWeekends?: boolean,
): string[] {
  if (monthTab === 'each' && monthEachDays.length > 0) {
    const dayStr = `on day ${[...monthEachDays].sort((a, b) => a - b).join(', ')}`;
    return skipWeekends ? [dayStr, '(skip weekends)'] : [dayStr];
  }
  if (monthTab === 'on_the' && monthOnTheRows.length > 0) {
    const desc = monthOnTheRows
      .map((r) => `${POS_NAMES[r.position.toString()]} ${DAY_NAMES[r.day.toString()]}`)
      .join(', ');
    return [`on the ${desc}`];
  }
  return [];
}

function getYearClause(
  yearTab: 'each' | 'on_the',
  yearOnTheRows: Array<{ id: string; month: number; position: number; day: number }>,
): string[] {
  if (yearTab === 'each') {
    return ['in selected months'];
  }
  if (yearOnTheRows.length > 0) {
    const desc = yearOnTheRows
      .map(
        (r) =>
          `${POS_NAMES[r.position.toString()]} ${DAY_NAMES[r.day.toString()]} of ${MONTH_NAMES[r.month - 1]}`,
      )
      .join('; ');
    return [`on the ${desc}`];
  }
  return [];
}

function getUnitDetailParts(props: RepeatPreviewTextProps): string[] {
  const { customUnit, selectedWeekDays, skipWeekends, monthTab, monthEachDays, monthOnTheRows, yearTab, yearOnTheRows } =
    props;
  if (customUnit === 'Day') {
    return skipWeekends ? ['(weekdays only)'] : [];
  }
  if (customUnit === 'Week') {
    if (selectedWeekDays.length === 0) return [];
    const sorted = [...selectedWeekDays].sort((a, b) => a - b);
    return [`on ${sorted.map((d) => WEEKDAY_SHORT[d]).join(', ')}`];
  }
  if (customUnit === 'Month') {
    return getMonthClause(monthTab, monthEachDays, monthOnTheRows, skipWeekends);
  }
  return getYearClause(yearTab, yearOnTheRows);
}

function getEndClause(
  endMode: 'never' | 'occurrences' | 'date',
  endOccurrences: number,
  customEnd?: number,
): string[] {
  if (endMode === 'date' && customEnd) {
    return [`, until ${formatDateStr(customEnd)}`];
  }
  if (endMode === 'occurrences') {
    return [`, for ${endOccurrences} occurrence${endOccurrences > 1 ? 's' : ''}`];
  }
  return [];
}

export function RepeatPreviewText(props: RepeatPreviewTextProps) {
  const { customInterval, customUnit, endMode, endOccurrences, customEnd } = props;
  const header = `Repeats every ${customInterval} ${customUnit.toLowerCase()}${customInterval > 1 ? 's' : ''}`;
  const parts = [header, ...getUnitDetailParts(props), ...getEndClause(endMode, endOccurrences, customEnd)];

  return (
    <Box className="bg-muted/50 p-3 rounded-lg border border-border/50">
      <Text className="block text-sm font-medium text-foreground-solid leading-relaxed">
        {parts.join(' ')}
      </Text>
    </Box>
  );
}
