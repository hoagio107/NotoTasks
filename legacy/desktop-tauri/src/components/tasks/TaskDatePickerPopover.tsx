import { IconSun, IconMoon } from '@tabler/icons-react';
import React, { useState, useEffect } from 'react';
import { Popover, PopoverContent, PopoverTrigger, PopoverFooter } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Text } from '@/components/ui/Text';
import { Box } from '@/components/ui/Box';
import { TaskDatePickerInline } from './TaskDatePickerInline';
import { startOfDay, type Reminder, type RepeatConfig } from '@notoplus/tasks';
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
  showTimeOption?: boolean;
  showMultidayToggle?: boolean;
  showFooter?: boolean;
  initialView?: 'date' | 'time';
  side?: 'top' | 'right' | 'bottom' | 'left';
  align?: 'start' | 'center' | 'end';
}

interface SubPopoverFlags {
  isReminderOpen: boolean;
  isRepeatOpen: boolean;
  isDurationOpen: boolean;
}

interface PopoverDateModeContentProps {
  tempStart?: number; tempEnd?: number; isMultiDay: boolean; tempHasTime: boolean; isLunar: boolean;
  reminders?: Reminder[]; repeatConfig?: RepeatConfig; duration?: number;
  showExtraOptions: boolean; showTimeOption: boolean; showMultidayToggle: boolean; showFooter: boolean;
  subPopovers: SubPopoverFlags;
  onUpdateSubPopover: (patch: Partial<SubPopoverFlags>) => void;
  onToggleLunar: () => void;
  onApplyQuickTimestamp: (ts: number) => void;
  onDateChange: (ts: number, endTs?: number) => void;
  onMultiDayChange: (isMulti: boolean) => void;
  onOpenTimeView: () => void;
  onBeforeOpenSubPopover: () => void;
  onUpdateReminders: (val: Reminder[]) => void;
  onUpdateRepeatConfig: (val?: RepeatConfig) => void;
  onUpdateDuration: (val?: number) => void;
  onClear: () => void;
  onOk: () => void;
}

function PopoverDateModeContent(p: PopoverDateModeContentProps) {
  const showOptionsSection = p.showExtraOptions || p.showTimeOption;

  return (
    <Flex direction="col" gap="sm">
      <DatePickerShortcutsRow
        className="mb-1"
        onSelectDaysOffset={(days) => p.onApplyQuickTimestamp(computeShortcutDateMs(days))}
        onSelectNextMonth={() => p.onApplyQuickTimestamp(computeNextMonthStartMs())}
      />
      <Flex align="center" justify="between">
        <Text className="text-xs font-semibold text-muted-foreground">Date</Text>
        <Button
          variant="ghost"
          size="sm"
          className="h-6 w-6 p-0 rounded-full hover:bg-muted text-muted-foreground hover:text-foreground active:scale-95"
          onClick={p.onToggleLunar}
          title={p.isLunar ? 'Switch to Solar' : 'Switch to Lunar'}
        >
          {p.isLunar ? <IconMoon className="w-3.5 h-3.5" /> : <IconSun className="w-3.5 h-3.5" />}
        </Button>
      </Flex>
      <Box>
        <TaskDatePickerInline
          value={p.tempStart}
          endDate={p.isMultiDay ? p.tempEnd : undefined}
          onChange={p.onDateChange}
          isLunar={p.isLunar}
          isMultiDay={p.isMultiDay}
        />
      </Box>
      {p.showMultidayToggle && (
        <Flex align="center" gap="sm">
          <Checkbox
            id="multiday-toggle"
            checked={p.isMultiDay}
            onCheckedChange={(checked) => p.onMultiDayChange(checked === true)}
          />
          <Text size="sm" as="label" htmlFor="multiday-toggle" className="cursor-pointer text-foreground">
            Multiday task
          </Text>
        </Flex>
      )}
      {showOptionsSection && (
        <DatePickerExtraOptionsSection
          rowHeightClass="h-9"
          showTimeButton={p.showTimeOption}
          showSecondaryButtons={p.showExtraOptions}
          tempStart={p.tempStart}
          tempHasTime={p.tempHasTime}
          reminders={p.reminders ?? []}
          repeatConfig={p.repeatConfig}
          duration={p.duration}
          repeatIdleLabel="Repeat"
          repeatActiveLabel="Repeat On"
          isReminderOpen={p.subPopovers.isReminderOpen}
          onReminderOpenChange={(open) => p.onUpdateSubPopover({ isReminderOpen: open })}
          isRepeatOpen={p.subPopovers.isRepeatOpen}
          onRepeatOpenChange={(open) => p.onUpdateSubPopover({ isRepeatOpen: open })}
          isDurationOpen={p.subPopovers.isDurationOpen}
          onDurationOpenChange={(open) => p.onUpdateSubPopover({ isDurationOpen: open })}
          onOpenTimeView={p.onOpenTimeView}
          onBeforeOpenSubPopover={p.onBeforeOpenSubPopover}
          onChangeReminders={p.onUpdateReminders}
          onChangeRepeatConfig={p.onUpdateRepeatConfig}
          onChangeDuration={p.onUpdateDuration}
        />
      )}
      {p.showFooter && (
        <PopoverFooter>
          <Button variant="outline" size="sm" onClick={p.onClear}>Clear</Button>
          <Button size="sm" onClick={p.onOk}>OK</Button>
        </PopoverFooter>
      )}
    </Flex>
  );
}

export function TaskDatePickerPopover(props: TaskDatePickerPopoverProps) {
  const {
    open, onOpenChange, children, scheduledDate, dueDate, hasTime,
    reminders, repeatConfig, duration, onChange,
    onUpdateReminders, onUpdateRepeatConfig, onUpdateDuration,
  } = props;
  const showExtraOptions = props.showExtraOptions ?? true;
  const showTimeOption = props.showTimeOption ?? true;
  const showMultidayToggle = props.showMultidayToggle ?? true;
  const showFooter = props.showFooter ?? true;
  const initialView = props.initialView ?? 'date';
  const side = props.side ?? 'bottom';
  const align = props.align ?? 'center';

  const [view, setView] = useState<'date' | 'time'>(initialView);
  const [tempStart, setTempStart] = useState<number | undefined>(scheduledDate);
  const [tempEnd, setTempEnd] = useState<number | undefined>(dueDate);
  const [isMultiDay, setIsMultiDay] = useState(Boolean(dueDate && dueDate !== scheduledDate));
  const [tempHasTime, setTempHasTime] = useState(hasTime);
  const [isLunar, setIsLunar] = useState(false);
  const [subPopovers, setSubPopovers] = useState<SubPopoverFlags>({
    isReminderOpen: false,
    isRepeatOpen: false,
    isDurationOpen: false,
  });

  useEffect(() => {
    if (open) {
      setTempStart(scheduledDate);
      setTempEnd(dueDate);
      setIsMultiDay(Boolean(dueDate && dueDate !== scheduledDate));
      setTempHasTime(hasTime);
      setView(initialView);
    }
  }, [open, scheduledDate, dueDate, hasTime, initialView]);

  const applyQuickTimestamp = (ts: number) => {
    const nextEnd = resolveShortcutEndMs(ts, isMultiDay, tempEnd);
    setTempStart(ts);
    setTempEnd(nextEnd);
    if (!showFooter) {
      onChange(ts, tempHasTime, isMultiDay ? nextEnd : undefined);
      onOpenChange(false);
    }
  };

  const handleDateChange = (ts: number, endTs?: number) => {
    setTempStart(ts);
    if (isMultiDay && endTs) setTempEnd(endTs);
    if (!showFooter) {
      onChange(ts, tempHasTime, isMultiDay && endTs ? endTs : undefined);
      onOpenChange(false);
    }
  };

  const handleOk = () => {
    onChange(tempStart, tempHasTime, tempEnd);
    onOpenChange(false);
  };

  const handleClear = () => {
    setTempStart(undefined);
    setTempEnd(undefined);
    setIsMultiDay(false);
    setTempHasTime(false);
    onChange(undefined, false, undefined);
    onOpenChange(false);
  };

  const isStandaloneTimeMode = initialView === 'time' && !showExtraOptions;

  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent
        className="w-auto flex flex-col overflow-y-auto p-3"
        side={side}
        align={align}
        sideOffset={8}
        style={{ width: '340px', maxHeight: 'var(--radix-popover-content-available-height)' }}
      >
        {view === 'time' ? (
          <DatePickerTimeSubView
            showBackButton={!isStandaloneTimeMode}
            tempStart={tempStart}
            tempHasTime={tempHasTime}
            inlineClassName="bg-transparent"
            onBack={() => setView('date')}
            onTimeChange={(ts, nextHasTime) => { setTempStart(ts); setTempHasTime(nextHasTime); }}
            onClearTime={() => {
              const clearedStart = tempStart !== undefined ? startOfDay(tempStart) : undefined;
              setTempStart(clearedStart);
              setTempHasTime(false);
              if (isStandaloneTimeMode) {
                onChange(clearedStart, false, tempEnd);
                onOpenChange(false);
              } else {
                setView('date');
              }
            }}
            onDone={() => {
              if (isStandaloneTimeMode) handleOk();
              else setView('date');
            }}
          />
        ) : (
          <PopoverDateModeContent
            tempStart={tempStart}
            tempEnd={tempEnd}
            isMultiDay={isMultiDay}
            tempHasTime={tempHasTime}
            isLunar={isLunar}
            reminders={reminders}
            repeatConfig={repeatConfig}
            duration={duration}
            showExtraOptions={showExtraOptions}
            showTimeOption={showTimeOption}
            showMultidayToggle={showMultidayToggle}
            showFooter={showFooter}
            subPopovers={subPopovers}
            onUpdateSubPopover={(patch) => setSubPopovers((prev) => ({ ...prev, ...patch }))}
            onToggleLunar={() => setIsLunar(!isLunar)}
            onApplyQuickTimestamp={applyQuickTimestamp}
            onDateChange={handleDateChange}
            onMultiDayChange={(isMulti) => { setIsMultiDay(isMulti); if (!isMulti) setTempEnd(tempStart); }}
            onOpenTimeView={() => setView('time')}
            onBeforeOpenSubPopover={() => onChange(tempStart, tempHasTime, tempEnd)}
            onUpdateReminders={onUpdateReminders}
            onUpdateRepeatConfig={onUpdateRepeatConfig}
            onUpdateDuration={onUpdateDuration}
            onClear={handleClear}
            onOk={handleOk}
          />
        )}
      </PopoverContent>
    </Popover>
  );
}
