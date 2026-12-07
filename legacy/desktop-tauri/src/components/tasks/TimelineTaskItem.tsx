import { IconGripVertical } from '@tabler/icons-react';
import React, { useMemo } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { findSeriesActiveHead, useTasksStore, type Task } from '@notoplus/tasks';
import { Checkbox } from '@/components/ui/checkbox';
import { TaskContextMenuWrapper } from './TaskContextMenuWrapper';
import { TaskRepeatEditConfirmPopover } from './TaskRepeatEditConfirmPopover';
import { ACTION_DELAY_MS } from '@/constants/timeout';
import { playCompletionSound } from '@/utils/audio';
import { useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import {
  hasNonMidnightTime,
  getTimelineCardClassName,
  TimelineTaskBody,
  TimelineTaskRightBadges,
} from './TimelineTaskItemParts';

export interface TimelineTaskItemProps {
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
}

export function TimelineTaskItem({
  task,
  allTasks,
  isDraggable,
  hideProjectBadge,
  isGrouped,
  isMultiSelectMode,
  isSelected,
  onToggleSelect,
}: TimelineTaskItemProps) {
  const {
    selectedTaskId,
    selectTask,
    toggleTask,
    projects,
    setBoardActiveProjectId,
    setActiveTasksTab,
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
      setBoardActiveProjectId: s.setBoardActiveProjectId,
      setActiveTasksTab: s.setActiveTasksTab,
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

  const effectiveOwnerId = task.virtualSourceTaskId ?? task.id;
  const canDragItem = Boolean(isDraggable && !task.isVirtualOccurrence);

  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: task.id,
    disabled: !canDragItem,
  });

  const sortableStyle: React.CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.5 : 1,
    zIndex: isDragging ? 50 : undefined,
  };

  const selectAndBlink = (targetId: string) => {
    selectTask(targetId);
    setTimeout(() => {
      triggerBlink();
    }, ACTION_DELAY_MS);
  };

  const handleConfirmInstance = async () => {
    setIsEditDialogOpen(false);
    if (task.repeatConfig) {
      const newTaskId = await splitRecurringTask(effectiveOwnerId);
      if (newTaskId) selectAndBlink(newTaskId);
      return;
    }
    selectAndBlink(effectiveOwnerId);
  };

  const handleConfirmBase = () => {
    setIsEditDialogOpen(false);
    const activeHead = findSeriesActiveHead(allTasks, task);
    const baseTaskId = activeHead?.id ?? effectiveOwnerId;
    setEditingBaseTaskId(baseTaskId);
    selectAndBlink(baseTaskId);
  };

  const project = useMemo(
    () => projects.find((p) => p.id === task.projectId),
    [projects, task.projectId],
  );

  const subTasks = useMemo(
    () =>
      allTasks.filter(
        (t) => t.parentId === effectiveOwnerId && (!task.isVirtualOccurrence || !t.cancelled),
      ),
    [allTasks, effectiveOwnerId, task.isVirtualOccurrence],
  );

  const completedSubTasksCount = useMemo(
    () => (task.isVirtualOccurrence ? 0 : subTasks.filter((t) => t.completed).length),
    [subTasks, task.isVirtualOccurrence],
  );

  const timeTimestamp = task.scheduledDate ?? task.dueDate;
  const hasTimeBadge = hasNonMidnightTime(timeTimestamp);
  const hasProjectBadge = Boolean(!hideProjectBadge && showProjectsInList && project);
  const isCardActive = selectedTaskId === effectiveOwnerId;

  const handleCardClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    if (isMultiSelectMode) {
      onToggleSelect?.(task.id);
      return;
    }
    selectTask(isCardActive ? null : effectiveOwnerId);
  };

  return (
    <TaskContextMenuWrapper task={task}>
      <Box
        ref={setNodeRef}
        style={sortableStyle}
        className={getTimelineCardClassName({
          isGrouped,
          hasMinHeight: hasTimeBadge && hasProjectBadge,
          isCardActive,
          isSelected,
        })}
        data-selection-id={task.id}
        onClick={handleCardClick}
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
                onCheckedChange={(checked) => {
                  if (checked && !task.completed) playCompletionSound();
                  setTimeout(() => toggleTask(task.id), ACTION_DELAY_MS);
                }}
              />
            )}
          </Flex>

          <Box className="flex-1 min-w-0 pr-16 relative">
            <TimelineTaskBody
              task={task}
              effectiveOwnerId={effectiveOwnerId}
              allTasks={allTasks}
              subTasksCount={subTasks.length}
              completedSubTasksCount={completedSubTasksCount}
              showDescriptionsInList={showDescriptionsInList}
              showTagsInList={showTagsInList}
              showSubtasksInList={showSubtasksInList}
              onToggleTask={toggleTask}
            />

            <TimelineTaskRightBadges
              hasTimeBadge={hasTimeBadge}
              timeTimestamp={timeTimestamp ?? 0}
              hasProjectBadge={hasProjectBadge}
              project={project}
              canDragItem={canDragItem}
              onSelectProject={(projectId) => {
                setBoardActiveProjectId(projectId);
                setActiveTasksTab('board');
              }}
            />

            {canDragItem && (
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
    </TaskContextMenuWrapper>
  );
}
