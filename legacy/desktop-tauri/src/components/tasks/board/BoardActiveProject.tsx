import { IconSearch } from '@tabler/icons-react';
import React, { useMemo, useRef, useEffect, useState } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Input } from '@/components/ui/input';
import { useTasksStore, type Task } from '@notoplus/tasks';
import { TaskToolbar } from '../TaskToolbar';
import { ViewToolbar } from '@/components/ui/view-toolbar';
import type { DragEndEvent } from '@dnd-kit/core';
import { SelectionArea, type SelectionEvent } from '@viselect/react';
import { BulkActionBar } from '@/components/ui/bulk-action-bar';
import { MoveTasksToProjectModal } from '@/components/modals/MoveTasksToProjectModal';
import { BoardActiveProjectContent } from './BoardActiveProjectContent';
import {
  DEFAULT_PRIMARY_COLOR,
  KANBAN_PRIORITY_IDS,
  matchesBoardProjectTask,
  compareBoardProjectTasks,
  buildKanbanColumns,
  renderActiveProjectHeaderIcon,
} from './boardUtils';

export interface BoardActiveProjectProps {
  activeProjectId: string;
}

export function BoardActiveProject({ activeProjectId }: BoardActiveProjectProps) {
  const {
    projects,
    tasks,
    searchQuery,
    setSearchQuery,
    showCompleted,
    showSubtasksInList,
    sortBy,
    filterPriority,
    filterOverdue,
    filterTags,
    isKanbanView,
    updateTaskMetadata,
    selectTask,
    deleteTask,
    updateTask,
  } = useTasksStore(
    useShallow((s) => ({
      projects: s.projects,
      tasks: s.tasks,
      searchQuery: s.searchQuery,
      setSearchQuery: s.setSearchQuery,
      showCompleted: s.showCompleted,
      showSubtasksInList: s.showSubtasksInList,
      sortBy: s.sortBy,
      filterPriority: s.filterPriority,
      filterOverdue: s.filterOverdue,
      filterTags: s.filterTags,
      isKanbanView: s.isKanbanView,
      updateTaskMetadata: s.updateTaskMetadata,
      selectTask: s.selectTask,
      deleteTask: s.deleteTask,
      updateTask: s.updateTask,
    })),
  );
  const kanbanBoardRef = useRef<HTMLDivElement>(null);

  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [isMoveModalOpen, setIsMoveModalOpen] = useState(false);
  const [isSelectingMode, setIsSelectingMode] = useState(false);

  const extractIds = (els: Element[]): string[] =>
    els.map((v) => v.getAttribute('data-selection-id')).filter(Boolean) as string[];

  const onSelectionStart = ({ event, selection }: SelectionEvent) => {
    const hasModifier = Boolean(event?.shiftKey || event?.ctrlKey || event?.metaKey);
    if (isKanbanView && !hasModifier) return false;
    if (!hasModifier) {
      selection.clearSelection();
      setSelectedIds(new Set());
    }
    return undefined;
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

  const handleDragEnd = async (event: DragEndEvent) => {
    const { active, over } = event;
    if (!over) return;

    const activeId = String(active.id);
    const targetPriority = String(over.data.current?.sortable?.containerId ?? over.id);
    const task = tasks.find((t) => t.id === activeId);
    if (task && KANBAN_PRIORITY_IDS.includes(targetPriority) && task.priority !== targetPriority) {
      await updateTaskMetadata(activeId, { priority: targetPriority as Task['priority'] });
    }
  };

  useEffect(() => {
    const el = kanbanBoardRef.current;
    if (!el || !isKanbanView) return;

    const handleWheel = (e: WheelEvent) => {
      if (e.shiftKey) return;
      const columnList = (e.target as HTMLElement).closest('.kanban-column-list');
      if (columnList && columnList.scrollHeight > columnList.clientHeight) return;
      if (e.deltaY !== 0) {
        el.scrollLeft += e.deltaY;
        e.preventDefault();
      }
    };

    el.addEventListener('wheel', handleWheel, { passive: false });
    return () => el.removeEventListener('wheel', handleWheel);
  }, [isKanbanView]);

  const activeProject = useMemo(() => {
    if (activeProjectId === 'archived') return null;
    return projects.find((p) => p.id === activeProjectId) ?? null;
  }, [projects, activeProjectId]);

  const activeProjectStats = useMemo(() => {
    if (!activeProject) return { totalCount: 0, completedCount: 0 };
    const projTasks = tasks.filter((t) => t.projectId === activeProjectId);
    return {
      totalCount: projTasks.length,
      completedCount: projTasks.filter((t) => t.completed).length,
    };
  }, [tasks, activeProjectId, activeProject]);

  const activeProjectTasks = useMemo(() => {
    if (!activeProject) return [];
    const params = {
      activeProjectId,
      query: searchQuery.toLowerCase().trim(),
      showSubtasksInList,
      showCompleted,
      filterPriority,
      filterTags,
      filterOverdue,
      now: Date.now(),
    };
    return tasks
      .filter((t) => matchesBoardProjectTask(t, params))
      .sort((a, b) => compareBoardProjectTasks(a, b, sortBy));
  }, [
    tasks,
    activeProjectId,
    activeProject,
    searchQuery,
    showCompleted,
    showSubtasksInList,
    sortBy,
    filterPriority,
    filterOverdue,
    filterTags,
  ]);

  const kanbanColumns = useMemo(
    () => buildKanbanColumns(activeProjectTasks, sortBy),
    [activeProjectTasks, sortBy],
  );

  if (!activeProject) return null;

  const progressWidthPct =
    activeProjectStats.totalCount > 0
      ? (activeProjectStats.completedCount / activeProjectStats.totalCount) * 100
      : 0;
  const projectColor = activeProject.colorClass || DEFAULT_PRIMARY_COLOR;
  const progressBarColor = activeProject.colorClass?.startsWith('#')
    ? 'color-mix(in srgb, var(--prj-bg) 70%, var(--foreground))'
    : projectColor;

  return (
    <Box
      className="flex-1 flex flex-col h-full overflow-hidden bg-background relative min-h-0 min-w-0 hover:opacity-100 active:opacity-100"
      onPointerDown={(e) => {
        const target = e.target as HTMLElement;
        if (target.closest('.kanban-board-container') || target.closest('.header-container')) return;
        selectTask(null);
      }}
    >
      <Flex direction="col" className="shrink-0 bg-background border-b border-border" gap="none">
        <ViewToolbar
          className="border-none px-4 md:px-8"
          title={
            <Flex align="center" gap="md" className="min-w-0">
              {renderActiveProjectHeaderIcon(activeProject)}
              <Text className="text-lg md:text-xl font-bold text-foreground truncate">
                {activeProject.name}
              </Text>
            </Flex>
          }
        >
          <Flex align="center" className="hidden sm:flex relative w-64 mr-2">
            <IconSearch className="absolute left-3 w-4 h-4" />
            <Input
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search tasks..."
              className="pl-9 bg-background"
            />
          </Flex>
          <TaskToolbar
            hideProjectFilter
            hideLunarAndGroupOptions
            hideTimeSortOptions
            buttonVariant="outline"
            isSelectingMode={isSelectingMode}
            onToggleSelectMode={() => setIsSelectingMode(!isSelectingMode && selectedIds.size === 0)}
          />
        </ViewToolbar>

        <Flex align="center" gap="sm" className="w-full px-4 md:px-8 pb-3 -mt-1">
          <Box className="flex-1 h-1.5 bg-muted rounded-full overflow-hidden">
            <Box
              className="h-full transition-all duration-300"
              style={
                {
                  width: `${progressWidthPct}%`,
                  '--prj-bg': projectColor,
                  backgroundColor: progressBarColor,
                } as React.CSSProperties
              }
            />
          </Box>
          <Text className="text-sm font-medium text-muted-foreground whitespace-nowrap">
            {activeProjectStats.completedCount}/{activeProjectStats.totalCount}
          </Text>
        </Flex>
      </Flex>

      <SelectionArea
        className="flex-1 relative selection-area-container flex flex-col min-h-0"
        onStart={onSelectionStart}
        onMove={onSelectionMove}
        selectables=".selectable-item"
        features={{ touch: false, range: true, singleTap: { allow: false } }}
        selectionAreaClass="my-viselect-area"
        selectionContainerClass="my-viselect-container"
      >
        <BoardActiveProjectContent
          isKanbanView={isKanbanView}
          kanbanBoardRef={kanbanBoardRef}
          kanbanColumns={kanbanColumns}
          activeProjectTasks={activeProjectTasks}
          allTasks={tasks}
          selectedIds={selectedIds}
          isSelectingMode={isSelectingMode}
          onToggleSelect={handleToggleSelect}
          onDragEnd={handleDragEnd}
        />
      </SelectionArea>

      <BulkActionBar
        selectedCount={selectedIds.size}
        isSelectingMode={isSelectingMode}
        onSelectAll={() => {
          const ids = new Set<string>();
          activeProjectTasks.forEach((t) => ids.add(t.id));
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
    </Box>
  );
}
