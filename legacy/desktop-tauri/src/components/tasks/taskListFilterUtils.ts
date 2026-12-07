import type { Task } from '@notoplus/tasks';

const PRIORITY_WEIGHTS: Record<string, number> = {
  urgent: 4,
  high: 3,
  medium: 2,
  low: 1,
};

export function getTaskPriorityWeight(priority?: string): number {
  return priority ? (PRIORITY_WEIGHTS[priority] ?? 0) : 0;
}

function getTaskSortTimestamp(task: Task): number {
  return task.scheduledDate ?? task.dueDate ?? task.createdAt;
}

const SORT_COMPARATORS: Record<string, (a: Task, b: Task) => number> = {
  'name-asc': (a, b) => a.title.localeCompare(b.title),
  'name-desc': (a, b) => b.title.localeCompare(a.title),
  'priority-desc': (a, b) => getTaskPriorityWeight(b.priority) - getTaskPriorityWeight(a.priority),
  'priority-asc': (a, b) => getTaskPriorityWeight(a.priority) - getTaskPriorityWeight(b.priority),
  'time-asc': (a, b) => getTaskSortTimestamp(a) - getTaskSortTimestamp(b),
  'time-desc': (a, b) => getTaskSortTimestamp(b) - getTaskSortTimestamp(a),
};

export function sortTaskList(tasks: Task[], sortBy: string): Task[] {
  const comparator = SORT_COMPARATORS[sortBy] ?? ((a: Task, b: Task) => b.createdAt - a.createdAt);
  return [...tasks].sort(comparator);
}

export interface TaskMetadataFilterOptions {
  query: string;
  filterProjectIds: string[];
  filterPriority?: string[];
  filterTags?: string[];
}

export function matchesTaskMetadataFilters(
  task: Task,
  options: TaskMetadataFilterOptions,
): boolean {
  const { query, filterProjectIds, filterPriority, filterTags } = options;
  if (
    filterProjectIds.length > 0 &&
    (!task.projectId || !filterProjectIds.includes(task.projectId))
  ) {
    return false;
  }
  if (query && !task.title.toLowerCase().includes(query)) {
    return false;
  }
  if (
    filterPriority &&
    filterPriority.length > 0 &&
    !filterPriority.includes(task.priority || 'none')
  ) {
    return false;
  }
  if (
    filterTags &&
    filterTags.length > 0 &&
    !filterTags.some((tag) => task.tags?.includes(tag))
  ) {
    return false;
  }
  return true;
}
