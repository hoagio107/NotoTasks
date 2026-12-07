import { IconPlus, IconGripVertical } from '@tabler/icons-react';
import React, { useState, useRef, useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { LogicalSize } from '@tauri-apps/api/dpi';
import { useTasksStore, type Reminder, type RepeatConfig } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { TransparentInput } from '@/components/ui/TransparentInput';
import { Popover, PopoverTrigger, PopoverContent } from '@/components/ui/popover';
import { SubtaskIcon } from '@/components/icons/SubtaskIcon';
import { cn } from '@/lib/utils';
import { WidgetConfigModal } from './WidgetConfigModal';
import { TaskAddPropertiesBar } from '../TaskAddPropertiesBar';
import { TaskProjectPopover } from '../TaskProjectPopover';
import { TaskAddSubtasks, type SubtaskItem } from '../TaskAddSubtasks';
import {
  expandWidgetBarWindow,
  isRadixOverlayElement,
  shrinkWidgetBarWindow,
  submitWidgetBarDraft,
  WidgetAddProjectButton,
} from './widgetAddTaskBarUtils';

const BLUR_CLOSE_DELAY_MS = 150;
const SETTINGS_GEAR_PATH =
  'M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z';

export function WidgetAddTaskBar({
  widgetId,
  initialTitle = '',
  onCancel,
  autoFocus = true,
}: {
  widgetId: string;
  initialTitle?: string;
  onCancel: () => void;
  autoFocus?: boolean;
}) {
  const addTask = useTasksStore((s) => s.addTask);

  const [title, setTitle] = useState(initialTitle);
  const [scheduledDate, setScheduledDate] = useState<number>();
  const [dueDate, setDueDate] = useState<number>();
  const [hasTime, setHasTime] = useState(false);
  const [priority, setPriority] = useState<'none' | 'low' | 'medium' | 'high' | 'urgent'>('none');
  const [projectId, setProjectId] = useState<string>('inbox');
  const [tags, setTags] = useState<string[]>([]);
  const [reminders, setReminders] = useState<Reminder[]>([]);
  const [repeatConfig, setRepeatConfig] = useState<RepeatConfig>();
  const [duration, setDuration] = useState<number>();

  const [subtasks, setSubtasks] = useState<SubtaskItem[]>([]);
  const [showSubtasksArea, setShowSubtasksArea] = useState(false);
  const [isHoveringIcon, setIsHoveringIcon] = useState(false);
  const [isFocused, setIsFocused] = useState(false);
  const blurTimeoutRef = useRef<number | null>(null);

  const [isPropertiesModalOpen, setIsPropertiesModalOpen] = useState(false);
  const [isProjectModalOpen, setIsProjectModalOpen] = useState(false);
  const [isConfigOpen, setIsConfigOpen] = useState(false);

  const isAnyModalOpen = isPropertiesModalOpen || isProjectModalOpen || isConfigOpen;
  const showIcons = isFocused || title.trim().length > 0 || showSubtasksArea || isAnyModalOpen;

  const originalWidthRef = useRef<number | null>(null);
  const originalHeightRef = useRef<number | null>(null);
  const isExpandedRef = useRef(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (isFocused) inputRef.current?.focus();
  }, [isFocused]);

  useEffect(() => {
    const handleDocumentClick = (e: MouseEvent) => {
      const target = e.target as Element;
      if (isRadixOverlayElement(target)) return;
      if (!containerRef.current?.contains(target) && title.trim() === '') {
        onCancel();
      }
    };
    document.addEventListener('mousedown', handleDocumentClick);
    return () => document.removeEventListener('mousedown', handleDocumentClick);
  }, [title, onCancel]);

  useEffect(() => {
    return () => {
      if (isExpandedRef.current && originalWidthRef.current !== null && originalHeightRef.current !== null) {
        getCurrentWindow()
          .setSize(new LogicalSize(originalWidthRef.current, originalHeightRef.current))
          .catch(() => undefined);
        isExpandedRef.current = false;
        originalWidthRef.current = null;
        originalHeightRef.current = null;
      }
    };
  }, []);

  useEffect(() => {
    const refs = { originalWidthRef, originalHeightRef, isExpandedRef };
    if (showIcons) {
      void expandWidgetBarWindow(refs);
    } else {
      void shrinkWidgetBarWindow(refs);
    }
  }, [showIcons]);

  const resetFormState = () => {
    setTitle('');
    setScheduledDate(undefined);
    setDueDate(undefined);
    setHasTime(false);
    setPriority('none');
    setProjectId('inbox');
    setTags([]);
    setReminders([]);
    setRepeatConfig(undefined);
    setDuration(undefined);
    setSubtasks([]);
    setShowSubtasksArea(false);
  };

  const handleKeyDown = async (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && title.trim()) {
      await submitWidgetBarDraft(addTask, {
        title,
        scheduledDate,
        dueDate,
        hasTime,
        priority,
        projectId,
        tags,
        reminders,
        repeatConfig,
        duration,
        subtasks,
      });
      resetFormState();
      onCancel();
    } else if (e.key === 'Escape') {
      onCancel();
    }
  };

  return (
    <Flex
      ref={containerRef}
      direction="col"
      className={cn(
        'px-3 mx-3 bg-muted rounded-lg mb-2 relative shrink-0 transition-all duration-300 min-h-10',
        showIcons ? 'py-2' : 'justify-center',
      )}
      onFocus={() => {
        if (blurTimeoutRef.current !== null) {
          window.clearTimeout(blurTimeoutRef.current);
          blurTimeoutRef.current = null;
        }
        setIsFocused(true);
      }}
      onBlur={(e) => {
        const relatedTarget = e.relatedTarget as Element | null;
        if (isRadixOverlayElement(relatedTarget)) return;
        if (!containerRef.current?.contains(relatedTarget as Node)) {
          blurTimeoutRef.current = window.setTimeout(() => {
            setIsFocused(false);
            blurTimeoutRef.current = null;
          }, BLUR_CLOSE_DELAY_MS);
        }
      }}
    >
      <Flex align="center" className="w-full">
        <Box
          className="mr-2 shrink-0 cursor-grab w-4 h-4 flex items-center justify-center text-muted-foreground hover:text-foreground transition-colors"
          data-tauri-drag-region
        >
          <IconGripVertical className="w-4 h-4 pointer-events-none" />
        </Box>
        <Box
          className="mr-3 shrink-0 cursor-pointer w-4 h-4 flex items-center justify-center text-muted-foreground hover:text-foreground transition-colors active:scale-95"
          onMouseEnter={() => setIsHoveringIcon(true)}
          onMouseLeave={() => setIsHoveringIcon(false)}
          onClick={() => {
            setShowSubtasksArea(true);
            if (subtasks.length === 0) {
              setSubtasks([{ id: crypto.randomUUID(), title: '', completed: false, subtasks: [] }]);
            }
          }}
        >
          {isHoveringIcon ? <SubtaskIcon className="w-4 h-4" /> : <IconPlus className="w-4 h-4" />}
        </Box>

        <TransparentInput
          ref={inputRef}
          autoFocus={autoFocus}
          className="flex-1 bg-transparent border-none outline-none text-sm text-foreground placeholder:text-muted-foreground min-w-0"
          placeholder="Add task (Enter to save)"
          value={title}
          onChange={(e: React.ChangeEvent<HTMLInputElement>) => setTitle(e.target.value)}
          onKeyDown={handleKeyDown}
        />

        <Popover open={isConfigOpen} onOpenChange={setIsConfigOpen}>
          <PopoverTrigger asChild>
            <Box
              className={cn(
                'ml-3 shrink-0 cursor-pointer w-6 h-6 flex items-center justify-center transition-colors rounded-md active:scale-95',
                isConfigOpen
                  ? 'bg-accent text-accent-foreground'
                  : 'text-muted-foreground hover:text-foreground hover:bg-accent',
              )}
              title="Widget Settings"
            >
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="w-4 h-4">
                <circle cx="12" cy="12" r="3" />
                <path d={SETTINGS_GEAR_PATH} />
              </svg>
            </Box>
          </PopoverTrigger>
          <PopoverContent
            align="end"
            side="bottom"
            sideOffset={8}
            className="w-fit !p-0 !border-none !bg-transparent !shadow-none !ring-0 z-50"
          >
            <WidgetConfigModal widgetId={widgetId} isStandalone={false} onClose={() => setIsConfigOpen(false)} />
          </PopoverContent>
        </Popover>
      </Flex>

      {showSubtasksArea && (
        <Box className="pl-[52px]">
          <TaskAddSubtasks
            subtasks={subtasks}
            showArea={showSubtasksArea}
            onChange={setSubtasks}
            onUpdateShowArea={setShowSubtasksArea}
          />
        </Box>
      )}

      <Box
        className={cn(
          'shrink-0 overflow-hidden transition-all duration-300',
          showIcons ? 'opacity-100 max-w-full mt-2' : 'opacity-0 max-w-0 h-0 pointer-events-none',
        )}
      >
        <Flex align="center" gap="xs" className="flex-wrap">
          <TaskProjectPopover
            projectId={projectId}
            onChange={(id) => setProjectId(id ?? 'inbox')}
            onOpenChange={setIsProjectModalOpen}
          >
            <WidgetAddProjectButton projectId={projectId} />
          </TaskProjectPopover>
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
            onToggleSubtasks={() => {
              const lastSubtask = subtasks[subtasks.length - 1];
              if (lastSubtask?.title.trim() === '') return;
              setSubtasks([...subtasks, { id: crypto.randomUUID(), title: '', completed: false, subtasks: [] }]);
              setShowSubtasksArea(true);
            }}
            onUpdateScheduledDate={setScheduledDate}
            onUpdateDueDate={setDueDate}
            onUpdateHasTime={setHasTime}
            onUpdateDuration={setDuration}
            onUpdatePriority={setPriority}
            onUpdateReminders={setReminders}
            onUpdateTags={setTags}
            onUpdateRepeatConfig={setRepeatConfig}
            className="!mt-0"
            onModalStateChange={setIsPropertiesModalOpen}
          />
        </Flex>
      </Box>
    </Flex>
  );
}
