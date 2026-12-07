import { IconFlag, IconPlus, IconFolder } from '@tabler/icons-react';
import React from 'react';
import { cn } from '@/lib/utils';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import type { Task } from '@notoplus/tasks';
import { TimelineTaskItem } from '../TimelineTaskItem';
import { KanbanBoard, KanbanColumn } from '@/components/ui/kanban';
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty';
import {
  DndContext,
  type DragEndEvent,
  closestCorners,
  PointerSensor,
  useSensor,
  useSensors,
} from '@dnd-kit/core';
import {
  SortableContext,
  verticalListSortingStrategy,
  horizontalListSortingStrategy,
} from '@dnd-kit/sortable';

export interface KanbanColumnData {
  id: string;
  title: string;
  iconColor: string;
  badgeClass: string;
  tasks: Task[];
}

interface BoardActiveProjectContentProps {
  isKanbanView: boolean;
  kanbanBoardRef: React.RefObject<HTMLDivElement | null>;
  kanbanColumns: KanbanColumnData[];
  activeProjectTasks: Task[];
  allTasks: Task[];
  selectedIds: Set<string>;
  isSelectingMode: boolean;
  onToggleSelect: (id: string) => void;
  onDragEnd: (event: DragEndEvent) => void;
}

export function BoardActiveProjectContent({
  isKanbanView,
  kanbanBoardRef,
  kanbanColumns,
  activeProjectTasks,
  allTasks,
  selectedIds,
  isSelectingMode,
  onToggleSelect,
  onDragEnd,
}: BoardActiveProjectContentProps) {
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 5 } }));
  const isMultiSelectMode = selectedIds.size > 0 || isSelectingMode;

  if (isKanbanView) {
    return (
      <DndContext sensors={sensors} collisionDetection={closestCorners} onDragEnd={onDragEnd}>
        <KanbanBoard ref={kanbanBoardRef} className="flex-1 overflow-x-auto px-8 py-6">
          <SortableContext
            items={kanbanColumns.map((c) => c.id)}
            strategy={horizontalListSortingStrategy}
          >
            {kanbanColumns.map((col) => (
              <KanbanColumn
                key={col.id}
                id={col.id}
                title={
                  <Text weight="semibold" className="text-foreground flex items-center gap-2">
                    <IconFlag className={cn('w-4 h-4 fill-current', col.iconColor)} />
                    {col.title}
                  </Text>
                }
                count={col.tasks.length}
              >
                <SortableContext
                  id={col.id}
                  items={col.tasks.map((t) => t.id)}
                  strategy={verticalListSortingStrategy}
                >
                  {col.tasks.map((task) => (
                    <TimelineTaskItem
                      key={task.id}
                      task={task}
                      allTasks={activeProjectTasks}
                      hideProjectBadge
                      isMultiSelectMode={isMultiSelectMode}
                      isSelected={selectedIds.has(task.id)}
                      onToggleSelect={onToggleSelect}
                      isLastItem
                      isDraggable
                      usePriorityBg
                    />
                  ))}
                </SortableContext>
                {col.tasks.length === 0 && (
                  <Box className="text-center text-sm text-muted-foreground py-4">No tasks</Box>
                )}
              </KanbanColumn>
            ))}
          </SortableContext>
        </KanbanBoard>
      </DndContext>
    );
  }

  return (
    <Box className="flex-1 overflow-y-auto custom-scrollbar px-3 py-4 md:px-8 md:py-6 space-y-2.5">
      {activeProjectTasks.map((task) => (
        <TimelineTaskItem
          key={task.id}
          task={task}
          allTasks={allTasks}
          isLastItem
          isDraggable={false}
          hideProjectBadge
          usePriorityBg
          isSelected={selectedIds.has(task.id)}
        />
      ))}

      {activeProjectTasks.length === 0 && (
        <Empty className="py-20 mt-10 border-none bg-transparent">
          <EmptyHeader>
            <EmptyMedia variant="page">
              <IconFolder className="opacity-50" />
            </EmptyMedia>
            <EmptyTitle>You&apos;re all caught up! 🎊</EmptyTitle>
            <EmptyDescription>
              No tasks scheduled for this project. Take a break or plan your next task.
            </EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button
              onClick={() => window.dispatchEvent(new CustomEvent('open-task-floating-add'))}
              className="rounded-xl shadow-sm active:scale-95"
            >
              <IconPlus strokeWidth={2} className="w-4 h-4 mr-2" />
              Add Task
            </Button>
          </EmptyContent>
        </Empty>
      )}
    </Box>
  );
}
