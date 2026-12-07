import React, { useState, useEffect } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Text } from '@/components/ui/Text';
import { Box } from '@/components/ui/Box';
import { TaskDatePickerInline } from './TaskDatePickerInline';
import type { Reminder, RepeatConfig } from '@notoplus/tasks';
import {
  computeShortcutDateMs,
  computeNextMonthStartMs,
  resolveShortcutEndMs,
  DatePickerShortcutsRow,
  DatePickerTimeSubView,
  DatePickerExtraOptionsSection,
} from './TaskDatePickerShared';

interface TaskDatePickerPopoverProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  children: React.ReactNode;
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  reminders?: Reminder[];
  repeatConfig?: RepeatConfig;
  duration?: number;
  onChange: (startDate?: number, newHasTime?: boolean, endDate?: number) => void;
  onUpdateReminders: (val: Reminder[]) => void;
  onUpdateRepeatConfig: (val?: RepeatConfig) => void;
  onUpdateDuration: (val?: number) => void;
  showExtraOptions?: boolean;
  initialView?: 'date' | 'time';
  side?: 'top' | 'right' | 'bottom' | 'left';
  align?: 'start' | 'center' | 'end';
}

export interface TaskDatePickerViewProps {
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  reminders?: Reminder[];
  repeatConfig?: RepeatConfig;
  duration?: number;
  onChange: (startDate?: number, newHasTime?: boolean, endDate?: number) => void;
  onUpdateReminders: (val: Reminder[]) => void;
  onUpdateRepeatConfig: (val?: RepeatConfig) => void;
  onUpdateDuration: (val?: number) => void;
  showExtraOptions?: boolean;
  showTimeOnly?: boolean;
  initialView?: 'date' | 'time';
  onClose: () => void;
  onOpenPriority?: () => void;
}

export function TaskDatePickerView({
  scheduledDate,
  dueDate,
  hasTime,
  reminders,
  repeatConfig,
  duration,
  onChange,
  onUpdateReminders,
  onUpdateRepeatConfig,
  onUpdateDuration,
  showExtraOptions = true,
  showTimeOnly = false,
  initialView = 'date',
  onClose,
}: TaskDatePickerViewProps) {
  const [view, setView] = useState<'date' | 'time'>(initialView);
  const [tempStart, setTempStart] = useState<number | undefined>(scheduledDate);
  const [tempEnd, setTempEnd] = useState<number | undefined>(dueDate);
  const [isMultiDay, setIsMultiDay] = useState(Boolean(dueDate && dueDate !== scheduledDate));
  const [tempHasTime, setTempHasTime] = useState(hasTime);
  const [isLunar, setIsLunar] = useState(false);

  const [tempReminders, setTempReminders] = useState<Reminder[]>(reminders ?? []);
  const [tempRepeatConfig, setTempRepeatConfig] = useState<RepeatConfig | undefined>(repeatConfig);
  const [tempDuration, setTempDuration] = useState<number | undefined>(duration);

  const [isReminderOpen, setIsReminderOpen] = useState(false);
  const [isRepeatOpen, setIsRepeatOpen] = useState(false);
  const [isDurationOpen, setIsDurationOpen] = useState(false);

  useEffect(() => {
    setTempStart(scheduledDate);
    setTempEnd(dueDate);
    setIsMultiDay(Boolean(dueDate && dueDate !== scheduledDate));
    setTempHasTime(hasTime);
    setView(initialView);
    setTempReminders(reminders ?? []);
    setTempRepeatConfig(repeatConfig);
    setTempDuration(duration);
  }, [scheduledDate, dueDate, hasTime, initialView, reminders, repeatConfig, duration]);

  const applyQuickTimestamp = (ts: number) => {
    setTempStart(ts);
    setTempEnd(resolveShortcutEndMs(ts, isMultiDay, tempEnd));
  };

  const handleDateChange = (ts: number, endTs?: number) => {
    setTempStart(ts);
    if (isMultiDay) setTempEnd(endTs);
  };

  const handleOk = () => {
    onChange(tempStart, tempHasTime, tempEnd);
    onClose();
  };

  const handleClear = () => {
    setTempStart(undefined);
    setTempEnd(undefined);
    setIsMultiDay(false);
    setTempHasTime(false);
    onChange(undefined, false, undefined);
    onClose();
  };

  const isStandaloneTimeMode = initialView === 'time' && !showExtraOptions;

  return (
    <Box className="flex flex-col gap-3 w-auto bg-background text-foreground" style={{ width: '340px' }}>
      {view === 'time' ? (
        <DatePickerTimeSubView
          showBackButton={!isStandaloneTimeMode}
          tempStart={tempStart}
          tempHasTime={tempHasTime}
          inlineClassName="p-2 bg-transparent"
          onBack={() => setView('date')}
          onTimeChange={(ts, nextHasTime) => {
            setTempStart(ts);
            setTempHasTime(nextHasTime);
          }}
          onClearTime={() => {
            setTempHasTime(false);
            if (isStandaloneTimeMode) {
              onChange(tempStart, false, tempEnd);
              onClose();
            } else {
              setView('date');
            }
          }}
          onDone={() => {
            if (isStandaloneTimeMode) {
              handleOk();
            } else {
              setView('date');
            }
          }}
        />
      ) : (
        <Box>
          <DatePickerShortcutsRow
            onSelectDaysOffset={(days) => applyQuickTimestamp(computeShortcutDateMs(days))}
            onSelectNextMonth={() => applyQuickTimestamp(computeNextMonthStartMs())}
          />

          <Flex align="center" justify="between" className="px-3 pt-2">
            <Text className="text-xs font-semibold text-muted-foreground">Date</Text>
            <Button
              variant="outline"
              size="sm"
              className="h-6 text-xs rounded-full px-2 border-border hover:bg-muted text-foreground active:scale-95"
              onClick={() => setIsLunar(!isLunar)}
            >
              {isLunar ? 'Lunar' : 'Solar'}
            </Button>
          </Flex>

          <Box className="px-2">
            <TaskDatePickerInline
              value={tempStart}
              endDate={isMultiDay ? tempEnd : undefined}
              onChange={handleDateChange}
              isLunar={isLunar}
              isMultiDay={isMultiDay}
            />
          </Box>

          <Flex align="center" gap="sm" className="px-2 mt-1">
            <Checkbox
              id="multiday-toggle"
              checked={isMultiDay}
              onCheckedChange={(checked) => {
                const isMulti = checked === true;
                setIsMultiDay(isMulti);
                if (!isMulti) setTempEnd(tempStart);
              }}
            />
            <Text size="sm" as="label" htmlFor="multiday-toggle" className="cursor-pointer text-foreground">
              Multiday task
            </Text>
          </Flex>

          {showExtraOptions && (
            <DatePickerExtraOptionsSection
              className="px-3"
              showTimeButton
              showSecondaryButtons={!showTimeOnly}
              tempStart={tempStart}
              tempHasTime={tempHasTime}
              reminders={tempReminders}
              repeatConfig={tempRepeatConfig}
              duration={tempDuration}
              repeatIdleLabel="IconRepeat"
              repeatActiveLabel="IconRepeat On"
              isReminderOpen={isReminderOpen}
              onReminderOpenChange={setIsReminderOpen}
              isRepeatOpen={isRepeatOpen}
              onRepeatOpenChange={setIsRepeatOpen}
              isDurationOpen={isDurationOpen}
              onDurationOpenChange={setIsDurationOpen}
              onOpenTimeView={() => setView('time')}
              onBeforeOpenSubPopover={() => onChange(tempStart, tempHasTime, tempEnd)}
              onChangeReminders={(val) => {
                setTempReminders(val);
                onUpdateReminders(val);
              }}
              onChangeRepeatConfig={(val) => {
                setTempRepeatConfig(val);
                onUpdateRepeatConfig(val);
              }}
              onChangeDuration={(val) => {
                setTempDuration(val);
                onUpdateDuration(val);
              }}
            />
          )}

          <Flex justify="between" className="mt-2 px-3 pb-3">
            <Button
              variant="outline"
              className="border-border text-foreground hover:bg-muted active:scale-95"
              style={{ width: '48%' }}
              onClick={handleClear}
            >
              Clear
            </Button>
            <Button
              className="bg-primary text-primary-foreground hover:opacity-90 active:scale-95"
              style={{ width: '48%' }}
              onClick={handleOk}
            >
              OK
            </Button>
          </Flex>
        </Box>
      )}
    </Box>
  );
}

export function TaskDatePickerPopover({
  open,
  onOpenChange,
  children,
  scheduledDate,
  dueDate,
  hasTime,
  reminders,
  repeatConfig,
  duration,
  onChange,
  onUpdateReminders,
  onUpdateRepeatConfig,
  onUpdateDuration,
  showExtraOptions = true,
  initialView = 'date',
  side = 'bottom',
  align = 'center',
}: TaskDatePickerPopoverProps) {
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent
        className="w-auto overflow-y-auto"
        side={side}
        align={align}
        sideOffset={8}
        style={{
          width: '340px',
          maxHeight: 'var(--radix-popover-content-available-height)',
        }}
        onInteractOutside={(e) => {
          if (e.target instanceof Node && !document.contains(e.target)) {
            e.preventDefault();
          }
        }}
      >
        <TaskDatePickerView
          scheduledDate={scheduledDate}
          dueDate={dueDate}
          hasTime={hasTime}
          reminders={reminders}
          repeatConfig={repeatConfig}
          duration={duration}
          onChange={onChange}
          onUpdateReminders={onUpdateReminders}
          onUpdateRepeatConfig={onUpdateRepeatConfig}
          onUpdateDuration={onUpdateDuration}
          showExtraOptions={showExtraOptions}
          initialView={initialView}
          onClose={() => onOpenChange(false)}
        />
      </PopoverContent>
    </Popover>
  );
}

export type WidgetDatePickerViewProps = TaskDatePickerViewProps;
export { TaskDatePickerView as WidgetDatePickerView };
