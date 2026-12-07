import React from 'react';
import { IconTag, IconPlus } from '@tabler/icons-react';
import type { Reminder, RepeatConfig, Task } from '@notoplus/tasks';
import { Box, Text } from '@/components/ui';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { TaskTagBadge } from './TaskTagBadge';
import { TaskDatePickerPopover } from './TaskDatePickerPopover';
import { TaskProjectPopover } from './TaskProjectPopover';
import { TaskRepeatPopover } from './TaskRepeatPopover';
import { TaskTagsPopover } from './TaskTagsPopover';
import { TaskRepeatEditConfirmPopover } from './TaskRepeatEditConfirmPopover';

const ANCHOR_BOX_CLASS = 'absolute top-1/2 left-1/2 w-0 h-0';

interface TaskDetailTagsSectionProps {
  tags?: string[];
  onOpenTagsModal: () => void;
}

export function TaskDetailTagsSection({ tags, onOpenTagsModal }: TaskDetailTagsSectionProps) {
  const hasTags = Boolean(tags && tags.length > 0);

  return (
    <Box>
      <Flex align="center" gap="sm" className="mb-2 text-foreground/90">
        <IconTag className="w-4 h-4" />
        <Text className="block text-sm font-semibold">Tags</Text>
      </Flex>
      {hasTags ? (
        <Box
          className="flex flex-wrap gap-2 cursor-pointer"
          onPointerDown={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.preventDefault();
            e.stopPropagation();
            onOpenTagsModal();
          }}
        >
          {tags?.map((tag) => (
            <TaskTagBadge key={tag} tagName={tag} />
          ))}
        </Box>
      ) : (
        <Flex
          align="center"
          justify="center"
          direction="col"
          className="w-full rounded-md border border-dashed border-border py-4 text-center mt-1"
        >
          <IconTag className="w-6 h-6 mb-2 opacity-50" />
          <Text className="text-sm font-medium text-foreground mb-1">No tags added</Text>
          <Text className="text-xs text-muted-foreground mb-3 px-4">
            Add tags to organize and easily filter your tasks.
          </Text>
          <Button
            variant="outline"
            size="sm"
            className="h-7 text-xs font-medium px-3"
            onClick={(e) => {
              e.preventDefault();
              e.stopPropagation();
              onOpenTagsModal();
            }}
          >
            <IconPlus className="w-3.5 h-3.5 mr-1" /> Add tag
          </Button>
        </Flex>
      )}
    </Box>
  );
}

interface TaskDetailPopoversProps {
  task: Task;
  hasEffectiveTime: boolean;
  isDateModalOpen: boolean;
  onDateModalOpenChange: (open: boolean) => void;
  isProjectModalOpen: boolean;
  onProjectModalOpenChange: (open: boolean) => void;
  isRepeatModalOpen: boolean;
  onRepeatModalOpenChange: (open: boolean) => void;
  isTagsModalOpen: boolean;
  onTagsModalOpenChange: (open: boolean) => void;
  isEditDialogOpen: boolean;
  onEditDialogOpenChange: (open: boolean) => void;
  onUpdateDate: (startTs?: number, hasStartTime?: boolean, endTs?: number) => void;
  onUpdateReminders: (reminders: Reminder[]) => void;
  onUpdateRepeat: (config?: RepeatConfig) => void;
  onUpdateDuration: (duration?: number) => void;
  onUpdateProject: (projectId?: string) => void;
  onUpdateTags: (tags: string[]) => void;
  onConfirmInstance: () => void;
  onConfirmBase: () => void;
}

export function TaskDetailPopovers({
  task,
  hasEffectiveTime,
  isDateModalOpen,
  onDateModalOpenChange,
  isProjectModalOpen,
  onProjectModalOpenChange,
  isRepeatModalOpen,
  onRepeatModalOpenChange,
  isTagsModalOpen,
  onTagsModalOpenChange,
  isEditDialogOpen,
  onEditDialogOpenChange,
  onUpdateDate,
  onUpdateReminders,
  onUpdateRepeat,
  onUpdateDuration,
  onUpdateProject,
  onUpdateTags,
  onConfirmInstance,
  onConfirmBase,
}: TaskDetailPopoversProps) {
  return (
    <>
      <TaskDatePickerPopover
        open={isDateModalOpen}
        onOpenChange={onDateModalOpenChange}
        scheduledDate={task.scheduledDate}
        dueDate={task.scheduledDate !== task.dueDate ? task.dueDate : undefined}
        hasTime={hasEffectiveTime}
        reminders={task.reminders}
        repeatConfig={task.repeatConfig}
        duration={task.duration}
        onChange={(d, t, e) => onUpdateDate(d, t || false, e)}
        onUpdateReminders={onUpdateReminders}
        onUpdateRepeatConfig={(val) => onUpdateRepeat(val as RepeatConfig | undefined)}
        onUpdateDuration={onUpdateDuration}
        showExtraOptions={false}
      >
        <Box className={ANCHOR_BOX_CLASS} />
      </TaskDatePickerPopover>

      <TaskProjectPopover
        open={isProjectModalOpen}
        onOpenChange={onProjectModalOpenChange}
        projectId={task.projectId}
        onChange={onUpdateProject}
      >
        <Box className={ANCHOR_BOX_CLASS} />
      </TaskProjectPopover>

      <TaskRepeatPopover
        open={isRepeatModalOpen}
        onOpenChange={onRepeatModalOpenChange}
        repeatConfig={task.repeatConfig}
        scheduledDate={task.scheduledDate}
        onChange={onUpdateRepeat}
      >
        <Box className={ANCHOR_BOX_CLASS} />
      </TaskRepeatPopover>

      <TaskTagsPopover
        open={isTagsModalOpen}
        onOpenChange={onTagsModalOpenChange}
        tags={task.tags ?? []}
        onChange={onUpdateTags}
      >
        <Box className={ANCHOR_BOX_CLASS} />
      </TaskTagsPopover>

      <TaskRepeatEditConfirmPopover
        open={isEditDialogOpen}
        onOpenChange={onEditDialogOpenChange}
        onConfirmInstance={onConfirmInstance}
        onConfirmBase={onConfirmBase}
      >
        <Box className={ANCHOR_BOX_CLASS} />
      </TaskRepeatEditConfirmPopover>
    </>
  );
}
