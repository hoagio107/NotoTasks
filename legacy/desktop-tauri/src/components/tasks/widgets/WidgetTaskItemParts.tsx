import { IconFlag, IconList, IconClock, IconBell, IconRepeat } from '@tabler/icons-react';
import React from 'react';
import type { Project, Task } from '@notoplus/tasks';
import { cn } from '@/lib/utils';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Checkbox } from '@/components/ui/checkbox';
import { ProjectIcon } from '../ProjectIcon';
import { TaskTagBadge } from '../TaskTagBadge';

const PRIORITY_FLAG_COLORS: Record<string, string> = {
  low: 'text-green-500',
  medium: 'text-yellow-500',
  high: 'text-destructive',
  urgent: 'text-purple-500',
};

export function hasWidgetTaskTimeBadge(task: Task): boolean {
  const ts = task.scheduledDate ?? task.dueDate;
  if (!ts) return false;
  const d = new Date(ts);
  return d.getHours() !== 0 || d.getMinutes() !== 0;
}

export function getWidgetTaskCardClass(params: {
  isGrouped?: boolean;
  needsMinHeight: boolean;
  isActive: boolean;
}): string {
  const { isGrouped, needsMinHeight, isActive } = params;
  if (isGrouped) {
    return cn(
      'group transition-all cursor-pointer task-item-container flex flex-col relative py-3 px-4 border-b border-border/50 last:border-b-0',
      needsMinHeight && 'min-h-20',
      isActive ? 'bg-accent/50' : 'hover:bg-muted/20',
    );
  }
  return cn(
    'group transition-all cursor-pointer task-item-container flex flex-col mb-2 relative last:mb-0 border p-3 rounded-xl',
    needsMinHeight && 'min-h-20',
    isActive
      ? 'bg-muted border-border'
      : 'bg-background border-border hover:border-border/80 hover:bg-muted/20',
  );
}

function WidgetSubtaskTree({
  parentId,
  allTasks,
  depth = 0,
  onToggleTask,
}: {
  parentId: string;
  allTasks: Task[];
  depth?: number;
  onToggleTask: (taskId: string) => void;
}) {
  const children = allTasks.filter((t) => t.parentId === parentId);
  if (children.length === 0) return null;

  return (
    <Box className={cn('space-y-3', depth === 0 ? 'mt-4' : 'mt-3 ml-6')}>
      {children.map((subTask) => (
        <Box key={subTask.id}>
          <Flex align="center" className="group/sub gap-4">
            <Checkbox
              checked={subTask.completed}
              onCheckedChange={() => onToggleTask(subTask.id)}
              className="shrink-0"
            />
            <Box className="flex-1 min-w-0">
              <Text
                as="span"
                className={cn(
                  'text-sm w-full truncate block text-muted-foreground',
                  subTask.completed && 'line-through',
                  subTask.cancelled && 'line-through opacity-50',
                )}
              >
                {subTask.title}
              </Text>
            </Box>
          </Flex>
          <WidgetSubtaskTree
            parentId={subTask.id}
            allTasks={allTasks}
            depth={depth + 1}
            onToggleTask={onToggleTask}
          />
        </Box>
      ))}
    </Box>
  );
}

function WidgetTaskMetadataRow({
  task,
  subTasksCount,
  completedSubTasksCount,
}: {
  task: Task;
  subTasksCount: number;
  completedSubTasksCount: number;
}) {
  const priorityColor =
    task.priority && task.priority !== 'none'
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

export function WidgetTaskCardBody({
  task,
  allTasks,
  subTasksCount,
  completedSubTasksCount,
  showDescriptionsInList,
  showTagsInList,
  showSubtasksInList,
  onToggleTask,
}: {
  task: Task;
  allTasks: Task[];
  subTasksCount: number;
  completedSubTasksCount: number;
  showDescriptionsInList: boolean;
  showTagsInList: boolean;
  showSubtasksInList: boolean;
  onToggleTask: (taskId: string) => void;
}) {
  const showDescription = Boolean(showDescriptionsInList && task.description);
  const hasTags = Boolean(showTagsInList && task.tags && task.tags.length > 0);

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

      <WidgetTaskMetadataRow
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
        <WidgetSubtaskTree parentId={task.id} allTasks={allTasks} onToggleTask={onToggleTask} />
      )}
    </Box>
  );
}

function renderWidgetProjectBadgeIcon(project: Project): React.ReactNode {
  return (
    <ProjectIcon
      icon={project.icon}
      colorClass={project.colorClass}
      sizeClass="w-3.5 h-3.5"
    />
  );
}

export function WidgetTaskRightBadges({
  hasTimeBadge,
  timeTimestamp,
  hasProjectBadge,
  project,
}: {
  hasTimeBadge: boolean;
  timeTimestamp: number;
  hasProjectBadge: boolean;
  project?: Project;
}) {
  const formattedTime = new Date(timeTimestamp).toLocaleTimeString([], {
    hour: '2-digit',
    minute: '2-digit',
  });
  const projectTextClass =
    project?.colorClass && !project.colorClass.startsWith('#')
      ? project.colorClass.replace(/^bg-/, 'text-')
      : undefined;

  return (
    <Flex
      direction="col"
      align="end"
      justify="between"
      className="absolute top-0 bottom-0 right-0 pointer-events-none"
    >
      <Box className="pointer-events-auto pr-4">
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

      <Box className="pointer-events-auto mt-auto pr-2">
        {hasProjectBadge && project && (
          <Flex
            align="center"
            gap="sm"
            className={cn('px-2 py-1 rounded-md text-xs font-medium opacity-80', projectTextClass)}
            style={
              {
                '--prj-color': project.colorClass,
                color: project.colorClass?.startsWith('#')
                  ? 'color-mix(in srgb, var(--prj-color) 70%, var(--foreground))'
                  : undefined,
              } as React.CSSProperties
            }
          >
            {renderWidgetProjectBadgeIcon(project)}
            <Text as="span" className="text-current">
              {project.name}
            </Text>
          </Flex>
        )}
      </Box>
    </Flex>
  );
}
