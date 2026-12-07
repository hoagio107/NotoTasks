import { IconInbox } from '@tabler/icons-react';
import React from 'react';
import { generateId } from '@notoplus/core';
import { startOfDay, useTasksStore, type Project, type Reminder, type RepeatConfig } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { getCaretCoordinates } from '@/utils/caretCoordinates';
import { ProjectIcon } from './ProjectIcon';
import { TaskProjectPopover } from './TaskProjectPopover';
import type { SubtaskItem } from './TaskAddSubtasks';
import type { AutocompleteType } from './TaskAutocompletePopover';

const TRIGGER_CHAR_TO_TYPE: Record<string, Exclude<AutocompleteType, null>> = {
  '#': 'tag',
  '@': 'project',
  '!': 'date',
};

export interface AutocompleteStateSnapshot {
  type: AutocompleteType;
  query: string;
  mentionStartIndex: number;
  caretPos: { top: number; left: number; height: number };
}

export function computeAutocompleteState(
  target: HTMLInputElement,
  val: string,
  current: AutocompleteStateSnapshot,
): AutocompleteStateSnapshot | null {
  const caret = target.selectionStart ?? 0;

  if (current.type !== null && current.mentionStartIndex !== -1) {
    if (caret < current.mentionStartIndex) {
      return { ...current, type: null };
    }
    const textAfterTrigger = val.substring(current.mentionStartIndex, caret);
    if (textAfterTrigger.includes(' ') && current.type !== 'date') {
      return { ...current, type: null };
    }
    return {
      ...current,
      query: textAfterTrigger,
      caretPos: getCaretCoordinates(target, caret),
    };
  }

  const lastChar = val.substring(caret - 1, caret);
  const triggerType = TRIGGER_CHAR_TO_TYPE[lastChar];
  if (!triggerType) return null;

  const prevChar = val.substring(caret - 2, caret - 1);
  if (prevChar && prevChar !== ' ' && prevChar !== '\n') return null;

  return {
    type: triggerType,
    mentionStartIndex: caret,
    query: '',
    caretPos: getCaretCoordinates(target, caret),
  };
}

function collectSubtasksToAdd(
  subtasks: SubtaskItem[],
  parentTaskId: string,
): Array<{ tempKey?: string; title: string; parentId: string }> {
  const toAdd: Array<{ tempKey?: string; title: string; parentId: string }> = [];
  for (const subtask of subtasks) {
    const trimmed = subtask.title.trim();
    if (!trimmed) continue;
    const tempKey = subtask.id || generateId();
    toAdd.push({ tempKey, title: trimmed, parentId: parentTaskId });
    for (const nested of subtask.subtasks ?? []) {
      const nestedTrimmed = nested.title.trim();
      if (nestedTrimmed) {
        toAdd.push({ title: nestedTrimmed, parentId: tempKey });
      }
    }
  }
  return toAdd;
}

export interface NewTaskDraftPayload {
  title: string;
  description: string;
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  duration?: number;
  priority: 'none' | 'low' | 'medium' | 'high' | 'urgent';
  reminders: Reminder[];
  tags: string[];
  projectId?: string;
  repeatConfig?: RepeatConfig;
  subtasks: SubtaskItem[];
}

export async function persistNewTaskDraft(draft: NewTaskDraftPayload): Promise<void> {
  const storeActions = useTasksStore.getState();
  for (const tag of draft.tags) {
    await storeActions.upsertGlobalTag(tag);
  }

  const normalizedScheduled =
    draft.scheduledDate !== undefined && !draft.hasTime
      ? startOfDay(draft.scheduledDate)
      : draft.scheduledDate;
  const normalizedDue =
    draft.dueDate !== undefined && !draft.hasTime
      ? startOfDay(draft.dueDate)
      : (draft.dueDate ?? normalizedScheduled);

  const newTaskId = await storeActions.addTask(draft.title.trim(), {
    description: draft.description.trim() || undefined,
    scheduledDate: normalizedScheduled,
    dueDate: normalizedDue,
    hasTime: Boolean(normalizedScheduled && draft.hasTime),
    duration: draft.duration,
    priority: draft.priority,
    reminders: draft.reminders.length > 0 ? draft.reminders : undefined,
    tags: draft.tags.length > 0 ? draft.tags : undefined,
    projectId: draft.projectId,
    repeatConfig: draft.repeatConfig,
  });

  if (draft.subtasks.length > 0) {
    const toAdd = collectSubtasksToAdd(draft.subtasks, newTaskId);
    if (toAdd.length > 0) {
      await storeActions.saveTaskWithSubtasks(newTaskId, {}, { toAdd });
    }
  }
}

function renderSelectedProjectBadgeIcon(project: Project | null) {
  if (!project) {
    return (
      <Box className="w-4 h-4 shrink-0 flex items-center justify-center">
        <IconInbox className="w-4 h-4" />
      </Box>
    );
  }
  return (
    <ProjectIcon
      icon={project.icon}
      colorClass={project.colorClass}
      sizeClass="w-4 h-4"
    />
  );
}

interface TaskAddFooterProps {
  isProjectPopoverOpen: boolean;
  onProjectPopoverOpenChange: (open: boolean) => void;
  projectId?: string;
  onProjectChange: (projectId?: string) => void;
  selectedProject: Project | null;
  canSave: boolean;
  onClear: () => void;
  onClose: () => void;
  onSave: () => void;
}

export function TaskAddFooter({
  isProjectPopoverOpen,
  onProjectPopoverOpenChange,
  projectId,
  onProjectChange,
  selectedProject,
  canSave,
  onClear,
  onClose,
  onSave,
}: TaskAddFooterProps) {
  const selectedProjectName = selectedProject ? selectedProject.name : 'No Project';

  return (
    <Flex align="center" justify="between" className="mt-2 pt-2 border-t border-border">
      <TaskProjectPopover
        open={isProjectPopoverOpen}
        onOpenChange={onProjectPopoverOpenChange}
        projectId={projectId}
        onChange={onProjectChange}
      >
        <Button
          variant="outline"
          className="px-2 shadow-none transition-colors border-border text-foreground hover:bg-accent hover:text-accent-foreground active:scale-95 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground"
        >
          <Flex align="center" gap="sm">
            {renderSelectedProjectBadgeIcon(selectedProject)}
            <Text className="text-sm font-medium truncate max-w-40 text-foreground">
              {selectedProjectName}
            </Text>
          </Flex>
        </Button>
      </TaskProjectPopover>

      <Flex align="center" gap="sm">
        <Button
          variant="ghost"
          className="font-semibold text-destructive hover:text-destructive hover:bg-destructive/20 active:scale-95"
          onClick={onClear}
        >
          Clear
        </Button>
        <Button variant="outline" className="font-semibold" onClick={onClose}>
          Cancel
        </Button>
        <Button
          variant="default"
          className="font-semibold bg-primary text-primary-foreground hover:bg-primary/90 active:scale-95"
          disabled={!canSave}
          onClick={onSave}
        >
          Add task
        </Button>
      </Flex>
    </Flex>
  );
}
