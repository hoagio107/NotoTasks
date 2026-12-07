import { IconTag, IconPlus } from '@tabler/icons-react';
import React, { useMemo, useEffect, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useShallow } from 'zustand/react/shallow';
import { useTasksStore } from '@notoplus/tasks';
import { Box, Text } from '@/components/ui';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { TransparentTextarea } from '@/components/ui/TransparentTextarea';
import { cn } from '@/lib/utils';
import { formatTaskDateRange, formatRepeatText } from '@/utils/taskFormatters';
import { TaskDetailHeader } from '../TaskDetailHeader';
import { TaskDetailFooter } from '../TaskDetailFooter';
import { TaskDetailSubtasks } from '../TaskDetailSubtasks';
import { TaskDescriptionEditor } from '../TaskDescriptionEditor';
import { TaskTagBadge } from '../TaskTagBadge';
import {
  openWidgetTaskDetailPopup,
  registerWidgetDetailPopupListeners,
  type DetailPopupType,
} from './widgetTaskDetailUtils';

function WidgetTaskTagsSection({
  tags,
  onOpenTagsPicker,
}: {
  tags?: string[];
  onOpenTagsPicker: (e: React.MouseEvent) => void;
}) {
  return (
    <Box>
      <Flex align="center" gap="sm" className="mb-2 text-foreground/90">
        <IconTag className="w-4 h-4" />
        <Text className="block text-sm font-semibold">Tags</Text>
      </Flex>
      {tags && tags.length > 0 ? (
        <Box
          className="flex flex-wrap gap-2 cursor-pointer"
          onPointerDown={(e) => e.stopPropagation()}
          onClick={onOpenTagsPicker}
        >
          {tags.map((tag) => (
            <TaskTagBadge key={tag} tagName={tag} />
          ))}
        </Box>
      ) : (
        <Flex
          align="center"
          justify="center"
          direction="col"
          className="w-full rounded-md border border-dashed border-border py-4 text-center mt-1 cursor-pointer hover:bg-muted/30 active:bg-muted/50 transition-colors"
          onClick={onOpenTagsPicker}
        >
          <IconTag className="w-6 h-6 mb-2 opacity-50" />
          <Text className="text-sm font-medium text-foreground mb-1">No tags added</Text>
          <Text className="text-xs text-muted-foreground mb-3 px-4">
            Add tags to organize and easily filter your tasks.
          </Text>
          <Button variant="outline" size="sm" className="h-7 text-xs font-medium px-3 pointer-events-none">
            <IconPlus className="w-3.5 h-3.5 mr-1" /> Add tag
          </Button>
        </Flex>
      )}
    </Box>
  );
}

export function WidgetTaskDetailPanel({
  taskId,
  onClose,
}: {
  taskId: string;
  onClose: () => void;
}) {
  const tasksStore = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      projects: s.projects,
      activeTasksTab: s.activeTasksTab,
      toggleTask: s.toggleTask,
      updateTaskMetadata: s.updateTaskMetadata,
      updateTaskTitle: s.updateTaskTitle,
      duplicateTask: s.duplicateTask,
      selectTask: s.selectTask,
      cancelTask: s.cancelTask,
      deleteTask: s.deleteTask,
    })),
  );
  const allStoreTags = useTasksStore((s) => s.globalTags);

  const task = useMemo(
    () => tasksStore.tasks.find((t) => t.id === taskId) ?? null,
    [taskId, tasksStore.tasks],
  );

  const project = useMemo(() => {
    if (!task?.projectId) return null;
    return tasksStore.projects.find((p) => p.id === task.projectId) ?? null;
  }, [task, tasksStore.projects]);

  const dateLabel = useMemo(
    () => formatTaskDateRange(task?.scheduledDate, task?.dueDate),
    [task?.scheduledDate, task?.dueDate],
  );

  const repeatText = useMemo(
    () => formatRepeatText(task?.repeatConfig),
    [task?.repeatConfig],
  );

  const [isEditModeConfirmed, setIsEditModeConfirmed] = useState(false);

  useEffect(() => {
    setIsEditModeConfirmed(false);
  }, [task?.id]);

  const canEdit = () => {
    if (!task) return false;
    if (tasksStore.activeTasksTab === 'recurring') return true;
    if (task.repeatConfig && !isEditModeConfirmed) {
      setIsEditModeConfirmed(true);
    }
    return true;
  };

  useEffect(() => {
    if (!taskId) return;
    return registerWidgetDetailPopupListeners(taskId);
  }, [taskId]);

  const openPopup = (
    event: React.MouseEvent | Event | null,
    type: DetailPopupType,
    overrideTarget?: HTMLElement | null,
  ) => {
    if (!task) return;
    void openWidgetTaskDetailPopup({
      event,
      type,
      task,
      projects: tasksStore.projects,
      allStoreTags,
      overrideTarget,
    });
  };

  if (!task) return null;

  return (
    <Box className="flex flex-col h-full bg-background relative">
      <Box
        className="h-3 shrink-0 cursor-grab active:cursor-grabbing bg-transparent hover:bg-accent"
        data-tauri-drag-region="true"
        onMouseDown={(e) => {
          if (e.button === 0) getCurrentWindow().startDragging();
        }}
      />

      <TaskDetailHeader
        task={task}
        dateLabel={dateLabel}
        onToggleTask={(id) => tasksStore.toggleTask(id)}
        onOpenDateModal={() => {
          if (canEdit()) openPopup(null, 'date-picker', null);
        }}
        onOpenDurationModal={(e) => {
          if (canEdit()) openPopup(e, 'duration');
        }}
        onOpenReminderModal={(e) => {
          if (canEdit()) openPopup(e, 'reminders');
        }}
        onUpdatePriority={(priority) => {
          if (canEdit()) tasksStore.updateTaskMetadata(task.id, { priority });
        }}
        onClose={onClose}
      />

      <Flex className="flex-1 overflow-y-auto p-6 pt-4" direction="col" gap="md">
        <Flex direction="col" className="gap-1.5">
          <TransparentTextarea
            value={task.title}
            className={cn(
              'w-full text-lg md:text-lg text-foreground font-bold resize-none placeholder:text-muted-foreground min-h-0',
              (task.completed || task.cancelled) && 'line-through text-muted-foreground',
            )}
            placeholder="Task title"
            onChange={(e) => {
              if (canEdit()) tasksStore.updateTaskTitle(task.id, e.target.value);
            }}
            readOnly={false}
          />

          <TaskDescriptionEditor
            value={task.description || ''}
            onChange={(val) => {
              if (canEdit()) tasksStore.updateTaskMetadata(task.id, { description: val });
            }}
          />
        </Flex>

        <TaskDetailSubtasks
          taskId={task.id}
          projectId={task.projectId}
          readOnly={false}
          onEditAttempt={() => canEdit()}
        />

        <WidgetTaskTagsSection
          tags={task.tags}
          onOpenTagsPicker={(e) => {
            e.preventDefault();
            e.stopPropagation();
            if (canEdit()) openPopup(e, 'tags-picker');
          }}
        />
      </Flex>

      <TaskDetailFooter
        task={task}
        project={project ?? undefined}
        repeatText={repeatText}
        onOpenProjectModal={() => {
          if (canEdit()) openPopup(null, 'project-picker');
        }}
        onOpenTags={() => {
          if (canEdit()) openPopup(null, 'tags-picker');
        }}
        onDuplicateTask={async () => {
          const newId = await tasksStore.duplicateTask(task.id);
          if (newId) tasksStore.selectTask(newId);
        }}
        onToggleWontDo={() => tasksStore.cancelTask(task.id)}
        onDeleteTask={() => {
          tasksStore.deleteTask(task.id);
          onClose();
        }}
      />
    </Box>
  );
}
