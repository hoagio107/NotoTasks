import React from 'react';
import { PopoverFooter } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectTrigger, SelectValue, SelectContent, SelectItem } from '@/components/ui/select';
import { Checkbox } from '@/components/ui/checkbox';
import { ActionArea } from '@/components/ui/ActionArea';
import { cn } from '@/lib/utils';
import { RepeatPreviewText } from './RepeatPreviewText';
import { RepeatMonthRuleSection, RepeatYearRuleSection } from './RepeatRuleSubTabs';
import { RepeatDateRangeSection, buildRepeatConfigFromFormState } from './RepeatDateRangeSection';
import type { RepeatConfig } from '@notoplus/tasks';

type RepeatUnit = 'Day' | 'Week' | 'Month' | 'Year';

export interface RepeatCustomFormState {
  customUnit: RepeatUnit;
  customInterval: number;
  customStart: number;
  endMode: 'never' | 'occurrences' | 'date';
  endOccurrences: number;
  customEnd?: number;
  calendarType: 'solar' | 'lunar';
  selectedWeekDays: number[];
  skipWeekends: boolean;
  monthTab: 'each' | 'on_the';
  monthEachDays: number[];
  monthOnTheRows: Array<{ id: string; position: number; day: number }>;
  yearTab: 'each' | 'on_the';
  yearEachMonth: number;
  yearEachDays: Record<number, number[]>;
  yearOnTheRows: Array<{ id: string; month: number; position: number; day: number }>;
  missingDayStrategy: 'notify' | 'skip';
  excludedDates?: number[];
}

interface RepeatCustomFormProps extends RepeatCustomFormState {
  onSave: (config: RepeatConfig) => void;
  onCancel: () => void;
  setState: (patch: Partial<RepeatCustomFormState>) => void;
}

const WEEK_DAYS = [
  { l: 'S', v: 0 },
  { l: 'M', v: 1 },
  { l: 'T', v: 2 },
  { l: 'W', v: 3 },
  { l: 'T', v: 4 },
  { l: 'F', v: 5 },
  { l: 'S', v: 6 },
];

export function RepeatCustomForm(props: RepeatCustomFormProps) {
  const {
    customUnit,
    customInterval,
    customStart,
    endMode,
    endOccurrences,
    customEnd,
    calendarType,
    selectedWeekDays,
    skipWeekends,
    monthTab,
    monthEachDays,
    monthOnTheRows,
    yearTab,
    yearEachMonth,
    yearEachDays,
    yearOnTheRows,
    missingDayStrategy,
    onSave,
    onCancel,
    setState,
  } = props;

  const handleSave = () => {
    onSave(buildRepeatConfigFromFormState(props));
  };

  return (
    <Flex direction="col" className="w-full gap-3 px-2 py-1">
      <RepeatDateRangeSection
        customStart={customStart}
        endMode={endMode}
        endOccurrences={endOccurrences}
        customEnd={customEnd}
        setState={setState}
      />

      <Flex align="center" gap="sm">
        <Flex align="center" className="flex-1 gap-2">
          <Text className="text-sm text-foreground">Every</Text>
          <Input
            value={customInterval.toString()}
            onChange={(e) => {
              const v = parseInt(e.target.value, 10);
              if (!Number.isNaN(v) && v > 0) setState({ customInterval: v });
            }}
            className="flex-1 text-right font-medium h-8"
          />
        </Flex>
        <Select value={customUnit} onValueChange={(v: RepeatUnit) => setState({ customUnit: v })}>
          <SelectTrigger className="flex-1 h-8 border-border hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground active:scale-95">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="Day">Day</SelectItem>
            <SelectItem value="Week">Week</SelectItem>
            <SelectItem value="Month">Month</SelectItem>
            <SelectItem value="Year">Year</SelectItem>
          </SelectContent>
        </Select>
      </Flex>

      {customUnit === 'Day' && (
        <Flex align="center" gap="sm" className="mt-1 px-1">
          <Checkbox
            id="day-skip-weekends"
            checked={skipWeekends}
            onCheckedChange={(c) => setState({ skipWeekends: Boolean(c) })}
          />
          <Text
            as="label"
            htmlFor="day-skip-weekends"
            className="text-xs text-foreground font-medium leading-none"
          >
            Skip weekends
          </Text>
        </Flex>
      )}

      {customUnit === 'Week' && (
        <Flex align="center" justify="between" className="px-1 mt-1">
          {WEEK_DAYS.map((day) => {
            const isSelected = selectedWeekDays.includes(day.v);
            return (
              <ActionArea
                key={`week-day-${day.v}`}
                className={cn(
                  'w-8 h-8 rounded-full text-xs font-medium transition-colors flex items-center justify-center',
                  isSelected
                    ? 'bg-primary text-primary-foreground'
                    : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                )}
                onClick={() =>
                  setState({
                    selectedWeekDays: isSelected
                      ? selectedWeekDays.filter((d) => d !== day.v)
                      : [...selectedWeekDays, day.v],
                  })
                }
              >
                {day.l}
              </ActionArea>
            );
          })}
        </Flex>
      )}

      {customUnit === 'Month' && (
        <RepeatMonthRuleSection
          calendarType={calendarType}
          monthTab={monthTab}
          monthEachDays={monthEachDays}
          skipWeekends={skipWeekends}
          monthOnTheRows={monthOnTheRows}
          setState={setState}
        />
      )}

      {customUnit === 'Year' && (
        <RepeatYearRuleSection
          calendarType={calendarType}
          yearTab={yearTab}
          yearEachMonth={yearEachMonth}
          yearEachDays={yearEachDays}
          yearOnTheRows={yearOnTheRows}
          setState={setState}
        />
      )}

      {(customUnit === 'Month' || customUnit === 'Year') && (
        <Flex align="center" justify="between" className="px-1 mt-2 mb-1 bg-muted/50 p-2 rounded-md">
          <Text className="text-sm text-foreground whitespace-nowrap">If day missing:</Text>
          <Select
            value={missingDayStrategy}
            onValueChange={(v: 'notify' | 'skip') => setState({ missingDayStrategy: v })}
          >
            <SelectTrigger className="w-40 h-8 bg-transparent border-border hover:bg-muted data-[state=open]:bg-accent data-[state=open]:text-accent-foreground active:scale-95">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="skip">Skip Occurrence</SelectItem>
              <SelectItem value="notify">Last day of month</SelectItem>
            </SelectContent>
          </Select>
        </Flex>
      )}

      <RepeatPreviewText
        customInterval={customInterval}
        customUnit={customUnit}
        selectedWeekDays={selectedWeekDays}
        skipWeekends={skipWeekends}
        monthTab={monthTab}
        monthEachDays={monthEachDays}
        monthOnTheRows={monthOnTheRows}
        yearTab={yearTab}
        yearOnTheRows={yearOnTheRows}
        endMode={endMode}
        endOccurrences={endOccurrences}
        customEnd={customEnd}
      />

      <PopoverFooter>
        <Button variant="outline" size="sm" onClick={onCancel}>
          Cancel
        </Button>
        <Button size="sm" onClick={handleSave}>
          Save
        </Button>
      </PopoverFooter>
    </Flex>
  );
}
