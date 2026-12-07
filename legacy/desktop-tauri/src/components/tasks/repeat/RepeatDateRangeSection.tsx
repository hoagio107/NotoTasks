import React, { useState } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/utils';
import { formatDateStr } from '@/utils/taskFormatters';
import { TaskDatePickerInline } from '../TaskDatePickerInline';
import type { RepeatConfig } from '@notoplus/tasks';
import type { RepeatCustomFormState } from './RepeatCustomForm';

const TRIGGER_BTN_CLASS =
  'shadow-none w-full justify-start font-normal h-8 px-2 text-foreground data-[state=open]:bg-accent hover:bg-accent active:scale-95';

export function buildRepeatConfigFromFormState(state: RepeatCustomFormState): RepeatConfig {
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
    yearEachDays,
    yearOnTheRows,
    missingDayStrategy,
    excludedDates,
  } = state;

  const config: RepeatConfig = {
    repeatUnit: customUnit,
    repeatInterval: Math.max(1, customInterval),
    startDate: customStart,
    endMode,
    endDate: endMode === 'date' ? customEnd : undefined,
    endOccurrences: endMode === 'occurrences' ? endOccurrences : undefined,
    calendarType,
    excludedDates,
  };

  if (customUnit === 'Day') {
    config.skipWeekends = skipWeekends;
  } else if (customUnit === 'Week') {
    config.selectedWeekDays = selectedWeekDays;
  } else if (customUnit === 'Month') {
    config.monthRepeatMode = monthTab;
    config.missingDayStrategy = missingDayStrategy;
    if (monthTab === 'each') {
      config.selectedMonthDays = monthEachDays;
      config.skipWeekends = skipWeekends;
    } else {
      config.monthOnTheRows = monthOnTheRows;
    }
  } else if (customUnit === 'Year') {
    config.yearRepeatMode = yearTab;
    config.missingDayStrategy = missingDayStrategy;
    if (yearTab === 'each') {
      config.yearEachRows = Object.keys(yearEachDays)
        .map((m) => ({
          id: m,
          month: parseInt(m, 10),
          days: yearEachDays[parseInt(m, 10)] ?? [],
        }))
        .filter((row) => row.days.length > 0);
    } else {
      config.yearOnTheRows = yearOnTheRows;
    }
  }

  return config;
}

interface RepeatDateRangeSectionProps {
  customStart: number;
  endMode: 'never' | 'occurrences' | 'date';
  endOccurrences: number;
  customEnd?: number;
  setState: (patch: Partial<RepeatCustomFormState>) => void;
}

export function RepeatDateRangeSection({
  customStart,
  endMode,
  endOccurrences,
  customEnd,
  setState,
}: RepeatDateRangeSectionProps) {
  const [isFromOpen, setIsFromOpen] = useState(false);
  const [isToOpen, setIsToOpen] = useState(false);
  const [isEndOpen, setIsEndOpen] = useState(false);

  const rowClass = (isActive: boolean) =>
    cn(
      'w-full font-normal px-2 py-1.5 rounded-sm text-sm active:scale-95 cursor-pointer transition-colors',
      isActive
        ? 'bg-accent text-accent-foreground'
        : 'text-foreground hover:bg-accent hover:text-accent-foreground',
    );

  const endSummaryLabel =
    endMode === 'date' && customEnd
      ? formatDateStr(customEnd)
      : endMode === 'occurrences'
        ? `After ${endOccurrences} occurrences`
        : 'Forever';

  return (
    <>
      <Flex align="center" gap="md" className="w-full">
        <Flex direction="col" gap="xs" className="flex-1">
          <Text className="text-sm font-medium text-foreground">From</Text>
          <Popover open={isFromOpen} onOpenChange={setIsFromOpen}>
            <PopoverTrigger asChild>
              <Button variant="outline" className={TRIGGER_BTN_CLASS}>
                {formatDateStr(customStart)}
              </Button>
            </PopoverTrigger>
            <PopoverContent className="w-auto p-2" align="start">
              <TaskDatePickerInline
                value={customStart}
                onChange={(d) => {
                  setState({ customStart: d });
                  setIsFromOpen(false);
                }}
              />
            </PopoverContent>
          </Popover>
        </Flex>

        <Flex direction="col" gap="xs" className="flex-1">
          <Text className="text-sm font-medium text-foreground">To</Text>
          <Popover open={isEndOpen} onOpenChange={setIsEndOpen}>
            <PopoverTrigger asChild>
              <Button variant="outline" className={TRIGGER_BTN_CLASS}>
                <Flex align="center" gap="sm">
                  {endSummaryLabel}
                </Flex>
              </Button>
            </PopoverTrigger>
            <PopoverContent
              className="overflow-y-auto"
              style={{ width: 280, maxHeight: 400 }}
              align="start"
              sideOffset={8}
            >
              <Flex direction="col" className="w-full gap-0.5">
                <Flex
                  align="center"
                  justify="between"
                  className={rowClass(endMode === 'never')}
                  onClick={() => {
                    setState({ endMode: 'never', customEnd: undefined });
                    setIsEndOpen(false);
                  }}
                >
                  <Text className="text-sm">Forever</Text>
                </Flex>
                <Flex align="center" justify="between" className={rowClass(endMode === 'occurrences')}>
                  <Flex
                    align="center"
                    gap="sm"
                    className="flex-1 cursor-pointer"
                    onClick={() => setState({ endMode: 'occurrences' })}
                  >
                    <Text className="text-sm">After</Text>
                    <Input
                      type="number"
                      value={endOccurrences}
                      onChange={(e) =>
                        setState({
                          endMode: 'occurrences',
                          endOccurrences: parseInt(e.target.value, 10) || 1,
                        })
                      }
                      className="w-16 h-7 px-2 py-1 text-xs text-center"
                    />
                    <Text className="text-sm">occurrences</Text>
                  </Flex>
                </Flex>
                <Flex
                  align="center"
                  justify="between"
                  className={rowClass(endMode === 'date')}
                  onClick={() => {
                    setState({ endMode: 'date' });
                    setIsFromOpen(false);
                    setIsToOpen(true);
                    setIsEndOpen(false);
                  }}
                >
                  <Text className="text-sm">
                    On Specific date {endMode === 'date' && customEnd ? `(${formatDateStr(customEnd)})` : ''}
                  </Text>
                </Flex>
              </Flex>
            </PopoverContent>
          </Popover>
        </Flex>
      </Flex>

      <Popover open={isToOpen} onOpenChange={setIsToOpen}>
        <PopoverTrigger asChild>
          <div className="w-full h-px opacity-0 pointer-events-none" />
        </PopoverTrigger>
        <PopoverContent className="w-auto p-2" align="start">
          <TaskDatePickerInline
            value={customEnd ?? Date.now()}
            onChange={(d) => {
              setState({ customEnd: d });
              setIsToOpen(false);
            }}
          />
        </PopoverContent>
      </Popover>
    </>
  );
}
