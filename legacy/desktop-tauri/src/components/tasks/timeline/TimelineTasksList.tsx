import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { IconChevronDown } from '@tabler/icons-react';
import { DndContext, closestCenter, type DragEndEvent, type SensorDescriptor, type SensorOptions } from '@dnd-kit/core';
import { SortableContext, verticalListSortingStrategy } from '@dnd-kit/sortable';

import { TimelineTaskItem } from '../TimelineTaskItem';
import { cn } from '@/lib/utils';
import type { Task } from '@notoplus/tasks';
import { TimelineEmptyState } from './TimelineEmptyState';

interface TimelineTasksListProps {
  tasks: Task[];
  tasksForSelectedDate: Task[];
  timeBlocks: {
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
  }[] | null;
  sensors: SensorDescriptor<SensorOptions>[];
  handleDragEnd: (event: DragEndEvent) => void;
  sortBy: string;
  selectedIds?: Set<string>;
  onToggleSelect?: (id: string) => void;
  isSelectingMode?: boolean;
}

export function TimelineTasksList({
  tasks,
  tasksForSelectedDate,
  timeBlocks,
  sensors,
  handleDragEnd,
  sortBy,
  selectedIds = new Set(),
  onToggleSelect,
  isSelectingMode
}: TimelineTasksListProps) {
  const [collapsedBlocks, setCollapsedBlocks] = React.useState<Set<string>>(new Set());
  const isMultiSelectMode = selectedIds.size > 0 || isSelectingMode;

  if (tasksForSelectedDate.length === 0) {
    return <TimelineEmptyState />;
  }

  const getBlockColor = (id: string) => {
    switch (id.toLowerCase()) {
      case 'anytime': return 'bg-green-500';
      case 'morning': return 'bg-blue-500';
      case 'afternoon': return 'bg-yellow-500';
      case 'evening': return 'bg-purple-500';
      default: return 'bg-foreground';
    }
  };

  if (timeBlocks) {
    return (
      <Flex direction="col" gap="md">
        {timeBlocks.map((block) => (
          <Box key={block.id} className="rounded-xl border border-border bg-background overflow-hidden mb-4 last:mb-0">
            <Flex 
              align="center" 
              justify="between" 
              className="px-4 py-3 border-b border-border/50 cursor-pointer bg-muted/50 hover:bg-muted active:bg-accent transition-colors"
              onClick={() => {
                setCollapsedBlocks(prev => {
                  const newSet = new Set(prev);
                  if (newSet.has(block.id)) newSet.delete(block.id);
                  else newSet.add(block.id);
                  return newSet;
                });
              }}
            >
              <Flex align="center" className="gap-2">
                <Box className={cn("w-2.5 h-2.5 rounded-full", getBlockColor(block.id))} />
                <Text className="text-sm font-semibold">{block.label}</Text>
                <Text className="text-sm text-muted-foreground font-medium">
                  · {block.items.filter(t => t.completed).length}/{block.items.length}
                </Text>
              </Flex>
              <Flex align="center" className="gap-3 text-muted-foreground">
                <IconChevronDown className={cn("w-4 h-4 transition-transform", collapsedBlocks.has(block.id) ? "-rotate-90" : "")} />
              </Flex>
            </Flex>
            {!collapsedBlocks.has(block.id) && (
              <Flex direction="col" className="bg-background pb-1">
                {block.items.map((task, idx) => (
                  <TimelineTaskItem 
                    key={task.id} 
                    task={task} 
                    allTasks={tasks}
                    isLastItem={idx === block.items.length - 1}
                    isGrouped
                    groupRingClass={block.ringClass}
                    isMultiSelectMode={isMultiSelectMode}
                    isSelected={selectedIds.has(task.id)}
                    onToggleSelect={onToggleSelect}
                  />
                ))}
              </Flex>
            )}
          </Box>
        ))}
      </Flex>
    );
  }

  return (
    <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
      <SortableContext items={tasksForSelectedDate.map(t => t.id)} strategy={verticalListSortingStrategy}>
        <Flex direction="col" gap="sm">
          {tasksForSelectedDate.map((task, idx) => (
            <TimelineTaskItem 
              key={task.id} 
              task={task} 
              allTasks={tasks}
              isLastItem={idx === tasksForSelectedDate.length - 1}
              isDraggable={sortBy === 'default'}
              isMultiSelectMode={isMultiSelectMode}
              isSelected={selectedIds.has(task.id)}
              onToggleSelect={onToggleSelect}
            />
          ))}
        </Flex>
      </SortableContext>
    </DndContext>
  );
}
