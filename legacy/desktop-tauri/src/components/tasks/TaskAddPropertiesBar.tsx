import { IconBell, IconTag, IconRepeat } from '@tabler/icons-react';
import React, { useState, useEffect } from 'react';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { TaskPriorityPopover } from './TaskPriorityPopover';
import { TaskReminderPopover } from './TaskReminderPopover';
import { TaskTagsPopover } from './TaskTagsPopover';
import { TaskRepeatPopover } from './TaskRepeatPopover';
import { Tooltip, TooltipTrigger, TooltipContent } from '@/components/ui/tooltip';
import { cn } from '@/lib/utils';
import { SubtaskIcon } from '@/components/icons/SubtaskIcon';
import type { Reminder, RepeatConfig } from '@notoplus/tasks';
import { formatRepeatText } from '@/utils/taskFormatters';
import {
  ScheduleAndDurationButtons,
  ACTIVE_PROP_PILL_CLASS,
  ACTIVE_PROP_ICON_CLASS,
} from './TaskAddScheduleButtons';

function TagsAndRepeatButtons({
  tags,
  isTagsModalOpen,
  onTagsModalOpenChange,
  onUpdateTags,
  repeatConfig,
  scheduledDate,
  isRepeatModalOpen,
  onRepeatModalOpenChange,
  onUpdateRepeatConfig,
}: {
  tags: string[];
  isTagsModalOpen: boolean;
  onTagsModalOpenChange: (open: boolean) => void;
  onUpdateTags: (val: string[]) => void;
  repeatConfig?: RepeatConfig;
  scheduledDate?: number;
  isRepeatModalOpen: boolean;
  onRepeatModalOpenChange: (open: boolean) => void;
  onUpdateRepeatConfig: (val?: RepeatConfig) => void;
}) {
  const hasTags = tags.length > 0;
  return (
    <>
      {hasTags ? (
        <Tooltip>
          <TaskTagsPopover
            open={isTagsModalOpen}
            onOpenChange={onTagsModalOpenChange}
            tags={tags}
            onChange={onUpdateTags}
          >
            <TooltipTrigger asChild>
              <Button variant="default" size="default" className={cn('active:scale-95', ACTIVE_PROP_PILL_CLASS)}>
                <IconTag className={ACTIVE_PROP_ICON_CLASS} />
                <Text className="text-primary-foreground" weight="medium">
                  {tags.length}
                </Text>
              </Button>
            </TooltipTrigger>
          </TaskTagsPopover>
          <TooltipContent side="top">{tags.map((t) => `#${t}`).join(', ')}</TooltipContent>
        </Tooltip>
      ) : (
        <TaskTagsPopover
          open={isTagsModalOpen}
          onOpenChange={onTagsModalOpenChange}
          tags={tags}
          onChange={onUpdateTags}
        >
          <Button variant="secondary" size="icon" title="Tags">
            <IconTag className="w-5 h-5" />
          </Button>
        </TaskTagsPopover>
      )}

      {repeatConfig ? (
        <Tooltip>
          <TaskRepeatPopover
            open={isRepeatModalOpen}
            onOpenChange={onRepeatModalOpenChange}
            repeatConfig={repeatConfig}
            scheduledDate={scheduledDate}
            onChange={onUpdateRepeatConfig}
          >
            <TooltipTrigger asChild>
              <Button variant="default" size="icon" className={cn('active:scale-95', ACTIVE_PROP_PILL_CLASS)}>
                <IconRepeat className="w-4 h-4 -foreground" />
              </Button>
            </TooltipTrigger>
          </TaskRepeatPopover>
          <TooltipContent side="top">{formatRepeatText(repeatConfig)}</TooltipContent>
        </Tooltip>
      ) : (
        <TaskRepeatPopover
          open={isRepeatModalOpen}
          onOpenChange={onRepeatModalOpenChange}
          repeatConfig={repeatConfig}
          scheduledDate={scheduledDate}
          onChange={onUpdateRepeatConfig}
        >
          <Button variant="secondary" size="icon" title="Recurring Task">
            <IconRepeat className="w-4 h-4" />
          </Button>
        </TaskRepeatPopover>
      )}
    </>
  );
}

interface TaskAddPropertiesBarProps {
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  duration?: number;
  priority: 'none' | 'low' | 'medium' | 'high' | 'urgent';
  reminders: Reminder[];
  tags: string[];
  repeatConfig?: RepeatConfig;
  subtasksCount: number;
  onUpdateScheduledDate: (val?: number) => void;
  onUpdateDueDate: (val?: number) => void;
  onUpdateHasTime: (val: boolean) => void;
  onUpdateDuration: (val?: number) => void;
  onUpdatePriority: (val: 'none' | 'low' | 'medium' | 'high' | 'urgent') => void;
  onUpdateReminders: (val: Reminder[]) => void;
  onUpdateTags: (val: string[]) => void;
  onUpdateRepeatConfig: (val?: RepeatConfig) => void;
  onToggleSubtasks: () => void;
  className?: string;
  onModalStateChange?: (isOpen: boolean) => void;
}

export function TaskAddPropertiesBar({
  scheduledDate,
  dueDate,
  hasTime,
  duration,
  priority,
  reminders,
  tags,
  repeatConfig,
  subtasksCount,
  onUpdateScheduledDate,
  onUpdateDueDate,
  onUpdateHasTime,
  onUpdateDuration,
  onUpdatePriority,
  onUpdateReminders,
  onUpdateTags,
  onUpdateRepeatConfig,
  onToggleSubtasks,
  className,
  onModalStateChange,
}: TaskAddPropertiesBarProps) {
  const [modalFlags, setModalFlags] = useState({
    date: false,
    time: false,
    duration: false,
    reminder: false,
    tags: false,
    repeat: false,
  });

  const isAnyModalOpen = Object.values(modalFlags).some(Boolean);

  useEffect(() => {
    onModalStateChange?.(isAnyModalOpen);
  }, [isAnyModalOpen, onModalStateChange]);

  const setFlag = (key: keyof typeof modalFlags) => (open: boolean) =>
    setModalFlags((prev) => ({ ...prev, [key]: open }));

  const hasReminders = reminders.length > 0;
  const hasSubtasks = subtasksCount > 0;

  return (
    <Flex align="center" gap="xs" className={cn('mt-2 flex-wrap', className)}>
      <ScheduleAndDurationButtons
        scheduledDate={scheduledDate}
        dueDate={dueDate}
        hasTime={hasTime}
        duration={duration}
        isDateModalOpen={modalFlags.date}
        onDateModalOpenChange={setFlag('date')}
        isTimeModalOpen={modalFlags.time}
        onTimeModalOpenChange={setFlag('time')}
        isDurationModalOpen={modalFlags.duration}
        onDurationModalOpenChange={setFlag('duration')}
        onUpdateScheduledDate={onUpdateScheduledDate}
        onUpdateDueDate={onUpdateDueDate}
        onUpdateHasTime={onUpdateHasTime}
        onUpdateDuration={onUpdateDuration}
        onUpdateReminders={onUpdateReminders}
        onUpdateRepeatConfig={onUpdateRepeatConfig}
      />

      <TaskPriorityPopover priority={priority} onPriorityChange={onUpdatePriority} />

      <TaskReminderPopover
        open={modalFlags.reminder}
        onOpenChange={setFlag('reminder')}
        reminders={reminders}
        scheduledDate={scheduledDate}
        taskHasTime={hasTime}
        onChange={onUpdateReminders}
      >
        <Button
          variant={hasReminders ? 'default' : 'secondary'}
          size={hasReminders ? 'default' : 'icon'}
          title={hasReminders ? undefined : 'Notification'}
          className={cn(hasReminders && ACTIVE_PROP_PILL_CLASS)}
        >
          <IconBell className={hasReminders ? ACTIVE_PROP_ICON_CLASS : 'w-5 h-5'} />
          {hasReminders && (
            <Text className="text-primary-foreground" weight="medium">
              {reminders.length}
            </Text>
          )}
        </Button>
      </TaskReminderPopover>

      <TagsAndRepeatButtons
        tags={tags}
        isTagsModalOpen={modalFlags.tags}
        onTagsModalOpenChange={setFlag('tags')}
        onUpdateTags={onUpdateTags}
        repeatConfig={repeatConfig}
        scheduledDate={scheduledDate}
        isRepeatModalOpen={modalFlags.repeat}
        onRepeatModalOpenChange={setFlag('repeat')}
        onUpdateRepeatConfig={onUpdateRepeatConfig}
      />

      <Button
        variant={hasSubtasks ? 'default' : 'secondary'}
        size={hasSubtasks ? 'default' : 'icon'}
        title={hasSubtasks ? undefined : 'Subtasks'}
        onClick={onToggleSubtasks}
        className={cn(hasSubtasks && 'bg-primary text-primary-foreground hover:bg-primary/90')}
      >
        <SubtaskIcon
          className={hasSubtasks ? 'w-4 h-4 mr-2 text-primary-foreground' : 'w-5 h-5 text-muted-foreground'}
        />
        {hasSubtasks && (
          <Text className="text-primary-foreground" weight="medium">
            {subtasksCount}
          </Text>
        )}
      </Button>
    </Flex>
  );
}
