import React from 'react';
import { startOfDay, type Task } from '@notoplus/tasks';
import { Badge } from '@/components/ui/badge';
import { Text } from '@/components/ui/Text';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { cn } from '@/lib/utils';
import { WidgetTaskItem } from './WidgetTaskItem';

export interface WidgetTimeBlockGroup {
  id: string;
  label: string;
  icon: string;
  items: Task[];
  timeStr: string;
  bgClass: string;
  borderClass: string;
  textClass: string;
  badgeClass: string;
  ringClass: string;
}

function resolveTaskTimestampOnSelectedDate(task: Task, selectedDateMs: number): number | undefined {
  if (!task.scheduledDate) return undefined;
  const startMs = startOfDay(task.scheduledDate);
  const endMs = startOfDay(task.dueDate ?? task.scheduledDate);
  if (startMs === endMs) return task.scheduledDate ?? task.dueDate;
  if (selectedDateMs === startMs) return task.scheduledDate;
  if (selectedDateMs === endMs) return task.dueDate;
  return undefined;
}

export function groupWidgetTasksIntoTimeBlocks(
  tasksForSelectedDate: Task[],
  selectedDate: Date,
): WidgetTimeBlockGroup[] {
  const morning: Task[] = [];
  const afternoon: Task[] = [];
  const evening: Task[] = [];
  const anytime: Task[] = [];
  const selectedDateMs = selectedDate.getTime();

  for (const task of tasksForSelectedDate) {
    const ts = resolveTaskTimestampOnSelectedDate(task, selectedDateMs);
    if (!ts) {
      anytime.push(task);
      continue;
    }
    const d = new Date(ts);
    const hours = d.getHours();
    if (hours === 0 && d.getMinutes() === 0) {
      anytime.push(task);
    } else if (hours < 12) {
      morning.push(task);
    } else if (hours < 18) {
      afternoon.push(task);
    } else {
      evening.push(task);
    }
  }

  const allBlocks: WidgetTimeBlockGroup[] = [
    {
      id: 'morning',
      label: 'Morning',
      icon: '🌅',
      items: morning,
      timeStr: '06:00 - 11:59',
      bgClass: 'bg-orange-500/5',
      borderClass: 'border-orange-500/20',
      textClass: 'text-orange-600 dark:text-orange-400',
      badgeClass: 'bg-orange-500/10 text-orange-600 dark:bg-orange-500/20 dark:text-orange-400',
      ringClass: 'ring-orange-500/30',
    },
    {
      id: 'afternoon',
      label: 'Afternoon',
      icon: '🌤️',
      items: afternoon,
      timeStr: '12:00 - 17:59',
      bgClass: 'bg-blue-500/5',
      borderClass: 'border-blue-500/20',
      textClass: 'text-blue-600 dark:text-blue-400',
      badgeClass: 'bg-blue-500/10 text-blue-600 dark:bg-blue-500/20 dark:text-blue-400',
      ringClass: 'ring-blue-500/30',
    },
    {
      id: 'evening',
      label: 'Evening',
      icon: '🌆',
      items: evening,
      timeStr: '18:00 - 23:59',
      bgClass: 'bg-purple-500/5',
      borderClass: 'border-purple-500/20',
      textClass: 'text-purple-600 dark:text-purple-400',
      badgeClass: 'bg-purple-500/10 text-purple-600 dark:bg-purple-500/20 dark:text-purple-400',
      ringClass: 'ring-purple-500/30',
    },
    {
      id: 'anytime',
      label: 'Anytime',
      icon: '🌙',
      items: anytime,
      timeStr: 'All day',
      bgClass: 'bg-green-500/5',
      borderClass: 'border-green-500/20',
      textClass: 'text-green-600 dark:text-green-400',
      badgeClass: 'bg-green-500/10 text-green-600 dark:bg-green-500/20 dark:text-green-400',
      ringClass: 'ring-green-500/30',
    },
  ];

  return allBlocks.filter((b) => b.items.length > 0);
}

export function WidgetTimeBlockList({
  blocks,
  allTasks,
  widgetId,
}: {
  blocks: WidgetTimeBlockGroup[];
  allTasks: Task[];
  widgetId?: string;
}) {
  return (
    <Flex direction="col" gap="md">
      {blocks.map((block) => (
        <Box
          key={block.id}
          className={cn('rounded-2xl border bg-background overflow-hidden', block.borderClass)}
        >
          <Flex
            align="center"
            justify="between"
            className={cn('px-4 py-3 border-b', block.bgClass, block.borderClass)}
          >
            <Flex align="center" gap="md">
              <Flex
                align="center"
                justify="center"
                className="w-8 h-8 rounded-full bg-background shadow-sm border border-border shrink-0"
              >
                <Text size="lg">{block.icon}</Text>
              </Flex>
              <Flex direction="col">
                <Flex align="center" gap="sm">
                  <Text size="sm" weight="semibold" className={block.textClass}>
                    {block.label}
                  </Text>
                  <Badge
                    variant="secondary"
                    className={cn('px-1.5 py-0 text-xs border-transparent rounded-full', block.badgeClass)}
                  >
                    {block.items.length}
                  </Badge>
                </Flex>
                <Text size="xs" variant="muted" className="mt-0.5">
                  {block.timeStr}
                </Text>
              </Flex>
            </Flex>
          </Flex>
          <Flex direction="col" gap="0">
            {block.items.map((task, idx) => (
              <WidgetTaskItem
                key={task.id}
                task={task}
                allTasks={allTasks}
                isGrouped
                groupRingClass={block.ringClass}
                widgetId={widgetId}
                isLastItem={idx === block.items.length - 1}
              />
            ))}
          </Flex>
        </Box>
      ))}
    </Flex>
  );
}
