import { IconFolder, IconHash, IconTag, IconRepeat } from '@tabler/icons-react';
import React from 'react';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipTrigger, TooltipContent } from '@/components/ui/tooltip';
import { cn } from '@/lib/utils';
import { SubtaskIcon } from '@/components/icons/SubtaskIcon';
import { useTasksStore, type Reminder, type RepeatConfig } from '@notoplus/tasks';
import {
  ACTIVE_BTN_CLASS,
  ACTIVE_ICON_CLASS,
  DateAndTimePropertyButtons,
  DurationAndPriorityButtons,
  IDLE_ICON_CLASS,
  RemindersPropertyButton,
  type AddPopupType,
  type TaskPriorityLevel,
} from './WidgetTaskAddPropertiesBarParts';

interface WidgetTaskAddPropertiesBarProps {
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  duration?: number;
  priority: TaskPriorityLevel;
  reminders: Reminder[];
  tags: string[];
  repeatConfig?: RepeatConfig;
  subtasksCount: number;
  projectId?: string;
  onUpdateScheduledDate: (val?: number) => void;
  onUpdateDueDate: (val?: number) => void;
  onUpdateHasTime: (val: boolean) => void;
  onToggleSubtasks?: () => void;
  openPopup: (e: React.MouseEvent, type: AddPopupType) => void;
}

function TagsRepeatSubtasksButtons({
  tags,
  repeatConfig,
  subtasksCount,
  onToggleSubtasks,
  openPopup,
}: {
  tags: string[];
  repeatConfig?: RepeatConfig;
  subtasksCount: number;
  onToggleSubtasks?: () => void;
  openPopup: (e: React.MouseEvent, type: AddPopupType) => void;
}) {
  const hasTags = tags.length > 0;
  const hasSubtasks = subtasksCount > 0;

  return (
    <>
      {hasTags ? (
        <Box onClick={(e: React.MouseEvent) => openPopup(e, 'tags-picker')}>
          <Tooltip>
            <TooltipTrigger asChild>
              <Button variant="default" size="default" className={cn(ACTIVE_BTN_CLASS, 'active:scale-95')}>
                <IconTag className={ACTIVE_ICON_CLASS} />
                <Text className="text-primary-foreground" weight="medium">{tags.length}</Text>
              </Button>
            </TooltipTrigger>
            <TooltipContent side="top">{tags.map((t) => `#${t}`).join(', ')}</TooltipContent>
          </Tooltip>
        </Box>
      ) : (
        <Box onClick={(e: React.MouseEvent) => openPopup(e, 'tags-picker')}>
          <Button variant="secondary" size="icon" title="Tags">
            <IconTag className={IDLE_ICON_CLASS} />
          </Button>
        </Box>
      )}

      {repeatConfig ? (
        <Box onClick={(e: React.MouseEvent) => openPopup(e, 'repeat')}>
          <Tooltip>
            <TooltipTrigger asChild>
              <Button variant="default" size="icon" className={cn(ACTIVE_BTN_CLASS, 'active:scale-95')}>
                <IconRepeat className="w-4 h-4 -foreground" />
              </Button>
            </TooltipTrigger>
            <TooltipContent side="top">
              <Flex align="center" gap="sm">
                <IconRepeat className="w-4 h-4" />
                <Text className="truncate max-w-32">Repeats: {repeatConfig.repeatUnit}</Text>
              </Flex>
            </TooltipContent>
          </Tooltip>
        </Box>
      ) : (
        <Box onClick={(e: React.MouseEvent) => openPopup(e, 'repeat')}>
          <Button variant="secondary" size="icon" title="IconRepeat">
            <IconRepeat className={IDLE_ICON_CLASS} />
          </Button>
        </Box>
      )}

      {onToggleSubtasks && (
        <Button
          variant={hasSubtasks ? 'default' : 'secondary'}
          size={hasSubtasks ? 'default' : 'icon'}
          onClick={onToggleSubtasks}
          title={hasSubtasks ? undefined : 'Subtasks'}
          className={cn(hasSubtasks && ACTIVE_BTN_CLASS)}
        >
          <SubtaskIcon
            className={hasSubtasks ? 'w-4 h-4 mr-2 text-primary-foreground' : 'w-5 h-5 text-muted-foreground'}
          />
          {hasSubtasks && (
            <Text className="text-primary-foreground" weight="medium">{subtasksCount}</Text>
          )}
        </Button>
      )}
    </>
  );
}

export function WidgetTaskAddPropertiesBar({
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
  onToggleSubtasks,
  projectId,
  openPopup,
}: WidgetTaskAddPropertiesBarProps) {
  const projects = useTasksStore((s) => s.projects);
  const projectName = projects.find((p) => p.id === projectId)?.name;
  const isInbox = !projectId || projectId === 'inbox';

  return (
    <Flex align="center" gap="sm" className="flex-wrap overflow-visible">
      <Box onClick={(e: React.MouseEvent) => openPopup(e, 'project-picker')}>
        <Button
          variant={isInbox ? 'secondary' : 'default'}
          size={isInbox ? 'icon' : 'default'}
          title={isInbox ? 'Project' : undefined}
          className={cn(!isInbox && ACTIVE_BTN_CLASS)}
        >
          {isInbox ? (
            <IconHash className={IDLE_ICON_CLASS} />
          ) : (
            <IconFolder className={cn(ACTIVE_ICON_CLASS, 'fill-current')} />
          )}
          {!isInbox && (
            <Text className="text-primary-foreground truncate max-w-24" weight="medium">
              {projectName}
            </Text>
          )}
        </Button>
      </Box>

      <DateAndTimePropertyButtons
        scheduledDate={scheduledDate}
        dueDate={dueDate}
        hasTime={hasTime}
        onClearDate={() => {
          onUpdateScheduledDate(undefined);
          onUpdateDueDate(undefined);
          onUpdateHasTime(false);
        }}
        onClearTime={() => onUpdateHasTime(false)}
        openPopup={openPopup}
      />

      <DurationAndPriorityButtons
        duration={duration}
        priority={priority}
        openPopup={openPopup}
      />

      <RemindersPropertyButton remindersCount={reminders.length} openPopup={openPopup} />

      <TagsRepeatSubtasksButtons
        tags={tags}
        repeatConfig={repeatConfig}
        subtasksCount={subtasksCount}
        onToggleSubtasks={onToggleSubtasks}
        openPopup={openPopup}
      />
    </Flex>
  );
}
