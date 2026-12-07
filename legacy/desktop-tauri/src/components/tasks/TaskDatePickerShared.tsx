import {
  IconSun,
  IconSunrise,
  IconMoon,
  IconClock,
  IconBell,
  IconRepeat,
  IconChevronRight,
  IconChevronLeft,
  IconHourglass,
} from '@tabler/icons-react';
import React from 'react';
import { startOfDayDate, type Reminder, type RepeatConfig } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { Text } from '@/components/ui/Text';
import { TaskTimePickerInline } from './TaskTimePickerInline';
import { TaskReminderPopover } from './TaskReminderPopover';
import { TaskRepeatPopover } from './TaskRepeatPopover';
import { TaskDurationPopover } from './TaskDurationPopover';
import { cn } from '@/lib/utils';

const SHORTCUT_BTN_CLASS =
  'w-10 h-10 rounded-full text-muted-foreground hover:text-foreground hover:bg-muted active:scale-95';
const OPTION_ACTIVE_CLASS =
  'bg-background/20 border border-ring text-foreground-solid hover:bg-background/30';
const OPTION_IDLE_CLASS = 'text-muted-foreground hover:text-foreground hover:bg-muted';

const NEXT_WEEK_ICON_PATH =
  'M3,8L3,16C3,18.761423999999998,5.2385762,21,8,21L16,21C18.761423999999998,21,21,18.761423999999998,21,16L21,8C21,5.2385762,18.761423999999998,3,16,3L8,3C5.2385762,3,3,5.2385762,3,8ZM5.5251262,18.474871999999998Q4.5,17.449745,4.5,16L4.5,8L19.5,8L19.5,16Q19.5,17.449742999999998,18.474871999999998,18.474871999999998Q17.449742999999998,19.5,16,19.5L8,19.5Q6.550254600000001,19.5,5.5251262,18.474871999999998ZM19.174026,6.5Q18.921929,5.9721839,18.474871999999998,5.5251262Q17.449745,4.5,16,4.5L8,4.5Q6.5502524,4.5,5.5251262,5.5251262Q5.0780674999999995,5.9721849,4.8259716,6.5L19.174026,6.5ZM13.757812,16.815918C13.362305,16.815918,13.081055,16.556641,13.081055,16.165527C13.081055,16.038086,13.125,15.90625,13.204102,15.756836L15.164062,11.9291992L15.164062,11.902832L12.8701172,11.902832C12.4394531,11.902832,12.1845703,11.6787109,12.1845703,11.331543C12.1845703,10.9799805,12.4394531,10.7514648,12.8701172,10.7514648L15.911133,10.7514648C16.341797,10.7514648,16.645020000000002,11.0327148,16.645020000000002,11.4501953C16.645020000000002,11.7490234,16.561523,12.0302734,16.350586,12.4433594L14.390625,16.376465C14.236816,16.670898,14.043457,16.815918,13.757812,16.815918ZM10.4047852,14.873535L10.4047852,16.134766C10.4047852,16.534668,10.163085899999999,16.780762,9.7895508,16.780762C9.4160156,16.780762,9.1743164,16.534668,9.1743164,16.134766L9.1743164,14.873535L8.0053711,14.873535C7.6010742,14.873535,7.3549805,14.64502,7.3549805,14.280273C7.3549805,13.911133,7.6010742,13.678223,8.0053711,13.678223L9.1743164,13.678223L9.1743164,12.4609375C9.1743164,12.0566406,9.4116211,11.8105469,9.7851562,11.8105469C10.163085899999999,11.8105469,10.4047852,12.0566406,10.4047852,12.4609375L10.4047852,13.678223L11.5957031,13.678223C12,13.678223,12.2460938,13.911133,12.2460938,14.275879C12.2460938,14.64502,12,14.873535,11.5957031,14.873535L10.4047852,14.873535Z';

export function computeShortcutDateMs(daysToAdd: number): number {
  const d = startOfDayDate(new Date());
  d.setDate(d.getDate() + daysToAdd);
  return d.getTime();
}

export function computeNextMonthStartMs(): number {
  const d = startOfDayDate(new Date());
  d.setMonth(d.getMonth() + 1);
  d.setDate(1);
  return d.getTime();
}

export function resolveShortcutEndMs(
  startMs: number,
  isMultiDay: boolean,
  currentEndMs?: number,
): number | undefined {
  if (!isMultiDay || (currentEndMs !== undefined && currentEndMs < startMs)) {
    return startMs;
  }
  return currentEndMs;
}

export function DatePickerShortcutsRow({
  className,
  onSelectDaysOffset,
  onSelectNextMonth,
}: {
  className?: string;
  onSelectDaysOffset: (days: number) => void;
  onSelectNextMonth: () => void;
}) {
  return (
    <Flex justify="around" className={cn('border-b border-border pb-3', className)}>
      <Button variant="ghost" size="icon" className={SHORTCUT_BTN_CLASS} onClick={() => onSelectDaysOffset(0)} title="Today">
        <IconSun className="w-5 h-5" />
      </Button>
      <Button variant="ghost" size="icon" className={SHORTCUT_BTN_CLASS} onClick={() => onSelectDaysOffset(1)} title="Tomorrow">
        <IconSunrise className="w-5 h-5" />
      </Button>
      <Button variant="ghost" size="icon" className={SHORTCUT_BTN_CLASS} onClick={() => onSelectDaysOffset(7)} title="Next Week">
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor" className="w-5 h-5">
          <path fillRule="evenodd" d={NEXT_WEEK_ICON_PATH} clipRule="evenodd" />
        </svg>
      </Button>
      <Button variant="ghost" size="icon" className={SHORTCUT_BTN_CLASS} onClick={onSelectNextMonth} title="Next Month">
        <IconMoon className="w-5 h-5" />
      </Button>
    </Flex>
  );
}

export function DatePickerTimeSubView({
  showBackButton,
  tempStart,
  tempHasTime,
  inlineClassName,
  onBack,
  onTimeChange,
  onClearTime,
  onDone,
}: {
  showBackButton: boolean;
  tempStart?: number;
  tempHasTime: boolean;
  inlineClassName?: string;
  onBack: () => void;
  onTimeChange: (ts: number, hasTime: boolean) => void;
  onClearTime: () => void;
  onDone: () => void;
}) {
  return (
    <Flex direction="col" gap="sm">
      <Flex align="center" className="border-b border-border pb-2 mb-2">
        {showBackButton && (
          <Button variant="ghost" size="icon" className="w-8 h-8 rounded-full" onClick={onBack}>
            <IconChevronLeft className="w-4 h-4" />
          </Button>
        )}
        <Text className="font-semibold text-foreground ml-2">Select Time</Text>
      </Flex>
      <TaskTimePickerInline
        value={tempStart ?? Date.now()}
        hasTime={tempHasTime}
        selectedDate={tempStart ? new Date(tempStart) : new Date()}
        onChange={onTimeChange}
        className={inlineClassName}
      />
      <Flex justify="between" className="mt-4 pt-2 border-t border-border">
        <Button
          variant="outline"
          className="border-border text-foreground hover:bg-muted active:scale-95"
          style={{ width: '48%' }}
          onClick={onClearTime}
        >
          Clear Time
        </Button>
        <Button
          className="bg-primary text-primary-foreground hover:opacity-90 active:scale-95"
          style={{ width: '48%' }}
          onClick={onDone}
        >
          Done
        </Button>
      </Flex>
    </Flex>
  );
}

interface DatePickerExtraOptionsSectionProps {
  className?: string;
  rowHeightClass?: string;
  showTimeButton: boolean;
  showSecondaryButtons: boolean;
  tempStart?: number;
  tempHasTime: boolean;
  reminders: Reminder[];
  repeatConfig?: RepeatConfig;
  duration?: number;
  repeatIdleLabel: string;
  repeatActiveLabel: string;
  isReminderOpen: boolean;
  onReminderOpenChange: (open: boolean) => void;
  isRepeatOpen: boolean;
  onRepeatOpenChange: (open: boolean) => void;
  isDurationOpen: boolean;
  onDurationOpenChange: (open: boolean) => void;
  onOpenTimeView: () => void;
  onBeforeOpenSubPopover: () => void;
  onChangeReminders: (val: Reminder[]) => void;
  onChangeRepeatConfig: (val?: RepeatConfig) => void;
  onChangeDuration: (val?: number) => void;
}

export function DatePickerExtraOptionsSection({
  className,
  rowHeightClass,
  showTimeButton,
  showSecondaryButtons,
  tempStart,
  tempHasTime,
  reminders,
  repeatConfig,
  duration,
  repeatIdleLabel,
  repeatActiveLabel,
  isReminderOpen,
  onReminderOpenChange,
  isRepeatOpen,
  onRepeatOpenChange,
  isDurationOpen,
  onDurationOpenChange,
  onOpenTimeView,
  onBeforeOpenSubPopover,
  onChangeReminders,
  onChangeRepeatConfig,
  onChangeDuration,
}: DatePickerExtraOptionsSectionProps) {
  const getRowClass = (isActive: boolean) =>
    cn('justify-start font-normal', rowHeightClass, isActive ? OPTION_ACTIVE_CLASS : OPTION_IDLE_CLASS);

  const hasTimeValue = Boolean(tempHasTime && tempStart);
  const hasReminders = reminders.length > 0;
  const hasRepeat = Boolean(repeatConfig);
  const hasDuration = Boolean(duration);

  return (
    <Flex direction="col" gap="xs" className={cn('mt-2 pt-3 border-t border-border', className)}>
      {showTimeButton && (
        <Button variant="ghost" className={getRowClass(hasTimeValue)} onClick={onOpenTimeView}>
          <IconClock className="w-4 h-4 mr-3" />
          {hasTimeValue && tempStart
            ? new Date(tempStart).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
            : 'Time'}
          {!hasTimeValue && <IconChevronRight className="w-4 h-4 ml-auto opacity-50" />}
        </Button>
      )}

      {showSecondaryButtons && (
        <>
          <TaskReminderPopover
            open={isReminderOpen}
            onOpenChange={onReminderOpenChange}
            reminders={reminders}
            scheduledDate={tempStart}
            taskHasTime={tempHasTime}
            onChange={onChangeReminders}
          >
            <Button variant="ghost" className={getRowClass(hasReminders)} onClick={onBeforeOpenSubPopover}>
              <IconBell className="w-4 h-4 mr-3" />
              {hasReminders
                ? `${reminders.length} Reminder${reminders.length > 1 ? 's' : ''}`
                : 'Reminder'}
              {!hasReminders && <IconChevronRight className="w-4 h-4 ml-auto opacity-50" />}
            </Button>
          </TaskReminderPopover>

          <TaskRepeatPopover
            open={isRepeatOpen}
            onOpenChange={onRepeatOpenChange}
            repeatConfig={repeatConfig}
            scheduledDate={tempStart}
            onChange={onChangeRepeatConfig}
          >
            <Button variant="ghost" className={getRowClass(hasRepeat)} onClick={onBeforeOpenSubPopover}>
              <IconRepeat className="w-4 h-4 mr-3" />
              {hasRepeat ? repeatActiveLabel : repeatIdleLabel}
              {!hasRepeat && <IconChevronRight className="w-4 h-4 ml-auto opacity-50" />}
            </Button>
          </TaskRepeatPopover>

          <TaskDurationPopover
            open={isDurationOpen}
            onOpenChange={onDurationOpenChange}
            onChange={onChangeDuration}
          >
            <Button variant="ghost" className={getRowClass(hasDuration)} onClick={onBeforeOpenSubPopover}>
              <IconHourglass className="w-4 h-4 mr-3" />
              {duration ? `${duration} mins` : 'Duration'}
              {!hasDuration && <IconChevronRight className="w-4 h-4 ml-auto opacity-50" />}
            </Button>
          </TaskDurationPopover>
        </>
      )}
    </Flex>
  );
}
