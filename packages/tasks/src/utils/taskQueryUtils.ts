import type { SortOption } from '../stores/types';
import type { Task } from '../types';
import { hasExplicitTime, startOfDay } from './dateUtils';

export interface TaskFilterSortCriteria {
  searchQuery?: string;
  showCompleted?: boolean;
  filterOverdue?: boolean;
  filterPriority?: string[];
  filterProjectIds?: string[];
  filterTags?: string[];
  sortBy?: SortOption;
  nowMs?: number;
}

const PRIORITY_WEIGHT: Record<NonNullable<Task['priority']>, number> = {
  urgent: 4,
  high: 3,
  medium: 2,
  low: 1,
  none: 0,
};

export function isTaskOverdue(task: Task, nowMs: number = Date.now()): boolean {
  if (task.completed || task.cancelled) return false;
  const effectiveTs = task.dueDate ?? task.scheduledDate;
  if (!effectiveTs) return false;
  const todayStartMs = startOfDay(nowMs);
  return hasExplicitTime(effectiveTs) ? effectiveTs < nowMs : startOfDay(effectiveTs) < todayStartMs;
}

function matchesPriorityAndProject(task: Task, criteria: TaskFilterSortCriteria): boolean {
  const priorities = criteria.filterPriority;
  if (priorities && priorities.length > 0) {
    const taskPriority = task.priority ?? 'none';
    if (!priorities.includes(taskPriority)) return false;
  }

  const projectIds = criteria.filterProjectIds;
  if (projectIds && projectIds.length > 0) {
    const pid = task.projectId ?? '__inbox__';
    if (!projectIds.includes(pid)) return false;
  }
  return true;
}

function matchesTagsAndSearch(task: Task, criteria: TaskFilterSortCriteria): boolean {
  const requiredTags = criteria.filterTags;
  if (requiredTags && requiredTags.length > 0) {
    const taskTagsLower = new Set((task.tags ?? []).map((t) => t.toLowerCase()));
    const hasMatchingTag = requiredTags.some((tag) => taskTagsLower.has(tag.toLowerCase()));
    if (!hasMatchingTag) return false;
  }

  const rawQuery = criteria.searchQuery?.trim().toLowerCase();
  if (rawQuery) {
    const inTitle = task.title.toLowerCase().includes(rawQuery);
    const inDesc = Boolean(task.description?.toLowerCase().includes(rawQuery));
    if (!inTitle && !inDesc) return false;
  }
  return true;
}

export function matchesTaskFilter(task: Task, criteria: TaskFilterSortCriteria): boolean {
  if (task.cancelled) return false;
  if (criteria.showCompleted === false && task.completed) return false;
  if (criteria.filterOverdue && !isTaskOverdue(task, criteria.nowMs)) return false;
  if (!matchesPriorityAndProject(task, criteria)) return false;
  return matchesTagsAndSearch(task, criteria);
}

function getEffectiveSortTime(task: Task, fallbackValue: number): number {
  const ts = task.scheduledDate ?? task.dueDate;
  if (!ts) return fallbackValue;
  return ts;
}

function compareBySortOption(a: Task, b: Task, sortBy: SortOption): number {
  switch (sortBy) {
    case 'name-asc':
      return a.title.localeCompare(b.title);
    case 'name-desc':
      return b.title.localeCompare(a.title);
    case 'priority-desc':
      return PRIORITY_WEIGHT[b.priority ?? 'none'] - PRIORITY_WEIGHT[a.priority ?? 'none'];
    case 'priority-asc':
      return PRIORITY_WEIGHT[a.priority ?? 'none'] - PRIORITY_WEIGHT[b.priority ?? 'none'];
    case 'time-asc':
      return (
        getEffectiveSortTime(a, Number.MAX_SAFE_INTEGER) -
        getEffectiveSortTime(b, Number.MAX_SAFE_INTEGER)
      );
    case 'time-desc':
      return getEffectiveSortTime(b, 0) - getEffectiveSortTime(a, 0);
    case 'default':
    default: {
      const orderA = a.order ?? Number.MAX_SAFE_INTEGER;
      const orderB = b.order ?? Number.MAX_SAFE_INTEGER;
      if (orderA !== orderB) return orderA - orderB;
      return b.createdAt - a.createdAt;
    }
  }
}

export function sortTasksList(tasks: Task[], sortBy: SortOption = 'default'): Task[] {
  return [...tasks].sort((a, b) => compareBySortOption(a, b, sortBy));
}

export function filterAndSortTasks(tasks: Task[], criteria: TaskFilterSortCriteria): Task[] {
  const filtered = tasks.filter((task) => matchesTaskFilter(task, criteria));
  return sortTasksList(filtered, criteria.sortBy ?? 'default');
}

export function countActiveTaskFilters(criteria: TaskFilterSortCriteria): number {
  let count = 0;
  if (criteria.filterOverdue) count += 1;
  if ((criteria.filterPriority?.length ?? 0) > 0) count += 1;
  if ((criteria.filterProjectIds?.length ?? 0) > 0) count += 1;
  if ((criteria.filterTags?.length ?? 0) > 0) count += 1;
  return count;
}

export function isRecurringSeriesEnded(task: Task, nowMs: number = Date.now()): boolean {
  const cfg = task.repeatConfig;
  if (!cfg || Object.keys(cfg).length === 0) return true;
  if (task.completed && !task.nextOccurrenceId) return true;
  if (cfg.endMode === 'date' && cfg.endDate && startOfDay(cfg.endDate) < startOfDay(nowMs)) {
    return true;
  }
  if (
    cfg.endMode === 'occurrences' &&
    cfg.endOccurrences &&
    (task.occurrencesCount ?? 0) >= cfg.endOccurrences
  ) {
    return true;
  }
  return false;
}

export function partitionRecurringTasks(
  tasks: Task[],
  nowMs: number = Date.now(),
): { ongoing: Task[]; finished: Task[] } {
  const bySeries = new Map<string, Task>();

  for (const task of tasks) {
    if (task.cancelled || task.parentId || !task.repeatConfig) continue;
    if (Object.keys(task.repeatConfig).length === 0) continue;

    const seriesKey = task.seriesId ?? task.id;
    const prev = bySeries.get(seriesKey);
    if (!prev || (prev.completed && !task.completed) || task.updatedAt > prev.updatedAt) {
      bySeries.set(seriesKey, task);
    }
  }

  const ongoing: Task[] = [];
  const finished: Task[] = [];
  for (const head of bySeries.values()) {
    if (isRecurringSeriesEnded(head, nowMs)) {
      finished.push(head);
    } else {
      ongoing.push(head);
    }
  }

  return { ongoing, finished };
}

