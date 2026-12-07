import { IconHelp } from '@tabler/icons-react';
import React, { useState, useMemo, useRef } from 'react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { generateId } from '@notoplus/core';
import { useTasksStore, type Reminder, type RepeatConfig } from '@notoplus/tasks';
import { TransparentInput } from '@/components/ui/TransparentInput';
import { TransparentTextarea } from '@/components/ui/TransparentTextarea';
import { TaskAddSubtasks, type SubtaskItem } from './TaskAddSubtasks';
import { TaskAddPropertiesBar } from './TaskAddPropertiesBar';
import { TaskAutocompletePopover, type AutocompleteType } from './TaskAutocompletePopover';
import { FOCUS_DELAY_MS } from '@/constants/timeout';
import {
  computeAutocompleteState,
  persistNewTaskDraft,
  TaskAddFooter,
} from './taskAddUtils';

interface TaskAddContentProps {
  onClose: () => void;
  initialScheduledDate?: number;
  taskId?: string;
}

export function TaskAddContent({ onClose, initialScheduledDate }: TaskAddContentProps) {
  const projects = useTasksStore((s) => s.projects);

  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [scheduledDate, setScheduledDate] = useState<number | undefined>(initialScheduledDate);
  const [dueDate, setDueDate] = useState<number | undefined>(initialScheduledDate);
  const [hasTime, setHasTime] = useState(false);
  const [duration, setDuration] = useState<number | undefined>();
  const [priority, setPriority] = useState<'none' | 'low' | 'medium' | 'high' | 'urgent'>('none');
  const [reminders, setReminders] = useState<Reminder[]>([]);
  const [tags, setTags] = useState<string[]>([]);
  const [projectId, setProjectId] = useState<string | undefined>();
  const [subtasks, setSubtasks] = useState<SubtaskItem[]>([]);
  const [showSubtasksArea, setShowSubtasksArea] = useState(false);
  const [repeatConfig, setRepeatConfig] = useState<RepeatConfig | undefined>();

  const [autocompleteType, setAutocompleteType] = useState<AutocompleteType>(null);
  const [autocompleteQuery, setAutocompleteQuery] = useState('');
  const [mentionStartIndex, setMentionStartIndex] = useState(-1);
  const [caretPos, setCaretPos] = useState({ top: 0, left: 0, height: 0 });
  const [isSaving, setIsSaving] = useState(false);
  const [isProjectPopoverOpen, setIsProjectPopoverOpen] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  const toggleSubtasksArea = () => {
    const lastSubtask = subtasks[subtasks.length - 1];
    if (lastSubtask?.title.trim() === '') return;
    setSubtasks([
      ...subtasks,
      { id: generateId(), title: '', completed: false, subtasks: [] },
    ]);
    setShowSubtasksArea(true);
  };

  const selectedProject = useMemo(() => {
    if (!projectId) return null;
    return projects.find((p) => p.id === projectId) ?? null;
  }, [projectId, projects]);

  const handleClear = () => {
    setTitle('');
    setDescription('');
    setScheduledDate(undefined);
    setDueDate(undefined);
    setHasTime(false);
    setDuration(undefined);
    setPriority('none');
    setReminders([]);
    setTags([]);
    setProjectId(undefined);
    setSubtasks([]);
    setShowSubtasksArea(false);
    setRepeatConfig(undefined);
  };

  const handleTitleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const val = e.target.value;
    setTitle(val);
    const next = computeAutocompleteState(e.target, val, {
      type: autocompleteType,
      query: autocompleteQuery,
      mentionStartIndex,
      caretPos,
    });
    if (next) {
      setAutocompleteType(next.type);
      setAutocompleteQuery(next.query);
      setMentionStartIndex(next.mentionStartIndex);
      setCaretPos(next.caretPos);
    }
  };

  const handleAutocompleteSelect = (type: AutocompleteType, value: string | number) => {
    if (type === 'tag' && !tags.includes(String(value))) {
      setTags([...tags, String(value)]);
    } else if (type === 'project') {
      if (value === '__CREATE_PROJECT__') {
        setIsProjectPopoverOpen(true);
      } else {
        setProjectId(String(value));
      }
    } else if (type === 'date') {
      setScheduledDate(Number(value));
      setDueDate(Number(value));
    }

    const beforeTrigger = title.substring(0, mentionStartIndex - 1);
    const afterTrigger = title.substring(inputRef.current?.selectionStart ?? title.length);
    setTitle(beforeTrigger + afterTrigger);
    setAutocompleteType(null);
    setMentionStartIndex(-1);

    setTimeout(() => {
      if (inputRef.current) {
        inputRef.current.focus();
        inputRef.current.setSelectionRange(beforeTrigger.length, beforeTrigger.length);
      }
    }, FOCUS_DELAY_MS);
  };

  const handleSave = async () => {
    if (!title.trim() || isSaving) return;
    setIsSaving(true);
    try {
      await persistNewTaskDraft({
        title,
        description,
        scheduledDate,
        dueDate,
        hasTime,
        duration,
        priority,
        reminders,
        tags,
        projectId,
        repeatConfig,
        subtasks,
      });
      handleClear();
      onClose();
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Flex direction="col" className="w-full">
      <Flex direction="col" gap="sm">
        <Flex align="start" gap="sm">
          <Box className="relative w-full">
            <TransparentInput
              ref={inputRef}
              value={title}
              onChange={handleTitleChange}
              placeholder='Add task "Buy groceries tomorrow at 5pm p1 #home @shopping !10mb"'
              autoFocus
              onEnter={handleSave}
              className="font-semibold text-lg md:text-lg text-foreground placeholder:text-muted-foreground"
            />
            <TaskAutocompletePopover
              isOpen={autocompleteType !== null}
              type={autocompleteType}
              query={autocompleteQuery}
              caretPos={caretPos}
              onSelect={handleAutocompleteSelect}
              onClose={() => setAutocompleteType(null)}
            />
          </Box>
          <Button variant="ghost" size="icon" className="shrink-0 text-muted-foreground hidden">
            <IconHelp className="w-5 h-5" />
          </Button>
        </Flex>

        <Box>
          <TransparentTextarea
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Add a description..."
            rows={1}
            className="text-sm text-foreground placeholder:text-muted-foreground"
          />
        </Box>

        <TaskAddSubtasks
          subtasks={subtasks}
          showArea={showSubtasksArea}
          onChange={setSubtasks}
          onUpdateShowArea={setShowSubtasksArea}
        />

        <TaskAddPropertiesBar
          scheduledDate={scheduledDate}
          dueDate={dueDate}
          hasTime={hasTime}
          duration={duration}
          priority={priority}
          reminders={reminders}
          tags={tags}
          repeatConfig={repeatConfig}
          subtasksCount={subtasks.length}
          onUpdateScheduledDate={setScheduledDate}
          onUpdateDueDate={setDueDate}
          onUpdateHasTime={setHasTime}
          onUpdateDuration={setDuration}
          onUpdatePriority={setPriority}
          onUpdateReminders={setReminders}
          onUpdateTags={setTags}
          onUpdateRepeatConfig={setRepeatConfig}
          onToggleSubtasks={toggleSubtasksArea}
        />
      </Flex>

      <TaskAddFooter
        isProjectPopoverOpen={isProjectPopoverOpen}
        onProjectPopoverOpenChange={setIsProjectPopoverOpen}
        projectId={projectId}
        onProjectChange={setProjectId}
        selectedProject={selectedProject}
        canSave={Boolean(title.trim())}
        onClear={handleClear}
        onClose={onClose}
        onSave={handleSave}
      />
    </Flex>
  );
}
