import { IconX, IconPlus, IconListCheck, IconGripVertical } from '@tabler/icons-react';
import { DndContext, closestCenter, type DragEndEvent, PointerSensor, useSensor, useSensors } from '@dnd-kit/core';
import { SortableContext, verticalListSortingStrategy, useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import type { Task } from '@notoplus/tasks';




import { Box , Text} from "@/components/ui";
import React, { useState, useRef, useEffect } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { useTasksStore } from '@notoplus/tasks';
import { Checkbox } from '@/components/ui/checkbox';
import { TransparentInput } from '@/components/ui/TransparentInput';

import { SubtaskIcon } from '@/components/icons/SubtaskIcon';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle, EmptyContent } from '@/components/ui/empty';

interface SubtaskStoreActions {
  addTask: (title: string, options?: { parentId?: string; projectId?: string }) => Promise<string>;
  toggleTask: (id: string) => Promise<void>;
  updateTaskTitle: (id: string, title: string) => Promise<void>;
  deleteTask: (id: string) => Promise<void>;
  reorderTasksForSubset: (taskIds: string[]) => Promise<void>;
}

interface TaskDetailSubtasksProps {
  taskId: string;
  projectId?: string;
  readOnly?: boolean;
  onEditAttempt?: () => boolean;
}

export function TaskDetailSubtasks({
  taskId,
  projectId,
  readOnly = false,
  onEditAttempt
}: TaskDetailSubtasksProps) {
  const { tasks, addTask, toggleTask, updateTaskTitle, deleteTask, reorderTasksForSubset } =
    useTasksStore(
      useShallow((s) => ({
        tasks: s.tasks,
        addTask: s.addTask,
        toggleTask: s.toggleTask,
        updateTaskTitle: s.updateTaskTitle,
        deleteTask: s.deleteTask,
        reorderTasksForSubset: s.reorderTasksForSubset,
      })),
    );
  const storeActions: SubtaskStoreActions = {
    addTask,
    toggleTask,
    updateTaskTitle,
    deleteTask,
    reorderTasksForSubset,
  };
  const [isAddingSubtask, setIsAddingSubtask] = useState(false);
  const [newSubtaskTitle, setNewSubtaskTitle] = useState('');
  const newSubtaskInputRef = useRef<HTMLInputElement>(null);

  const handleAddSubtaskClick = () => {
    if (readOnly) return;
    if (onEditAttempt && !onEditAttempt()) return;
    setIsAddingSubtask(true);
  };

  useEffect(() => {
    if (isAddingSubtask && newSubtaskInputRef.current) {
      newSubtaskInputRef.current.focus();
    }
  }, [isAddingSubtask]);

  const saveNewSubtask = (shouldKeepOpen: boolean = false) => {
    if (readOnly || (onEditAttempt && !onEditAttempt())) {
      setIsAddingSubtask(false);
      return;
    }
    if (newSubtaskTitle.trim()) {
      addTask(newSubtaskTitle.trim(), { parentId: taskId, projectId });
    }
    setNewSubtaskTitle('');
    setIsAddingSubtask(shouldKeepOpen);
  };

  const handleAddNested = (parentId: string) => {
    if (readOnly) return;
    if (onEditAttempt && !onEditAttempt()) return;
    addTask('', { parentId, projectId });
  };

  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 5,
      },
    })
  );

  const handleDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;
    if (over && active.id !== over.id) {
      if (onEditAttempt && !onEditAttempt()) return;
      const parentId = tasks.find(t => t.id === active.id)?.parentId;
      const siblings = tasks
        .filter(t => t.parentId === parentId && !t.cancelled)
        .sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
        
      const oldIndex = siblings.findIndex(t => t.id === active.id);
      const newIndex = siblings.findIndex(t => t.id === over.id);
      
      const newOrder = [...siblings];
      const [movedItem] = newOrder.splice(oldIndex, 1);
      newOrder.splice(newIndex, 0, movedItem);
      
      reorderTasksForSubset(newOrder.map(t => t.id));
    }
  };

  const renderSubtasks = (parentId: string, depth: number = 0) => {
    const children = tasks
      .filter(t => t.parentId === parentId && !t.cancelled)
      .sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
      
    if (children.length === 0) return null;

    return (
      <SortableContext items={children.map(c => c.id)} strategy={verticalListSortingStrategy}>
        <Flex direction="col" gap="sm" className={depth > 0 ? "ml-8 mt-2" : ""}>
          {children.map(sub => (
            <SortableSubtaskItem
              key={sub.id}
              sub={sub}
              isReadOnly={readOnly}
              onEditAttempt={onEditAttempt}
              tasksStore={storeActions}
              depth={depth}
              handleAddNested={handleAddNested}
              renderSubtasks={renderSubtasks}
              projectId={projectId}
            />
          ))}
        </Flex>
      </SortableContext>
    );
  };

  const hasSubtasks = tasks.some(t => t.parentId === taskId && !t.cancelled);

  return (
    <Flex direction="col" className="gap-3">
      <Flex align="center" gap="sm" className="text-foreground/90 mb-1">
        <SubtaskIcon className="w-4 h-4" />
        <Text as="label" className="text-sm font-semibold">Subtasks</Text>
      </Flex>

      <Flex direction="col" className="gap-2">
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
          {renderSubtasks(taskId)}
        </DndContext>

        {isAddingSubtask && (
          <Box className="flex items-center gap-3 border border-border/60 bg-card rounded-md px-3 py-2">
            <Box className="flex items-center">
              <Checkbox checked={false} disabled onCheckedChange={() => {}} />
            </Box>
            <TransparentInput
              ref={newSubtaskInputRef}
              value={newSubtaskTitle}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) => setNewSubtaskTitle(e.target.value)}
              className="w-full text-sm font-medium text-foreground"
              placeholder="What needs to be done?"
              onBlur={() => saveNewSubtask(false)}
              onEnter={() => saveNewSubtask(true)}
            />
          </Box>
        )}

        {/* Add Subtask Button or Empty State */}
        {!isAddingSubtask && !readOnly && (
          hasSubtasks ? (
            <Flex 
              align="center" 
              className="gap-3 border border-dashed border-border/60 rounded-md px-3 py-2 cursor-pointer text-muted-foreground hover:bg-muted/50 hover:text-foreground active:scale-[0.98] transition-colors"
              onClick={handleAddSubtaskClick}
            >
              <IconPlus className="w-4 h-4" />
              <Text className="text-sm font-medium">Add Subtask</Text>
            </Flex>
            ) : (
              <Empty className="py-6 mt-1 border border-dashed border-border rounded-md bg-transparent text-center">
                <EmptyHeader>
                  <IconListCheck strokeWidth={1.5} className="w-8 h-8 mb-2 opacity-50" />
                  <EmptyTitle>No subtasks yet</EmptyTitle>
                  <EmptyDescription>
                    Break down your task into smaller, manageable steps.
                  </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                  <Button 
                    variant="outline" 
                    size="sm" 
                    className="h-7 text-xs font-medium px-3 mt-3" 
                    onClick={handleAddSubtaskClick}
                  >
                    <IconPlus className="w-3.5 h-3.5 mr-1" /> Add Subtask
                  </Button>
                </EmptyContent>
              </Empty>
            )
          )}
          {!isAddingSubtask && readOnly && !hasSubtasks && (
            <Flex align="center" justify="center" className="py-4 border border-dashed border-border rounded-md bg-transparent">
              <Text className="text-xs text-muted-foreground">No subtasks</Text>
            </Flex>
          )}
      </Flex>
    </Flex>
  );
}

interface SortableSubtaskItemProps {
  sub: Task;
  isReadOnly: boolean;
  onEditAttempt?: () => boolean;
  tasksStore: SubtaskStoreActions;
  depth: number;
  handleAddNested: (parentId: string) => void;
  renderSubtasks: (parentId: string, depth?: number) => React.ReactNode;
  projectId?: string;
}

function SortableSubtaskItem({ sub, isReadOnly, onEditAttempt, tasksStore, depth, handleAddNested, renderSubtasks, projectId }: SortableSubtaskItemProps) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id: sub.id, disabled: isReadOnly });

  const style = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.5 : 1,
    zIndex: isDragging ? 50 : undefined,
  };

  return (
    <Box ref={setNodeRef} style={style} className="flex flex-col group relative">
      <Flex align="center" className="gap-3 border border-border/60 bg-card rounded-md px-3 py-2 transition-colors hover:border-border group/item">
        <Box className="flex items-center">
          <Checkbox
            checked={sub.completed}
            disabled={isReadOnly}
            onCheckedChange={() => {
              if (onEditAttempt && !onEditAttempt()) return;
              tasksStore.toggleTask(sub.id);
            }}
          />
        </Box>
        <Box className="flex-1 min-w-0">
          <TransparentInput
            value={sub.title}
            readOnly={isReadOnly}
            autoFocus={sub.title === ''}
            onChange={(e) => {
              if (onEditAttempt && !onEditAttempt()) return;
              tasksStore.updateTaskTitle(sub.id, e.target.value);
            }}
            className={`w-full text-sm font-medium ${sub.completed ? 'line-through text-muted-foreground' : 'text-foreground'}`}
            onBlur={(val) => {
              if (!val.trim()) {
                tasksStore.deleteTask(sub.id);
              } else {
                tasksStore.updateTaskTitle(sub.id, val.trim());
              }
            }}
            onEnter={(val) => {
              if (!val.trim()) {
                tasksStore.deleteTask(sub.id);
              } else {
                tasksStore.updateTaskTitle(sub.id, val.trim());
                if (!isReadOnly) {
                  tasksStore.addTask('', { parentId: sub.parentId, projectId });
                }
              }
            }}
          />
        </Box>
        {!isReadOnly && (
          <Flex align="center" className="opacity-0 group-hover/item:opacity-100 transition-opacity shrink-0 gap-0">
            {depth < 1 && (
              <Button
                variant="ghost"
                size="icon"
                className="text-muted-foreground hover:text-foreground w-6 h-6 active:scale-95"
                title="Nest subtask"
                onClick={() => handleAddNested(sub.id)}
              >
                <SubtaskIcon className="w-3.5 h-3.5" />
              </Button>
            )}
            <Button
              variant="ghost"
              size="icon"
              className="text-muted-foreground hover:bg-destructive/10 hover:text-destructive w-6 h-6 active:scale-95"
              onClick={() => {
                if (onEditAttempt && !onEditAttempt()) return;
                tasksStore.deleteTask(sub.id);
              }}
              title="Remove subtask"
            >
              <IconX strokeWidth={1.5} className="w-3.5 h-3.5" />
            </Button>
          </Flex>
        )}
        {!isReadOnly && (
          <Box 
            className="shrink-0 text-muted-foreground/30 hover:text-muted-foreground cursor-grab active:cursor-grabbing transition-colors outline-none"
            {...attributes}
            {...listeners}
          >
            <IconGripVertical className="w-4 h-4" />
          </Box>
        )}
      </Flex>
      {renderSubtasks(sub.id, depth + 1)}
    </Box>
  );
}
