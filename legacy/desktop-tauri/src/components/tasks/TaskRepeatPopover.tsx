/**
 * TaskRepeatPopover.tsx
 *
 * Shell component for the repeat configuration popover.
 * Manages view state (main / custom) and passes custom form state
 * down to RepeatCustomForm.
 */
import React, { useState, useEffect } from 'react';
import { IconChevronLeft } from '@tabler/icons-react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import type { RepeatConfig } from '@notoplus/tasks';
import { RepeatPresetList } from './repeat/RepeatPresetList';
import { RepeatCustomForm, type RepeatCustomFormState } from './repeat/RepeatCustomForm';

interface TaskRepeatPopoverProps {
  open: boolean;
  repeatConfig?: RepeatConfig;
  scheduledDate?: number;
  onChange: (config?: RepeatConfig) => void;
  onOpenChange: (open: boolean) => void;
  children?: React.ReactNode;
}

function buildInitialState(scheduledDate?: number): RepeatCustomFormState {
  const startTs = scheduledDate ?? Date.now();
  const d = new Date(startTs);
  return {
    customUnit: 'Day',
    customInterval: 1,
    customStart: startTs,
    endMode: 'never',
    endOccurrences: 1,
    customEnd: undefined,
    calendarType: 'solar',
    selectedWeekDays: [],
    skipWeekends: false,
    monthTab: 'each',
    monthEachDays: [],
    monthOnTheRows: [{ id: '1', position: 1, day: d.getDay() }],
    yearTab: 'each',
    yearEachMonth: d.getMonth(),
    yearEachDays: {},
    yearOnTheRows: [{ id: '1', month: d.getMonth() + 1, position: 1, day: d.getDay() }],
    missingDayStrategy: 'skip',
    excludedDates: undefined,
  };
}

function getMonthSyncPatch(
  config: RepeatConfig,
  fallbackDate: Date,
): Partial<RepeatCustomFormState> {
  const monthRows = config.monthOnTheRows;
  return {
    monthTab: config.monthRepeatMode === 'on_the' ? 'on_the' : 'each',
    monthEachDays: config.selectedMonthDays ?? [],
    monthOnTheRows:
      monthRows && monthRows.length > 0
        ? monthRows
        : [{ id: '1', position: 1, day: fallbackDate.getDay() }],
  };
}

function getYearSyncPatch(
  config: RepeatConfig,
  fallbackDate: Date,
): Partial<RepeatCustomFormState> {
  const yearRows = config.yearOnTheRows;
  const patch: Partial<RepeatCustomFormState> = {
    yearTab: config.yearRepeatMode === 'on_the' ? 'on_the' : 'each',
    yearOnTheRows:
      yearRows && yearRows.length > 0
        ? yearRows
        : [{ id: '1', month: fallbackDate.getMonth() + 1, position: 1, day: fallbackDate.getDay() }],
  };

  if (config.yearEachRows) {
    const yd: Record<number, number[]> = {};
    for (const r of config.yearEachRows) {
      yd[r.month] = r.days;
    }
    patch.yearEachDays = yd;
    if (config.yearEachRows.length > 0) {
      patch.yearEachMonth = config.yearEachRows[0].month - 1;
    }
  }
  return patch;
}

function syncStateFromConfig(
  config: RepeatConfig,
  scheduledDate?: number,
): Partial<RepeatCustomFormState> {
  const resolvedStart = config.startDate ?? scheduledDate ?? Date.now();
  const fallbackDate = new Date(resolvedStart);
  return {
    customUnit: config.repeatUnit,
    customInterval: config.repeatInterval,
    customStart: resolvedStart,
    endMode: config.endMode ?? 'never',
    endOccurrences: config.endOccurrences ?? 1,
    customEnd: config.endMode === 'date' ? config.endDate : undefined,
    calendarType: config.calendarType ?? 'solar',
    selectedWeekDays: config.selectedWeekDays ?? [],
    skipWeekends: config.skipWeekends ?? false,
    missingDayStrategy: config.missingDayStrategy ?? 'skip',
    excludedDates: config.excludedDates,
    ...getMonthSyncPatch(config, fallbackDate),
    ...getYearSyncPatch(config, fallbackDate),
  };
}

export function TaskRepeatPopover({
  open,
  repeatConfig,
  scheduledDate,
  onChange,
  onOpenChange,
  children,
}: TaskRepeatPopoverProps) {
  const [view, setView] = useState<'main' | 'custom'>('main');
  const [formState, setFormState] = useState<RepeatCustomFormState>(() =>
    buildInitialState(scheduledDate),
  );

  useEffect(() => {
    if (open) setView('main');
  }, [open]);

  useEffect(() => {
    if (view === 'custom' && repeatConfig) {
      setFormState((prev) => ({ ...prev, ...syncStateFromConfig(repeatConfig, scheduledDate) }));
    } else if (view === 'custom') {
      setFormState(buildInitialState(scheduledDate));
    }
  }, [view, repeatConfig, scheduledDate]);

  const patchState = (patch: Partial<RepeatCustomFormState>) => {
    setFormState((prev) => ({ ...prev, ...patch }));
  };

  const handlePresetSelect = (config?: RepeatConfig) => {
    onChange(config);
    onOpenChange(false);
  };

  const handleSaveCustom = (config: RepeatConfig) => {
    onChange(config);
    onOpenChange(false);
  };

  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent
        className="overflow-y-auto"
        style={{ maxHeight: 'var(--radix-popover-content-available-height)', width: 340 }}
        align="start"
        sideOffset={8}
      >
        <Flex direction="col" className="w-full">
          {view === 'custom' && (
            <Flex align="center" className="w-full mb-2 gap-2 -mt-1">
              <Button
                variant="ghost"
                size="icon"
                className="w-8 h-8 rounded-full shrink-0"
                onClick={() => setView('main')}
              >
                <Box className="text-muted-foreground leading-none flex items-center justify-center">
                  <IconChevronLeft className="w-4 h-4" />
                </Box>
              </Button>
              <Text className="text-sm font-semibold text-foreground">Custom Repeat</Text>
            </Flex>
          )}

          <Box className="w-full relative overflow-hidden transition-all duration-300">
            {view === 'main' && (
              <RepeatPresetList
                repeatConfig={repeatConfig}
                scheduledDate={scheduledDate}
                onSelect={handlePresetSelect}
                onCustom={() => setView('custom')}
              />
            )}
            {view === 'custom' && (
              <RepeatCustomForm
                {...formState}
                onSave={handleSaveCustom}
                onCancel={() => setView('main')}
                setState={patchState}
              />
            )}
          </Box>
        </Flex>
      </PopoverContent>
    </Popover>
  );
}
