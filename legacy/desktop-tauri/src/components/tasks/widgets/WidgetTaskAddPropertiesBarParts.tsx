import {
  IconClock,
  IconBell,
  IconX,
  IconFlag,
  IconCalendarEvent,
  IconHourglass,
} from '@tabler/icons-react';
import React from 'react';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import {
  formatDateTimeRange,
  formatTime,
  formatDuration,
  getDateFormatSetting,
} from '@/utils/taskFormatters';

export type AddPopupType =
  | 'date-picker'
  | 'project-picker'
  | 'tags-picker'
  | 'priority-picker'
  | 'duration'
  | 'reminders'
  | 'repeat';

export type TaskPriorityLevel = 'none' | 'low' | 'medium' | 'high' | 'urgent';

export const ACTIVE_BTN_CLASS = 'bg-primary text-primary-foreground hover:bg-primary/90';
export const ACTIVE_ICON_CLASS = 'w-4 h-4 mr-2 -foreground';
export const IDLE_ICON_CLASS = 'w-5 h-5';

const CLEAR_CHIP_CLASS =
  'hidden group-hover:flex items-center justify-center w-4 h-4 rounded-full hover:bg-destructive hover:text-white transition-colors ml-2 text-primary-foreground active:scale-95';

const PRIORITY_TEXT_COLORS: Record<TaskPriorityLevel, string> = {
  none: 'text-muted-foreground',
  low: 'text-green-500',
  medium: 'text-yellow-500',
  high: 'text-destructive',
  urgent: 'text-purple-500',
};

export function DateAndTimePropertyButtons({
  scheduledDate,
  dueDate,
  hasTime,
  onClearDate,
  onClearTime,
  openPopup,
}: {
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  onClearDate: () => void;
  onClearTime: () => void;
  openPopup: (e: React.MouseEvent, type: AddPopupType) => void;
}) {
  const dateFmt = getDateFormatSetting();
  const hasDate = Boolean(scheduledDate);

  return (
    <>
      <Box onClick={(e: React.MouseEvent) => openPopup(e, 'date-picker')}>
        <Button
          variant={hasDate ? 'default' : 'secondary'}
          size={hasDate ? 'default' : 'icon'}
          title={hasDate ? undefined : 'Date'}
          className={cn('group', hasDate && ACTIVE_BTN_CLASS)}
        >
          <IconCalendarEvent className={hasDate ? ACTIVE_ICON_CLASS : IDLE_ICON_CLASS} />
          {scheduledDate && (
            <Flex align="center">
              <Text className="text-primary-foreground" weight="medium">
                {formatDateTimeRange(scheduledDate, dueDate, dateFmt)}
              </Text>
              <Box
                className={CLEAR_CHIP_CLASS}
                onClick={(e: React.MouseEvent) => {
                  e.stopPropagation();
                  onClearDate();
                }}
              >
                <IconX className="w-3 h-3" />
              </Box>
            </Flex>
          )}
        </Button>
      </Box>

      {scheduledDate && (
        <Box onClick={(e: React.MouseEvent) => openPopup(e, 'date-picker')}>
          <Button
            variant={hasTime ? 'default' : 'secondary'}
            size={hasTime ? 'default' : 'icon'}
            title={hasTime ? undefined : 'Time'}
            className={cn('group', hasTime && ACTIVE_BTN_CLASS)}
          >
            <IconClock className={hasTime ? ACTIVE_ICON_CLASS : IDLE_ICON_CLASS} />
            {hasTime && (
              <Flex align="center">
                <Text className="text-primary-foreground" weight="medium">
                  {formatTime(scheduledDate)}
                </Text>
                <Box
                  className={CLEAR_CHIP_CLASS}
                  onClick={(e: React.MouseEvent) => {
                    e.stopPropagation();
                    onClearTime();
                  }}
                >
                  <IconX className="w-3 h-3" />
                </Box>
              </Flex>
            )}
          </Button>
        </Box>
      )}
    </>
  );
}

export function DurationAndPriorityButtons({
  duration,
  priority,
  openPopup,
}: {
  duration?: number;
  priority: TaskPriorityLevel;
  openPopup: (e: React.MouseEvent, type: AddPopupType) => void;
}) {
  const hasDuration = Boolean(duration);
  const isNonePriority = priority === 'none';

  return (
    <>
      <Box onClick={(e: React.MouseEvent) => openPopup(e, 'duration')}>
        <Button
          variant={hasDuration ? 'default' : 'secondary'}
          size={hasDuration ? 'default' : 'icon'}
          title={hasDuration ? undefined : 'Duration'}
          className={cn(hasDuration && ACTIVE_BTN_CLASS)}
        >
          <IconHourglass className={hasDuration ? ACTIVE_ICON_CLASS : IDLE_ICON_CLASS} />
          {duration && (
            <Text className="text-primary-foreground" weight="medium">
              {formatDuration(duration)}
            </Text>
          )}
        </Button>
      </Box>

      <Box onClick={(e: React.MouseEvent) => openPopup(e, 'priority-picker')}>
        <Button
          variant="ghost"
          size="sm"
          className={cn(PRIORITY_TEXT_COLORS[priority], 'h-9 px-2 hover:bg-muted')}
          title="Priority"
        >
          <IconFlag className={cn(IDLE_ICON_CLASS, !isNonePriority && 'fill-current')} />
        </Button>
      </Box>
    </>
  );
}

export function RemindersPropertyButton({
  remindersCount,
  openPopup,
}: {
  remindersCount: number;
  openPopup: (e: React.MouseEvent, type: AddPopupType) => void;
}) {
  const hasReminders = remindersCount > 0;

  return (
    <Box onClick={(e: React.MouseEvent) => openPopup(e, 'reminders')}>
      <Button
        variant={hasReminders ? 'default' : 'secondary'}
        size={hasReminders ? 'default' : 'icon'}
        title={hasReminders ? undefined : 'Reminders'}
        className={cn(hasReminders && ACTIVE_BTN_CLASS)}
      >
        <IconBell className={hasReminders ? ACTIVE_ICON_CLASS : IDLE_ICON_CLASS} />
        {hasReminders && (
          <Text className="text-primary-foreground" weight="medium">
            {remindersCount}
          </Text>
        )}
      </Button>
    </Box>
  );
}
