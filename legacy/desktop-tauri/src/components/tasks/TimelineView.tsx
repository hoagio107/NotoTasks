import React, { useState } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { useTasksStore } from '@notoplus/tasks';
import { KeyboardSensor, PointerSensor, useSensor, useSensors } from '@dnd-kit/core';
import { sortableKeyboardCoordinates } from '@dnd-kit/sortable';
import { cn } from '@/lib/utils';
import { SelectionArea, type SelectionEvent } from '@viselect/react';
import { BulkActionBar } from '../ui/bulk-action-bar';
import { MoveTasksToProjectModal } from '../modals/MoveTasksToProjectModal';

import { TaskDetailPanel } from './TaskDetailPanel';
import { useTimelineCalendar, getMonday } from './timeline/useTimelineCalendar';
import { useTimelineTasks } from './timeline/useTimelineTasks';
import { TimelineDateNav } from './timeline/TimelineDateNav';
import { TimelineCalendarGrid } from './timeline/TimelineCalendarGrid';
import { TimelineHeader } from './timeline/TimelineHeader';
import { TimelineTasksList } from './timeline/TimelineTasksList';

export function TimelineView() {
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [isSelectingMode, setIsSelectingMode] = useState(false);
  const [isMoveModalOpen, setIsMoveModalOpen] = useState(false);

  const extractIds = (els: Element[]): string[] =>
    els.map(v => v.getAttribute('data-selection-id'))
      .filter(Boolean) as string[];

  const onSelectionStart = ({ event, selection }: SelectionEvent) => {
    if (!event?.ctrlKey && !event?.metaKey && !event?.shiftKey) {
      selection.clearSelection();
      setSelectedIds(new Set());
    }
  };

  const onSelectionMove = ({ store: { changed: { added, removed } } }: SelectionEvent) => {
    setSelectedIds(prev => {
      const next = new Set(prev);
      extractIds(added).forEach(id => next.add(id));
      extractIds(removed).forEach(id => next.delete(id));
      return next;
    });
  };

  const handleToggleSelect = (id: string) => {
    setSelectedIds(prev => {
      const next = new Set(prev);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  const { 
    tasks, searchQuery, selectedTaskId, setSelectedTaskId,
    showCompleted, showSubtasksInList, filterProjectIds, sortBy,
    showLunarCalendar, groupByTimeBlock, reorderTasksForSubset,
    filterPriority, filterOverdue, filterTags, deleteTask, updateTask
  } = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      searchQuery: s.searchQuery,
      selectedTaskId: s.selectedTaskId,
      setSelectedTaskId: s.setSelectedTaskId,
      showCompleted: s.showCompleted,
      showSubtasksInList: s.showSubtasksInList,
      filterProjectIds: s.filterProjectIds,
      sortBy: s.sortBy,
      showLunarCalendar: s.showLunarCalendar,
      groupByTimeBlock: s.groupByTimeBlock,
      reorderTasksForSubset: s.reorderTasksForSubset,
      filterPriority: s.filterPriority,
      filterOverdue: s.filterOverdue,
      filterTags: s.filterTags,
      deleteTask: s.deleteTask,
      updateTask: s.updateTask,
    })),
  );

  const {
    selectedDate,
    setSelectedDate,
    setCurrentWeekStart,
    isDatePickerOpen,
    setIsDatePickerOpen,
    isCalendarExpanded,
    setIsCalendarExpanded,
    weekDays,
    monthDays,
    currentMonthYear,
    formattedSelectedDate,
    lunarDateInfo,
    isSelected,
    isToday,
    prevWeek,
    nextWeek,
    prevMonth,
    nextMonth,
    handleQuickAction
  } = useTimelineCalendar(showLunarCalendar);

  const {
    tasksForSelectedDate,
    timeBlocks,
    handleDragEnd
  } = useTimelineTasks({
    tasks,
    searchQuery,
    selectedDate,
    showCompleted,
    showSubtasksInList,
    filterProjectIds,
    sortBy,
    filterPriority,
    filterOverdue,
    filterTags,
    groupByTimeBlock,
    reorderTasksForSubset,
  });

  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 5,
      },
    }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
    })
  );

  return (
    <Flex className="flex-1 overflow-hidden relative">
        {/* Left Column: Calendar & Tasks */}
        <Flex 
          direction="col"
          className={cn(
            "overflow-hidden px-3 pt-3 md:px-8 md:pt-8 relative transition-all duration-300",
            selectedTaskId ? "w-3/5 flex-none " : "w-full flex-1"
          )}
          onClick={(e) => {
            if (selectedTaskId && !(e.target as HTMLElement).closest('.task-item-container')) {
              setSelectedTaskId(null);
            }
          }}
        >
          <TimelineDateNav 
            currentMonthYear={currentMonthYear}
            selectedDate={selectedDate}
            isDatePickerOpen={isDatePickerOpen}
            setIsDatePickerOpen={setIsDatePickerOpen}
            prevWeek={isCalendarExpanded ? prevMonth : prevWeek}
            nextWeek={isCalendarExpanded ? nextMonth : nextWeek}
            handleQuickAction={handleQuickAction}
            setSelectedDate={setSelectedDate}
            setCurrentWeekStart={setCurrentWeekStart}
            isSelectingMode={isSelectingMode || selectedIds.size > 0}
            onToggleSelectMode={() => setIsSelectingMode(!isSelectingMode && selectedIds.size === 0)}
          />
          
          <TimelineCalendarGrid 
            isCalendarExpanded={isCalendarExpanded}
            weekDays={weekDays}
            monthDays={monthDays}
            showLunarCalendar={showLunarCalendar}
            isSelected={isSelected}
            isToday={isToday}
            onSelectDate={(d) => {
              setSelectedDate(d);
              setCurrentWeekStart(getMonday(d));
            }}
          />

          <TimelineHeader 
            taskCount={tasksForSelectedDate.length}
            isCalendarExpanded={isCalendarExpanded}
            setIsCalendarExpanded={setIsCalendarExpanded}
            isToday={isToday(selectedDate)}
            formattedSelectedDate={formattedSelectedDate}
            lunarDateInfo={lunarDateInfo}
            isSelectingMode={isSelectingMode}
            onToggleSelectMode={() => setIsSelectingMode(!isSelectingMode)}
          />

          <Box 
            className="flex-1 overflow-y-auto pb-16 pr-4 no-scrollbar"
            onClick={(e) => {
              if (e.target === e.currentTarget) setSelectedTaskId(null);
            }}
          >
            <SelectionArea
              className="h-full relative selection-area-container"
              onStart={onSelectionStart}
              onMove={onSelectionMove}
              selectables=".selectable-item"
              features={{ touch: false, range: true, singleTap: { allow: false } }}
              selectionAreaClass="my-viselect-area"
              selectionContainerClass="my-viselect-container"
            >
              <TimelineTasksList 
                tasks={tasks}
                tasksForSelectedDate={tasksForSelectedDate}
                timeBlocks={timeBlocks}
                sensors={sensors}
                handleDragEnd={handleDragEnd}
                sortBy={sortBy}
                selectedIds={selectedIds}
                onToggleSelect={handleToggleSelect}
                isSelectingMode={isSelectingMode}
              />
            </SelectionArea>
          </Box>
          
        </Flex>

        {/* Right Column: Task Detail Panel */}
        {selectedTaskId && (
          <Flex
            direction="col"
            className="fixed inset-0 z-50 bg-background md:static md:inset-auto md:z-10 md:w-2/5 md:flex-none h-full overflow-hidden md:border-l border-border"
          >
            <TaskDetailPanel 
              taskId={selectedTaskId} 
              onClose={() => setSelectedTaskId(null)} 
            />
          </Flex>
        )}
        <BulkActionBar 
          selectedCount={selectedIds.size} 
          isSelectingMode={isSelectingMode}
          onSelectAll={() => {
            const ids = new Set<string>();
            tasksForSelectedDate.forEach(t => ids.add(t.id));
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
  );
}
