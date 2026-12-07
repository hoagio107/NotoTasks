import { IconX, IconCalendarEvent, IconHourglassHigh, IconBell } from '@tabler/icons-react';
import React from 'react';
import { cn } from '@/lib/utils';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Checkbox } from '@/components/ui/checkbox';
import { Button } from '@/components/ui/button';
import { TaskPriorityPopover } from './TaskPriorityPopover';
import type { Task, Reminder } from '@notoplus/tasks';
import { TaskDurationPopover } from './TaskDurationPopover';
import { TaskReminderPopover } from './TaskReminderPopover';

const ACTION_BTN_BASE_CLASS = 'rounded-full w-8 h-8 active:scale-95';
const INACTIVE_TONE_CLASS = 'text-muted-foreground hover:text-foreground';

function getActionButtonClass(isActive: boolean): string {
  return cn(ACTION_BTN_BASE_CLASS, isActive ? 'text-primary' : INACTIVE_TONE_CLASS);
}

const NOOP_DURATION = () => undefined;
const NOOP_REMINDERS = () => undefined;

interface TaskDetailHeaderProps {
  task: Task;
  taskHasTime?: boolean;
  dateLabel: string;
  onToggleTask: (taskId: string) => void;
  onOpenDateModal: () => void;
  onUpdatePriority: (priority: 'none' | 'low' | 'medium' | 'high' | 'urgent') => void;
  onUpdateDuration?: (duration?: number) => void;
  onUpdateReminders?: (reminders: Reminder[]) => void;
  onOpenDurationModal?: (e: React.MouseEvent) => void;
  onOpenReminderModal?: (e: React.MouseEvent) => void;
  onDeleteTask?: () => void;
  onClose?: () => void;
}

export function TaskDetailHeader({
  task,
  taskHasTime,
  dateLabel,
  onToggleTask,
  onOpenDateModal,
  onUpdatePriority,
  onUpdateDuration,
  onUpdateReminders,
  onOpenDurationModal,
  onOpenReminderModal,
  onClose,
}: TaskDetailHeaderProps) {
  const [isDurationOpen, setIsDurationOpen] = React.useState(false);
  const [isReminderOpen, setIsReminderOpen] = React.useState(false);

  const hasDuration = Boolean(task.duration);
  const hasReminders = Boolean(task.reminders && task.reminders.length > 0);
  const durationBtnClass = getActionButtonClass(hasDuration);
  const reminderBtnClass = getActionButtonClass(hasReminders);

  return (
    <Flex className="p-4 shrink-0 border-b border-border bg-transparent" align="center" justify="between">
      <Flex align="center" gap="md">
        <Checkbox
          checked={task.completed}
          disabled={task.cancelled}
          onCheckedChange={() => onToggleTask(task.id)}
        />
        <Flex
          className="text-sm text-muted-foreground font-medium cursor-pointer hover:text-foreground transition-colors active:scale-95"
          align="center"
          gap="sm"
          onClick={onOpenDateModal}
        >
          <IconCalendarEvent className="w-5 h-5" />
          <Text>{dateLabel}</Text>
        </Flex>
      </Flex>

      <Flex align="center" gap="sm">
        {onOpenDurationModal ? (
          <Button variant="ghost" size="icon" onClick={onOpenDurationModal} className={durationBtnClass}>
            <IconHourglassHigh className="w-5 h-5" />
          </Button>
        ) : (
          <TaskDurationPopover
            open={isDurationOpen}
            onOpenChange={setIsDurationOpen}
            duration={task.duration}
            onChange={onUpdateDuration ?? NOOP_DURATION}
          >
            <Button variant="ghost" size="icon" className={durationBtnClass}>
              <IconHourglassHigh className="w-5 h-5" />
            </Button>
          </TaskDurationPopover>
        )}

        {onOpenReminderModal ? (
          <Button variant="ghost" size="icon" onClick={onOpenReminderModal} className={reminderBtnClass}>
            <IconBell className="w-5 h-5" />
          </Button>
        ) : (
          <TaskReminderPopover
            open={isReminderOpen}
            onOpenChange={setIsReminderOpen}
            reminders={task.reminders ?? []}
            scheduledDate={task.scheduledDate ?? task.dueDate}
            taskHasTime={taskHasTime ?? task.hasTime}
            onChange={onUpdateReminders ?? NOOP_REMINDERS}
          >
            <Button variant="ghost" size="icon" className={reminderBtnClass}>
              <IconBell className="w-5 h-5" />
            </Button>
          </TaskReminderPopover>
        )}

        <TaskPriorityPopover
          variant="icon"
          priority={task.priority ?? 'none'}
          onPriorityChange={onUpdatePriority}
        />
        {onClose && (
          <Button
            variant="ghost"
            size="icon"
            className={getActionButtonClass(false)}
            onClick={onClose}
          >
            <IconX className="w-5 h-5" />
          </Button>
        )}
      </Flex>
    </Flex>
  );
}
