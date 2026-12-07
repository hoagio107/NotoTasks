import { IconClock, IconX, IconCalendarEvent, IconHourglass } from '@tabler/icons-react';
import React from 'react';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { TaskDatePickerPopover } from './TaskDatePickerPopover';
import { TaskDurationPopover } from './TaskDurationPopover';
import { cn } from '@/lib/utils';
import { startOfDay, type Reminder, type RepeatConfig } from '@notoplus/tasks';
import {
  formatDateTimeRange,
  formatTime,
  formatDuration,
  getDateFormatSetting,
} from '@/utils/taskFormatters';

export const ACTIVE_PROP_PILL_CLASS =
  'bg-primary text-primary-foreground hover:bg-primary/90 data-open:bg-primary data-open:text-primary-foreground data-popup-open:bg-primary data-popup-open:text-primary-foreground';
export const ACTIVE_PROP_ICON_CLASS = 'w-4 h-4 mr-2 -foreground';
const CLEAR_CHIP_BTN_CLASS =
  'hidden group-hover:flex items-center justify-center w-4 h-4 rounded-full hover:bg-destructive hover:text-white transition-colors ml-2 text-primary-foreground active:scale-95';

export interface ScheduleAndDurationProps {
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  duration?: number;
  isDateModalOpen: boolean;
  onDateModalOpenChange: (open: boolean) => void;
  isTimeModalOpen: boolean;
  onTimeModalOpenChange: (open: boolean) => void;
  isDurationModalOpen: boolean;
  onDurationModalOpenChange: (open: boolean) => void;
  onUpdateScheduledDate: (val?: number) => void;
  onUpdateDueDate: (val?: number) => void;
  onUpdateHasTime: (val: boolean) => void;
  onUpdateDuration: (val?: number) => void;
  onUpdateReminders: (val: Reminder[]) => void;
  onUpdateRepeatConfig: (val?: RepeatConfig) => void;
}

interface DateChipTriggerProps extends React.ComponentPropsWithoutRef<typeof Button> {
  scheduledDate?: number;
  dueDate?: number;
  onClear: () => void;
}

const DateChipTrigger = React.forwardRef<HTMLButtonElement, DateChipTriggerProps>(
  ({ scheduledDate, dueDate, onClear, className, ...props }, ref) => {
    const hasDate = Boolean(scheduledDate);
    return (
      <Button
        ref={ref}
        variant={hasDate ? 'default' : 'secondary'}
        size={hasDate ? 'default' : 'icon'}
        title={hasDate ? undefined : 'Date'}
        className={cn('group', hasDate && ACTIVE_PROP_PILL_CLASS, className)}
        {...props}
      >
        <IconCalendarEvent className={hasDate ? ACTIVE_PROP_ICON_CLASS : 'w-5 h-5'} />
        {scheduledDate && (
          <Flex align="center">
            <Text className="text-primary-foreground" weight="medium">
              {formatDateTimeRange(scheduledDate, dueDate, getDateFormatSetting())}
            </Text>
            <Box
              className={CLEAR_CHIP_BTN_CLASS}
              onClick={(e) => {
                e.stopPropagation();
                onClear();
              }}
            >
              <IconX className="w-3 h-3" />
            </Box>
          </Flex>
        )}
      </Button>
    );
  },
);
DateChipTrigger.displayName = 'DateChipTrigger';

interface TimeChipTriggerProps extends React.ComponentPropsWithoutRef<typeof Button> {
  scheduledDate: number;
  hasTime: boolean;
  onClear: () => void;
}

const TimeChipTrigger = React.forwardRef<HTMLButtonElement, TimeChipTriggerProps>(
  ({ scheduledDate, hasTime, onClear, className, ...props }, ref) => {
    return (
      <Button
        ref={ref}
        variant={hasTime ? 'default' : 'secondary'}
        size={hasTime ? 'default' : 'icon'}
        title={hasTime ? undefined : 'Time'}
        className={cn('group', hasTime && ACTIVE_PROP_PILL_CLASS, className)}
        {...props}
      >
        <IconClock className={hasTime ? ACTIVE_PROP_ICON_CLASS : 'w-5 h-5'} />
        {hasTime && (
          <Flex align="center">
            <Text className="text-primary-foreground" weight="medium">
              {formatTime(scheduledDate)}
            </Text>
            <Box
              className={CLEAR_CHIP_BTN_CLASS}
              onClick={(e) => {
                e.stopPropagation();
                onClear();
              }}
            >
              <IconX className="w-3 h-3" />
            </Box>
          </Flex>
        )}
      </Button>
    );
  },
);
TimeChipTrigger.displayName = 'TimeChipTrigger';

export function ScheduleAndDurationButtons({
  scheduledDate,
  dueDate,
  hasTime,
  duration,
  isDateModalOpen,
  onDateModalOpenChange,
  isTimeModalOpen,
  onTimeModalOpenChange,
  isDurationModalOpen,
  onDurationModalOpenChange,
  onUpdateScheduledDate,
  onUpdateDueDate,
  onUpdateHasTime,
  onUpdateDuration,
  onUpdateReminders,
  onUpdateRepeatConfig,
}: ScheduleAndDurationProps) {
  const handleDateRangeChange = (start?: number, nextHasTime?: boolean, end?: number) => {
    onUpdateScheduledDate(start);
    if (nextHasTime !== undefined) onUpdateHasTime(nextHasTime);
    onUpdateDueDate(end);
  };

  const hasDuration = Boolean(duration);

  return (
    <>
      <TaskDatePickerPopover
        open={isDateModalOpen}
        onOpenChange={onDateModalOpenChange}
        scheduledDate={scheduledDate}
        dueDate={dueDate}
        hasTime={hasTime}
        onChange={handleDateRangeChange}
        onUpdateReminders={onUpdateReminders}
        onUpdateRepeatConfig={onUpdateRepeatConfig}
        onUpdateDuration={onUpdateDuration}
        showExtraOptions={false}
      >
        <DateChipTrigger
          scheduledDate={scheduledDate}
          dueDate={dueDate}
          onClear={() => {
            onUpdateScheduledDate(undefined);
            onUpdateDueDate(undefined);
            onUpdateHasTime(false);
          }}
        />
      </TaskDatePickerPopover>

      {scheduledDate && (
        <TaskDatePickerPopover
          open={isTimeModalOpen}
          onOpenChange={onTimeModalOpenChange}
          scheduledDate={scheduledDate}
          dueDate={dueDate}
          hasTime={hasTime}
          onChange={handleDateRangeChange}
          onUpdateReminders={onUpdateReminders}
          onUpdateRepeatConfig={onUpdateRepeatConfig}
          onUpdateDuration={onUpdateDuration}
          showExtraOptions={false}
          initialView="time"
        >
          <TimeChipTrigger
            scheduledDate={scheduledDate}
            hasTime={hasTime}
            onClear={() => {
              onUpdateScheduledDate(startOfDay(scheduledDate));
              onUpdateHasTime(false);
            }}
          />
        </TaskDatePickerPopover>
      )}

      <TaskDurationPopover
        open={isDurationModalOpen}
        onOpenChange={onDurationModalOpenChange}
        duration={duration}
        onChange={onUpdateDuration}
      >
        <Button
          variant={hasDuration ? 'default' : 'secondary'}
          size={hasDuration ? 'default' : 'icon'}
          title={hasDuration ? undefined : 'Duration'}
          className={cn(hasDuration && ACTIVE_PROP_PILL_CLASS)}
        >
          <IconHourglass className={hasDuration ? ACTIVE_PROP_ICON_CLASS : 'w-5 h-5'} />
          {duration && (
            <Text className="text-primary-foreground" weight="medium">
              {formatDuration(duration)}
            </Text>
          )}
        </Button>
      </TaskDurationPopover>
    </>
  );
}
