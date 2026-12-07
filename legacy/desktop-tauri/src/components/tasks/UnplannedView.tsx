import { IconPlus, IconInbox } from '@tabler/icons-react';
import React, { useState, useMemo } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Button } from '@/components/ui/button';
import { Text } from '@/components/ui/Text';
import { Flex } from '@/components/ui/Flex';
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty';
import { Box } from '@/components/ui/Box';
import { useTasksStore } from '@notoplus/tasks';
import { SelectionArea, type SelectionEvent } from '@viselect/react';
import { ViewToolbar } from '@/components/ui/view-toolbar';
import { BulkActionBar } from '@/components/ui/bulk-action-bar';
import { MoveTasksToProjectModal } from '@/components/modals/MoveTasksToProjectModal';
import { TimelineTaskItem } from './TimelineTaskItem';
import { TaskDetailPanel } from './TaskDetailPanel';
import { TaskToolbar } from './TaskToolbar';
import { matchesTaskMetadataFilters, sortTaskList } from './taskListFilterUtils';

export function UnplannedView() {
  const {
    tasks,
    searchQuery,
    selectedTaskId,
    setSelectedTaskId,
    showCompleted,
    filterProjectIds,
    sortBy,
    filterPriority,
    filterOverdue,
    filterTags,
    updateTask,
    deleteTask,
  } = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      searchQuery: s.searchQuery,
      selectedTaskId: s.selectedTaskId,
      setSelectedTaskId: s.setSelectedTaskId,
      showCompleted: s.showCompleted,
      filterProjectIds: s.filterProjectIds,
      sortBy: s.sortBy,
      filterPriority: s.filterPriority,
      filterOverdue: s.filterOverdue,
      filterTags: s.filterTags,
      updateTask: s.updateTask,
      deleteTask: s.deleteTask,
    })),
  );
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [isSelectingMode, setIsSelectingMode] = useState(false);
  const [isMoveModalOpen, setIsMoveModalOpen] = useState(false);

  const extractIds = (els: Element[]): string[] =>
    els.map((v) => v.getAttribute('data-selection-id')).filter(Boolean) as string[];

  const onSelectionStart = ({ event, selection }: SelectionEvent) => {
    if (!event?.ctrlKey && !event?.metaKey && !event?.shiftKey) {
      selection.clearSelection();
      setSelectedIds(new Set());
    }
  };

  const onSelectionMove = ({
    store: {
      changed: { added, removed },
    },
  }: SelectionEvent) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      extractIds(added).forEach((id) => next.add(id));
      extractIds(removed).forEach((id) => next.delete(id));
      return next;
    });
  };

  const handleToggleSelect = (id: string) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  const unplannedTasks = useMemo(() => {
    const query = searchQuery.toLowerCase().trim();
    const now = Date.now();
    const filtered = tasks.filter((t) => {
      if (t.parentId || t.scheduledDate) return false;
      if (!showCompleted && t.completed) return false;
      if (filterOverdue && (t.completed || !t.dueDate || t.dueDate >= now)) return false;
      return matchesTaskMetadataFilters(t, {
        query,
        filterProjectIds,
        filterPriority,
        filterTags,
      });
    });
    return sortTaskList(filtered, sortBy);
  }, [
    tasks,
    searchQuery,
    showCompleted,
    filterProjectIds,
    sortBy,
    filterPriority,
    filterOverdue,
    filterTags,
  ]);

  return (
    <Flex className="h-full w-full bg-background overflow-hidden relative">
      <Flex className="flex-1 h-full min-w-0" direction="col">
        <ViewToolbar
          className="border-none px-4 md:px-8"
          title={
            <Flex align="center" gap="md">
              <IconInbox className="w-5 h-5" />
              <Text variant="h3" weight="bold">
                Unplanned Tasks
              </Text>
              <Flex
                align="center"
                justify="center"
                className="min-w-6 h-6 px-1.5 ml-1 rounded-md bg-background border border-border shadow-sm text-xs font-medium text-foreground"
              >
                {unplannedTasks.length}
              </Flex>
            </Flex>
          }
        >
          <TaskToolbar
            buttonVariant="outline"
            hideKanbanView
            hideOverdueFilter
            hideLunarAndGroupOptions
            hideTimeSortOptions
            isSelectingMode={isSelectingMode}
            onToggleSelectMode={() => setIsSelectingMode(!isSelectingMode && selectedIds.size === 0)}
          />
        </ViewToolbar>
        <Box className="w-full h-px bg-border shrink-0" />

        <SelectionArea
          className="flex-1 relative selection-area-container flex flex-col min-h-0"
          onStart={onSelectionStart}
          onMove={onSelectionMove}
          selectables=".selectable-item"
          features={{ touch: false, range: true, singleTap: { allow: false } }}
          selectionAreaClass="my-viselect-area"
          selectionContainerClass="my-viselect-container"
        >
          <Box
            className="flex-1 overflow-y-auto px-3 py-4 md:px-8 md:py-6"
            onClick={(e) => {
              if (e.target === e.currentTarget) {
                setSelectedTaskId(null);
              }
            }}
          >
            {unplannedTasks.length === 0 ? (
              <Empty className="py-20 mt-10 border-none bg-transparent">
                <EmptyHeader>
                  <EmptyMedia variant="page">
                    <IconInbox className="opacity-50" />
                  </EmptyMedia>
                  <EmptyTitle>All caught up</EmptyTitle>
                  <EmptyDescription>You don&apos;t have any unplanned tasks.</EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                  <Button
                    onClick={() => window.dispatchEvent(new CustomEvent('open-task-floating-add'))}
                    variant="default"
                    className="px-10"
                  >
                    <IconPlus strokeWidth={1.5} className="w-4 h-4 mr-2" />
                    Add Task
                  </Button>
                </EmptyContent>
              </Empty>
            ) : (
              <Flex direction="col" gap="sm">
                {unplannedTasks.map((task, idx) => (
                  <TimelineTaskItem
                    key={task.id}
                    task={task}
                    allTasks={tasks}
                    isLastItem={idx === unplannedTasks.length - 1}
                    isDraggable={false}
                    isSelected={selectedIds.has(task.id)}
                    onToggleSelect={handleToggleSelect}
                    isMultiSelectMode={selectedIds.size > 0 || isSelectingMode}
                  />
                ))}
              </Flex>
            )}
          </Box>
        </SelectionArea>

        <BulkActionBar
          selectedCount={selectedIds.size}
          isSelectingMode={isSelectingMode}
          onSelectAll={() => {
            const ids = new Set<string>();
            unplannedTasks.forEach((t) => ids.add(t.id));
            setSelectedIds(ids);
          }}
          onClearSelection={() => {
            setSelectedIds(new Set());
            setIsSelectingMode(false);
          }}
          onMove={() => setIsMoveModalOpen(true)}
          onDelete={async () => {
            if (confirm(`Are you sure you want to delete ${selectedIds.size} tasks?`)) {
              for (const id of Array.from(selectedIds)) {
                await deleteTask(id);
              }
              setSelectedIds(new Set());
            }
          }}
        />

        {isMoveModalOpen && (
          <MoveTasksToProjectModal
            isOpen={isMoveModalOpen}
            onOpenChange={setIsMoveModalOpen}
            taskCount={selectedIds.size}
            onMove={async (projectId) => {
              for (const id of Array.from(selectedIds)) {
                await updateTask(id, { projectId: projectId || undefined });
              }
              setSelectedIds(new Set());
            }}
          />
        )}
      </Flex>

      {selectedTaskId && (
        <Flex
          direction="col"
          className="fixed inset-0 z-50 bg-background md:static md:inset-auto md:z-10 md:border-l border-border md:w-2/5 md:flex-none h-full overflow-hidden"
        >
          <TaskDetailPanel />
        </Flex>
      )}
    </Flex>
  );
}
