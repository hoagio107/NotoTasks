import { IconSquareCheck } from '@tabler/icons-react';
import { Box, Text } from '@/components/ui';
import React, { useState, useMemo, useEffect, useRef } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { cn } from '@/lib/utils';
import {
  hasExplicitTime,
  startOfDay,
  useTasksStore,
  type RecurringDeleteScope,
  type RepeatConfig,
  type Reminder,
} from '@notoplus/tasks';

import { TaskDetailHeader } from './TaskDetailHeader';
import { TaskDetailFooter } from './TaskDetailFooter';
import { TaskDetailSubtasks } from './TaskDetailSubtasks';
import { TaskDescriptionEditor } from './TaskDescriptionEditor';
import { TransparentTextarea } from '@/components/ui/TransparentTextarea';
import { TaskDetailTagsSection, TaskDetailPopovers } from './TaskDetailPopovers';
import { formatTaskDateRange, formatRepeatText } from '@/utils/taskFormatters';

export function TaskDetailPanel({ onClose }: { taskId?: string; onClose?: () => void }) {
  const tasksStore = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      projects: s.projects,
      selectedTaskId: s.selectedTaskId,
      activeTasksTab: s.activeTasksTab,
      splitRecurringTask: s.splitRecurringTask,
      updateTaskTitle: s.updateTaskTitle,
      updateTaskMetadata: s.updateTaskMetadata,
      deleteTask: s.deleteTask,
      toggleTask: s.toggleTask,
      duplicateTask: s.duplicateTask,
      selectTask: s.selectTask,
      cancelTask: s.cancelTask,
    })),
  );

  const task = useMemo(() => {
    if (!tasksStore.selectedTaskId) return null;
    return tasksStore.tasks.find((t) => t.id === tasksStore.selectedTaskId) ?? null;
  }, [tasksStore.selectedTaskId, tasksStore.tasks]);

  const project = useMemo(() => {
    if (!task?.projectId) return null;
    return tasksStore.projects.find((p) => p.id === task.projectId) ?? null;
  }, [task, tasksStore.projects]);

  const dateLabel = useMemo(
    () => formatTaskDateRange(task?.scheduledDate, task?.dueDate),
    [task?.scheduledDate, task?.dueDate],
  );

  const repeatText = useMemo(() => formatRepeatText(task?.repeatConfig), [task?.repeatConfig]);

  const [isDateModalOpen, setIsDateModalOpen] = useState(false);
  const [isProjectModalOpen, setIsProjectModalOpen] = useState(false);
  const [isRepeatModalOpen, setIsRepeatModalOpen] = useState(false);
  const [isTagsModalOpen, setIsTagsModalOpen] = useState(false);

  const [isEditDialogOpen, setIsEditDialogOpen] = useState(false);
  const [isEditModeConfirmed, setIsEditModeConfirmed] = useState(false);
  const pendingEditActionRef = useRef<(() => void) | null>(null);

  const [titleDraft, setTitleDraft] = useState('');
  const [description, setDescription] = useState('');

  useEffect(() => {
    setIsEditModeConfirmed(false);
    pendingEditActionRef.current = null;
  }, [task?.id]);

  useEffect(() => {
    if (task) {
      setTitleDraft(task.title);
      setDescription(task.description || '');
    }
  }, [task]);

  const guardEditMode = (action: () => void): boolean => {
    if (!task) return false;
    if (tasksStore.activeTasksTab === 'recurring' || !task.repeatConfig || isEditModeConfirmed) {
      action();
      return true;
    }
    pendingEditActionRef.current = action;
    setIsEditDialogOpen(true);
    return false;
  };

  const checkEditMode = () => {
    if (!task) return false;
    if (tasksStore.activeTasksTab === 'recurring' || !task.repeatConfig || isEditModeConfirmed) {
      return true;
    }
    setIsEditDialogOpen(true);
    return false;
  };

  const flushPendingEdit = () => {
    const pending = pendingEditActionRef.current;
    pendingEditActionRef.current = null;
    pending?.();
  };

  const handleConfirmInstance = async () => {
    if (task) {
      await tasksStore.splitRecurringTask(task.id);
      setIsEditModeConfirmed(true);
      setIsEditDialogOpen(false);
      flushPendingEdit();
    }
  };

  const handleConfirmBase = () => {
    setIsEditModeConfirmed(true);
    setIsEditDialogOpen(false);
    flushPendingEdit();
  };

  const handleEditDialogOpenChange = (open: boolean) => {
    setIsEditDialogOpen(open);
    if (!open && task) {
      pendingEditActionRef.current = null;
      setTitleDraft(task.title);
      setDescription(task.description || '');
    }
  };

  const handleTitleChange = (e: React.ChangeEvent<HTMLTextAreaElement>) => {
    if (!task) return;
    const nextTitle = e.target.value;
    setTitleDraft(nextTitle);
    const targetId = task.id;
    guardEditMode(() => {
      void tasksStore.updateTaskTitle(targetId, nextTitle);
    });
  };

  const updatePriority = (priority: 'none' | 'low' | 'medium' | 'high' | 'urgent' | undefined) => {
    if (!task) return;
    const targetId = task.id;
    guardEditMode(() => {
      void tasksStore.updateTaskMetadata(targetId, { priority });
    });
  };

  const updateDescription = (desc: string) => {
    if (!task) return;
    setDescription(desc);
    const targetId = task.id;
    guardEditMode(() => {
      void tasksStore.updateTaskMetadata(targetId, { description: desc });
    });
  };

  const updateDuration = (duration?: number) => {
    if (!task) return;
    const targetId = task.id;
    guardEditMode(() => {
      void tasksStore.updateTaskMetadata(targetId, { duration });
    });
  };

  const updateReminders = (reminders: Reminder[]) => {
    if (!task) return;
    const targetId = task.id;
    guardEditMode(() => {
      void tasksStore.updateTaskMetadata(targetId, { reminders });
    });
  };

  const updateDate = (startTs?: number, hasStartTime?: boolean, endTs?: number) => {
    if (!task) return;
    const targetId = task.id;
    const normalizedStart =
      startTs !== undefined && hasStartTime === false ? startOfDay(startTs) : startTs;
    const normalizedEnd =
      endTs !== undefined && hasStartTime === false ? startOfDay(endTs) : endTs;
    guardEditMode(() => {
      void tasksStore.updateTaskMetadata(targetId, {
        scheduledDate: normalizedStart,
        dueDate: normalizedEnd ?? normalizedStart,
        hasTime: Boolean(normalizedStart && hasStartTime),
      });
    });
  };

  const updateProject = (pid?: string) => {
    if (!task) return;
    const targetId = task.id;
    guardEditMode(() => {
      void tasksStore.updateTaskMetadata(targetId, { projectId: pid });
    });
  };

  const updateTags = (tags: string[]) => {
    if (!task) return;
    const targetId = task.id;
    guardEditMode(() => {
      void tasksStore.updateTaskMetadata(targetId, { tags });
    });
  };

  const updateRepeat = (config?: RepeatConfig) => {
    if (!task) return;
    void tasksStore.updateTaskMetadata(task.id, { repeatConfig: config });
  };

  const handleDeleteTask = (scope?: RecurringDeleteScope) => {
    if (!task) return;
    const effectiveScope = tasksStore.activeTasksTab === 'recurring' ? 'series' : scope;
    void tasksStore.deleteTask(task.id, effectiveScope);
  };

  if (!task) {
    return (
      <Box className="flex h-full items-center justify-center bg-card p-8">
        <Flex direction="col" align="center" className="mx-auto max-w-md text-center">
          <IconSquareCheck strokeWidth={1.5} className="h-12 w-12 opacity-50" />
          <Text as="h3" className="mt-4 text-lg font-semibold text-foreground">
            No task selected
          </Text>
          <Text as="p" className="mb-4 mt-2 text-sm text-muted-foreground">
            Select a task from the list to view its details, subtasks, and properties.
          </Text>
        </Flex>
      </Box>
    );
  }

  const hasEffectiveTime = Boolean(
    task.hasTime ?? hasExplicitTime(task.scheduledDate ?? task.dueDate),
  );

  return (
    <Box className="flex flex-col h-full bg-card overflow-hidden relative transition-all duration-300">
      <TaskDetailHeader
        task={task}
        taskHasTime={hasEffectiveTime}
        dateLabel={dateLabel}
        onToggleTask={tasksStore.toggleTask}
        onOpenDateModal={() => {
          guardEditMode(() => setIsDateModalOpen(true));
        }}
        onUpdatePriority={updatePriority}
        onUpdateDuration={updateDuration}
        onUpdateReminders={updateReminders}
        onDeleteTask={() => handleDeleteTask()}
        onClose={onClose}
      />

      <Flex className="flex-1 overflow-y-auto p-6" direction="col" gap="md">
        <Flex direction="col" className="gap-1.5">
          <TransparentTextarea
            value={titleDraft}
            className={cn(
              'w-full text-lg md:text-lg text-foreground font-bold resize-none placeholder:text-muted-foreground min-h-0',
              (task.completed || task.cancelled) && 'line-through text-muted-foreground',
            )}
            placeholder="Task title"
            onChange={handleTitleChange}
          />
          <TaskDescriptionEditor value={description} onChange={updateDescription} />
        </Flex>

        <TaskDetailSubtasks
          taskId={task.id}
          projectId={task.projectId}
          readOnly={!task}
          onEditAttempt={checkEditMode}
        />

        <TaskDetailTagsSection
          tags={task.tags}
          onOpenTagsModal={() => {
            guardEditMode(() => setIsTagsModalOpen(true));
          }}
        />
      </Flex>

      <TaskDetailFooter
        task={task}
        project={project ?? undefined}
        repeatText={repeatText}
        isRecurringSeriesTab={tasksStore.activeTasksTab === 'recurring'}
        onOpenProjectModal={() => {
          guardEditMode(() => setIsProjectModalOpen(true));
        }}
        onOpenRepeatModal={() => setIsRepeatModalOpen(true)}
        onUpdateTags={updateTags}
        onDuplicateTask={async () => {
          const newId = await tasksStore.duplicateTask(task.id);
          if (newId) tasksStore.selectTask(newId);
        }}
        onToggleWontDo={() => tasksStore.cancelTask(task.id)}
        onDeleteTask={handleDeleteTask}
      />

      <TaskDetailPopovers
        task={task}
        hasEffectiveTime={hasEffectiveTime}
        isDateModalOpen={isDateModalOpen}
        onDateModalOpenChange={setIsDateModalOpen}
        isProjectModalOpen={isProjectModalOpen}
        onProjectModalOpenChange={setIsProjectModalOpen}
        isRepeatModalOpen={isRepeatModalOpen}
        onRepeatModalOpenChange={setIsRepeatModalOpen}
        isTagsModalOpen={isTagsModalOpen}
        onTagsModalOpenChange={setIsTagsModalOpen}
        isEditDialogOpen={isEditDialogOpen}
        onEditDialogOpenChange={handleEditDialogOpenChange}
        onUpdateDate={updateDate}
        onUpdateReminders={updateReminders}
        onUpdateRepeat={updateRepeat}
        onUpdateDuration={updateDuration}
        onUpdateProject={updateProject}
        onUpdateTags={updateTags}
        onConfirmInstance={handleConfirmInstance}
        onConfirmBase={handleConfirmBase}
      />
    </Box>
  );
}
