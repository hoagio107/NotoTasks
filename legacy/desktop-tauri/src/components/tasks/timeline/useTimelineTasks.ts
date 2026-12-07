import { useMemo } from 'react';
import {
  endOfDay,
  projectRecurringTasksForDateRange,
  startOfDay,
  type Task,
} from '@notoplus/tasks';
import { arrayMove } from '@dnd-kit/sortable';
import type { DragEndEvent } from '@dnd-kit/core';

interface UseTimelineTasksProps {
  tasks: Task[];
  searchQuery: string;
  selectedDate: Date;
  showCompleted: boolean;
  showSubtasksInList: boolean;
  filterProjectIds: string[];
  sortBy: string;
  filterPriority?: string[];
  filterOverdue?: boolean;
  filterTags?: string[];
  groupByTimeBlock: boolean;
  reorderTasksForSubset: (taskIds: string[]) => void;
}

const PRIORITY_WEIGHTS: Record<string, number> = {
  urgent: 4,
  high: 3,
  medium: 2,
  low: 1,
};

const getPriorityWeight = (p?: string): number => (p ? (PRIORITY_WEIGHTS[p] ?? 0) : 0);

const getTaskEffectiveTime = (t: Task): number => t.scheduledDate ?? t.dueDate ?? t.createdAt;

const SORT_COMPARATORS: Record<string, (a: Task, b: Task) => number> = {
  'name-asc': (a, b) => a.title.localeCompare(b.title),
  'name-desc': (a, b) => b.title.localeCompare(a.title),
  'priority-desc': (a, b) => getPriorityWeight(b.priority) - getPriorityWeight(a.priority),
  'priority-asc': (a, b) => getPriorityWeight(a.priority) - getPriorityWeight(b.priority),
  'time-asc': (a, b) => getTaskEffectiveTime(a) - getTaskEffectiveTime(b),
  'time-desc': (a, b) => getTaskEffectiveTime(b) - getTaskEffectiveTime(a),
};

const defaultTaskComparator = (a: Task, b: Task): number =>
  (a.order ?? 0) - (b.order ?? 0) || a.createdAt - b.createdAt;

interface TimelineFilterCriteria {
  query: string;
  now: number;
  dayStartMs: number;
  showCompleted: boolean;
  showSubtasksInList: boolean;
  filterProjectIds: string[];
  filterPriority?: string[];
  filterOverdue?: boolean;
  filterTags?: string[];
}

function isTaskMatchingPropertyFilters(t: Task, c: TimelineFilterCriteria): boolean {
  if (c.filterProjectIds.length > 0 && (!t.projectId || !c.filterProjectIds.includes(t.projectId))) {
    return false;
  }
  if (c.query && !t.title.toLowerCase().includes(c.query)) {
    return false;
  }
  if (c.filterPriority && c.filterPriority.length > 0 && !c.filterPriority.includes(t.priority || 'none')) {
    return false;
  }
  if (c.filterTags && c.filterTags.length > 0 && !c.filterTags.some((tag) => t.tags?.includes(tag))) {
    return false;
  }
  return true;
}

function isTaskActiveOverdue(t: Task, now: number): boolean {
  const dueRef = t.dueDate ?? t.scheduledDate;
  return Boolean(!t.completed && !t.cancelled && !t.isVirtualOccurrence && dueRef && dueRef < now);
}

function matchesTimelineFilter(t: Task, c: TimelineFilterCriteria): boolean {
  if (!c.showSubtasksInList && t.parentId) return false;
  const startSource = t.scheduledDate ?? t.dueDate;
  if (!startSource) return false;
  if (!c.showCompleted && (t.completed || t.cancelled)) return false;
  if (!isTaskMatchingPropertyFilters(t, c)) return false;
  if (c.filterOverdue && !isTaskActiveOverdue(t, c.now)) return false;

  const spanStart = startOfDay(startSource);
  const spanEnd = startOfDay(t.dueDate && t.dueDate > startSource ? t.dueDate : startSource);
  return c.dayStartMs >= spanStart && c.dayStartMs <= spanEnd;
}

export function useTimelineTasks({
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
}: UseTimelineTasksProps) {
  const tasksForSelectedDate = useMemo(() => {
    const query = searchQuery.toLowerCase().trim();
    const now = Date.now();
    const dayStartMs = startOfDay(selectedDate);
    const dayEndMs = endOfDay(dayStartMs);

    const projectedVirtual = projectRecurringTasksForDateRange(tasks, dayStartMs, dayEndMs, now);
    const combinedTasks =
      projectedVirtual.length > 0 ? [...tasks, ...projectedVirtual] : tasks;

    const criteria: TimelineFilterCriteria = {
      query,
      now,
      dayStartMs,
      showCompleted,
      showSubtasksInList,
      filterProjectIds,
      filterPriority,
      filterOverdue,
      filterTags,
    };

    const comparator = SORT_COMPARATORS[sortBy] ?? defaultTaskComparator;
    const result = combinedTasks.filter((t) => matchesTimelineFilter(t, criteria));
    result.sort(comparator);

    return result;
  }, [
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
  ]);

  const timeBlocks = useMemo(() => {
    if (!groupByTimeBlock) return null;
    const morning: Task[] = [];
    const afternoon: Task[] = [];
    const evening: Task[] = [];
    const anytime: Task[] = [];
    const selectedDayMs = startOfDay(selectedDate);

    tasksForSelectedDate.forEach((t) => {
      const rawStart = t.scheduledDate ?? t.dueDate;
      if (!rawStart) {
        anytime.push(t);
        return;
      }
      const startMs = startOfDay(rawStart);
      const endMs = startOfDay(t.dueDate && t.dueDate > rawStart ? t.dueDate : rawStart);

      let ts: number | undefined;
      if (startMs === endMs) {
        ts = t.scheduledDate ?? t.dueDate;
      } else if (selectedDayMs === startMs) {
        ts = t.scheduledDate;
      } else if (selectedDayMs === endMs) {
        ts = t.dueDate;
      }

      if (!ts) {
        anytime.push(t);
        return;
      }

      const d = new Date(ts);
      if (d.getHours() === 0 && d.getMinutes() === 0) {
        anytime.push(t);
      } else if (d.getHours() < 12) {
        morning.push(t);
      } else if (d.getHours() < 18) {
        afternoon.push(t);
      } else {
        evening.push(t);
      }
    });

    return [
      {
        id: 'morning',
        label: 'Morning',
        icon: '🌅',
        items: morning,
        timeStr: '06:00 - 11:59',
        bgClass: 'bg-orange-500/5',
        borderClass: 'border-orange-500/20',
        textClass: 'text-orange-600 dark:text-orange-400',
        badgeClass:
          'bg-orange-500/10 text-orange-600 dark:bg-orange-500/20 dark:text-orange-400',
        ringClass: 'ring-orange-500/30',
      },
      {
        id: 'afternoon',
        label: 'Afternoon',
        icon: '☀️',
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
        icon: '🌙',
        items: evening,
        timeStr: '18:00 - 23:59',
        bgClass: 'bg-purple-500/5',
        borderClass: 'border-purple-500/20',
        textClass: 'text-purple-600 dark:text-purple-400',
        badgeClass:
          'bg-purple-500/10 text-purple-600 dark:bg-purple-500/20 dark:text-purple-400',
        ringClass: 'ring-purple-500/30',
      },
      {
        id: 'anytime',
        label: 'Anytime',
        icon: '📌',
        items: anytime,
        timeStr: 'All day',
        bgClass: 'bg-green-500/5',
        borderClass: 'border-green-500/20',
        textClass: 'text-green-600 dark:text-green-400',
        badgeClass: 'bg-green-500/10 text-green-600 dark:bg-green-500/20 dark:text-green-400',
        ringClass: 'ring-green-500/30',
      },
    ].filter((b) => b.items.length > 0);
  }, [tasksForSelectedDate, groupByTimeBlock, selectedDate]);

  const handleDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;

    if (over && active.id !== over.id) {
      const oldIndex = tasksForSelectedDate.findIndex((t) => t.id === active.id);
      const newIndex = tasksForSelectedDate.findIndex((t) => t.id === over.id);

      const newArray = arrayMove(tasksForSelectedDate, oldIndex, newIndex);
      reorderTasksForSubset(
        newArray.filter((t) => !t.isVirtualOccurrence).map((t) => t.id),
      );
    }
  };

  return {
    tasksForSelectedDate,
    timeBlocks,
    handleDragEnd,
  };
}
