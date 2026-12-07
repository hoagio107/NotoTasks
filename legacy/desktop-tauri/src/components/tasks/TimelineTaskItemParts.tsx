import { IconClock, IconFlag, IconList, IconBell, IconRepeat } from '@tabler/icons-react';
import React from 'react';
import { cn } from '@/lib/utils';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Checkbox } from '@/components/ui/checkbox';
import { Tooltip, TooltipTrigger, TooltipContent } from '@/components/ui/tooltip';
import { ProjectIcon } from './ProjectIcon';
import { TaskTagBadge } from './TaskTagBadge';
import type { Project, Task } from '@notoplus/tasks';

const SELECTED_RING_CLASS = 'bg-muted border-ring ring-2 ring-inset ring-ring/50 z-10';

const PRIORITY_FLAG_COLORS: Record<string, string> = {
  low: 'text-green-500',
  medium: 'text-yellow-500',
  high: 'text-destructive',
  urgent: 'text-purple-500',
};

export function hasNonMidnightTime(timestamp?: number): boolean {
  if (!timestamp) return false;
  const d = new Date(timestamp);
  return d.getHours() !== 0 || d.getMinutes() !== 0;
}

export function getTimelineCardClassName(params: {
  isGrouped?: boolean;
  hasMinHeight: boolean;
  isCardActive: boolean;
  isSelected?: boolean;
}): string {
  const { isGrouped, hasMinHeight, isCardActive, isSelected } = params;
  const isHighlighted = isCardActive || Boolean(isSelected);
  if (isGrouped) {
    return cn(
      'group transition-all cursor-pointer task-item-container flex flex-col selectable-item relative py-3 px-4 border-b border-border/50 last:border-b-0',
      hasMinHeight && 'min-h-20',
      isHighlighted ? SELECTED_RING_CLASS : 'hover:bg-muted/20',
    );
  }
  return cn(
    'group transition-all cursor-pointer task-item-container flex flex-col selectable-item mb-2 relative last:mb-0 border p-3 rounded-xl',
    hasMinHeight && 'min-h-20',
    isHighlighted
      ? SELECTED_RING_CLASS
      : 'bg-background border-border hover:border-border/80 hover:bg-muted/20',
  );
}

interface TimelineSubtaskTreeProps {
  parentId: string;
  allTasks: Task[];
  isVirtualOccurrence?: boolean;
  depth?: number;
  onToggleTask: (taskId: string) => void;
}

export function TimelineSubtaskTree({
  parentId,
  allTasks,
  isVirtualOccurrence,
  depth = 0,
  onToggleTask,
}: TimelineSubtaskTreeProps) {
  const children = allTasks.filter(
    (t) => t.parentId === parentId && (!isVirtualOccurrence || !t.cancelled),
  );
  if (children.length === 0) return null;

  return (
    <Box className={cn('space-y-3', depth === 0 ? 'mt-4' : 'mt-3 ml-6')}>
      {children.map((subTask) => {
        const isSubCompleted = isVirtualOccurrence ? false : subTask.completed;
        return (
          <Box key={subTask.id}>
            <Flex align="center" className="group/sub gap-4">
              <Checkbox
                checked={isSubCompleted}
                disabled={Boolean(isVirtualOccurrence)}
                onCheckedChange={() => {
                  if (!isVirtualOccurrence) onToggleTask(subTask.id);
                }}
                className="shrink-0"
              />
              <Box className="flex-1 min-w-0">
                <Text
                  as="span"
                  className={cn(
                    'text-sm w-full truncate block text-muted-foreground',
                    isSubCompleted && 'line-through',
                    subTask.cancelled && 'line-through opacity-50',
                  )}
                >
                  {subTask.title}
                </Text>
              </Box>
            </Flex>
            <TimelineSubtaskTree
              parentId={subTask.id}
              allTasks={allTasks}
              isVirtualOccurrence={isVirtualOccurrence}
              depth={depth + 1}
              onToggleTask={onToggleTask}
            />
          </Box>
        );
      })}
    </Box>
  );
}

function TimelineTaskMetadataIcons({
  task,
  subTasksCount,
  completedSubTasksCount,
}: {
  task: Task;
  subTasksCount: number;
  completedSubTasksCount: number;
}) {
  const priorityColor = task.priority && task.priority !== 'none'
    ? (PRIORITY_FLAG_COLORS[task.priority] ?? 'text-muted-foreground')
    : null;
  const hasReminders = Boolean(task.reminders && task.reminders.length > 0);

  return (
    <Flex className="mt-1.5 text-xs text-muted-foreground" align="center" gap="sm">
      {priorityColor && (
        <IconFlag strokeWidth={1.5} className={cn('w-3.5 h-3.5', priorityColor)} fill="currentColor" />
      )}
      {hasReminders && <IconBell strokeWidth={1.5} className="w-3.5 h-3.5" />}
      {task.repeatConfig && <IconRepeat strokeWidth={1.5} className="w-3.5 h-3.5" />}
      {subTasksCount > 0 && (
        <Text as="span" className="flex items-center gap-1">
          <IconList strokeWidth={1.5} className="w-3 h-3" />
          {completedSubTasksCount}/{subTasksCount}
        </Text>
      )}
    </Flex>
  );
}

interface TimelineTaskBodyProps {
  task: Task;
  effectiveOwnerId: string;
  allTasks: Task[];
  subTasksCount: number;
  completedSubTasksCount: number;
  showDescriptionsInList: boolean;
  showTagsInList: boolean;
  showSubtasksInList: boolean;
  onToggleTask: (taskId: string) => void;
}

export function TimelineTaskBody({
  task,
  effectiveOwnerId,
  allTasks,
  subTasksCount,
  completedSubTasksCount,
  showDescriptionsInList,
  showTagsInList,
  showSubtasksInList,
  onToggleTask,
}: TimelineTaskBodyProps) {
  const hasTags = Boolean(showTagsInList && task.tags && task.tags.length > 0);
  const showDescription = Boolean(showDescriptionsInList && task.description);

  return (
    <Box>
      <Flex align="center" gap="sm">
        <Text
          as="span"
          className={cn(
            'w-full text-md font-medium truncate block',
            task.completed ? 'line-through text-muted-foreground' : 'text-foreground',
            task.cancelled && 'line-through opacity-50',
          )}
        >
          {task.title}
        </Text>
      </Flex>

      {showDescription && (
        <Text className="text-sm text-muted-foreground line-clamp-2 mt-0.5" title={task.description}>
          {task.description}
        </Text>
      )}

      <TimelineTaskMetadataIcons
        task={task}
        subTasksCount={subTasksCount}
        completedSubTasksCount={completedSubTasksCount}
      />

      {hasTags && (
        <Flex align="center" gap="sm" className="mt-2 flex-wrap">
          {task.tags?.map((tagName) => (
            <TaskTagBadge key={tagName} tagName={tagName} />
          ))}
        </Flex>
      )}

      {showSubtasksInList && (
        <TimelineSubtaskTree
          parentId={effectiveOwnerId}
          allTasks={allTasks}
          isVirtualOccurrence={task.isVirtualOccurrence}
          onToggleTask={onToggleTask}
        />
      )}
    </Box>
  );
}

function renderProjectBadgeIcon(project: Project) {
  return (
    <ProjectIcon
      icon={project.icon}
      colorClass={project.colorClass}
      sizeClass="w-3.5 h-3.5"
    />
  );
}

interface TimelineTaskRightBadgesProps {
  hasTimeBadge: boolean;
  timeTimestamp: number;
  hasProjectBadge: boolean;
  project?: Project;
  canDragItem: boolean;
  onSelectProject: (projectId: string) => void;
}

export function TimelineTaskRightBadges({
  hasTimeBadge,
  timeTimestamp,
  hasProjectBadge,
  project,
  canDragItem,
  onSelectProject,
}: TimelineTaskRightBadgesProps) {
  const formattedTime = new Date(timeTimestamp).toLocaleTimeString([], {
    hour: '2-digit',
    minute: '2-digit',
  });
  const projectTextClass =
    project?.colorClass && !project.colorClass.startsWith('#')
      ? project.colorClass.replace(/^bg-/, 'text-')
      : undefined;

  return (
    <Flex direction="col" align="end" className="absolute top-0 bottom-0 right-0 pointer-events-none">
      <Box className={cn('pointer-events-auto', canDragItem ? 'pr-8' : 'pr-4')}>
        {hasTimeBadge && (
          <Flex direction="col" align="end" className="text-sm text-muted-foreground">
            <Flex align="center" gap="xs">
              <IconClock strokeWidth={1.5} className="w-4 h-4" />
              <Text as="span" className="font-medium">
                {formattedTime}
              </Text>
            </Flex>
          </Flex>
        )}
      </Box>

      <Box className={cn('pointer-events-auto mt-auto', canDragItem ? 'pr-6' : 'pr-2')}>
        {hasProjectBadge && project && (
          <Tooltip>
            <TooltipTrigger asChild>
              <Flex
                align="center"
                gap="sm"
                className={cn(
                  'px-2 py-1 rounded-md text-xs font-medium opacity-80 cursor-pointer transition-colors hover:bg-muted',
                  projectTextClass,
                )}
                style={
                  {
                    '--prj-color': project.colorClass,
                    color: project.colorClass?.startsWith('#')
                      ? 'color-mix(in srgb, var(--prj-color) 70%, var(--foreground))'
                      : undefined,
                  } as React.CSSProperties
                }
                onClick={(e) => {
                  e.stopPropagation();
                  onSelectProject(project.id);
                }}
              >
                {renderProjectBadgeIcon(project)}
                <Text as="span" className="text-current">
                  {project.name}
                </Text>
              </Flex>
            </TooltipTrigger>
            <TooltipContent side="top">Click to go to Project {project.name}</TooltipContent>
          </Tooltip>
        )}
      </Box>
    </Flex>
  );
}
