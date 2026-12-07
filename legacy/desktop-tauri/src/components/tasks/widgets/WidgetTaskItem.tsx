import { IconGripVertical } from '@tabler/icons-react';
import React, { useMemo } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { useTasksStore, type Task } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Checkbox } from '@/components/ui/checkbox';
import { ACTION_DELAY_MS } from '@/constants/timeout';
import { playCompletionSound } from '@/utils/audio';
import { TaskRepeatEditConfirmPopover } from '../TaskRepeatEditConfirmPopover';
import { WidgetContextMenuWrapper } from './WidgetContextMenuWrapper';
import {
  getWidgetTaskCardClass,
  hasWidgetTaskTimeBadge,
  WidgetTaskCardBody,
  WidgetTaskRightBadges,
} from './WidgetTaskItemParts';

export interface WidgetTaskItemProps {
  task: Task;
  allTasks: Task[];
  isLastItem?: boolean;
  isDraggable?: boolean;
  hideProjectBadge?: boolean;
  usePriorityBg?: boolean;
  isGrouped?: boolean;
  groupRingClass?: string;
  isMultiSelectMode?: boolean;
  isSelected?: boolean;
  onToggleSelect?: (id: string) => void;
  widgetId?: string;
}

export function WidgetTaskItem({
  task,
  allTasks,
  isLastItem: _isLastItem,
  isDraggable,
  hideProjectBadge,
  usePriorityBg: _usePriorityBg,
  isGrouped,
  groupRingClass: _groupRingClass,
  isMultiSelectMode,
  isSelected,
  onToggleSelect,
  widgetId,
}: WidgetTaskItemProps) {
  const {
    selectedTaskId,
    selectTask,
    toggleTask,
    projects,
    triggerBlink,
    setEditingBaseTaskId,
    showSubtasksInList,
    showTagsInList,
    showProjectsInList,
    showDescriptionsInList,
    splitRecurringTask,
  } = useTasksStore(
    useShallow((s) => ({
      selectedTaskId: s.selectedTaskId,
      selectTask: s.selectTask,
      toggleTask: s.toggleTask,
      projects: s.projects,
      triggerBlink: s.triggerBlink,
      setEditingBaseTaskId: s.setEditingBaseTaskId,
      showSubtasksInList: s.showSubtasksInList,
      showTagsInList: s.showTagsInList,
      showProjectsInList: s.showProjectsInList,
      showDescriptionsInList: s.showDescriptionsInList,
      splitRecurringTask: s.splitRecurringTask,
    })),
  );

  const [isEditDialogOpen, setIsEditDialogOpen] = React.useState(false);
  const ignoreNextClick = React.useRef(false);

  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: task.id,
    disabled: !isDraggable,
  });

  const style: React.CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.5 : 1,
    zIndex: isDragging ? 50 : undefined,
  };

  const selectAndBlink = (targetId: string) => {
    selectTask(targetId);
    setTimeout(() => triggerBlink(), ACTION_DELAY_MS);
  };

  const handleConfirmInstance = async () => {
    setIsEditDialogOpen(false);
    if (task.repeatConfig) {
      const newTaskId = await splitRecurringTask(task.id);
      if (newTaskId) selectAndBlink(newTaskId);
    } else {
      selectAndBlink(task.id);
    }
  };

  const handleConfirmBase = () => {
    setIsEditDialogOpen(false);
    let baseTaskId = task.id;
    if (!task.repeatConfig && task.occurrencesCount) {
      const baseTask = allTasks.find(
        (t) => t.repeatConfig && t.title === task.title && t.projectId === task.projectId,
      );
      if (baseTask) baseTaskId = baseTask.id;
    }
    setEditingBaseTaskId(baseTaskId);
    selectAndBlink(baseTaskId);
  };

  const project = useMemo(
    () => projects.find((p) => p.id === task.projectId),
    [projects, task.projectId],
  );
  const subTasks = useMemo(
    () => allTasks.filter((t) => t.parentId === task.id),
    [allTasks, task.id],
  );
  const completedSubTasksCount = useMemo(
    () => subTasks.filter((t) => t.completed).length,
    [subTasks],
  );

  const hasTimeBadge = hasWidgetTaskTimeBadge(task);
  const hasProjectBadge = Boolean(!hideProjectBadge && showProjectsInList && project);
  const isCardActive = selectedTaskId === task.id;

  return (
    <WidgetContextMenuWrapper task={task} widgetId={widgetId}>
      <Box
        ref={setNodeRef}
        style={style}
        className={getWidgetTaskCardClass({
          isGrouped,
          needsMinHeight: hasTimeBadge && hasProjectBadge,
          isActive: isCardActive,
        })}
        onClick={(e) => {
          e.stopPropagation();
          if (ignoreNextClick.current) return;
          selectTask(isCardActive ? null : task.id);
        }}
      >
        <Flex align="stretch" className="gap-4 flex-1">
          <Flex direction="col" align="center" className="shrink-0 relative z-10 w-4 mt-1">
            {isMultiSelectMode ? (
              <Checkbox
                checked={Boolean(isSelected)}
                onCheckedChange={() => onToggleSelect?.(task.id)}
              />
            ) : (
              <Checkbox
                checked={task.completed}
                onCheckedChange={(c) => {
                  if (c && !task.completed) playCompletionSound();
                  setTimeout(() => toggleTask(task.id), ACTION_DELAY_MS);
                }}
              />
            )}
          </Flex>

          <Box className="flex-1 min-w-0 pr-16 relative">
            <WidgetTaskCardBody
              task={task}
              allTasks={allTasks}
              subTasksCount={subTasks.length}
              completedSubTasksCount={completedSubTasksCount}
              showDescriptionsInList={showDescriptionsInList}
              showTagsInList={showTagsInList}
              showSubtasksInList={showSubtasksInList}
              onToggleTask={toggleTask}
            />

            <WidgetTaskRightBadges
              hasTimeBadge={hasTimeBadge}
              timeTimestamp={task.scheduledDate ?? task.dueDate ?? 0}
              hasProjectBadge={hasProjectBadge}
              project={project}
            />

            {isDraggable && (
              <Flex
                align="center"
                justify="center"
                className="absolute top-0 right-0 w-6 h-6 text-muted-foreground cursor-grab active:cursor-grabbing opacity-0 group-hover:opacity-100 transition-opacity"
                {...attributes}
                {...listeners}
                onClick={(e) => e.stopPropagation()}
              >
                <IconGripVertical className="w-4 h-4" />
              </Flex>
            )}
          </Box>
        </Flex>

        <TaskRepeatEditConfirmPopover
          open={isEditDialogOpen}
          onOpenChange={setIsEditDialogOpen}
          onConfirmInstance={handleConfirmInstance}
          onConfirmBase={handleConfirmBase}
        >
          <Box className="absolute top-1/2 left-1/2 w-0 h-0" />
        </TaskRepeatEditConfirmPopover>
      </Box>
    </WidgetContextMenuWrapper>
  );
}
