import React from 'react';
import type { Project, Task } from '@notoplus/tasks';
import { getTaskPriorityWeight, matchesTaskMetadataFilters } from '../taskListFilterUtils';
import { ProjectIcon } from '../ProjectIcon';

export const DEFAULT_PRIMARY_COLOR = 'var(--color-primary)';

export const KANBAN_PRIORITY_IDS = ['urgent', 'high', 'medium', 'low', 'none'];

const KANBAN_BASE_COLUMNS = [
  {
    id: 'urgent',
    title: 'Urgent',
    iconColor: 'text-urgent-primary',
    badgeClass: 'bg-urgent-primary text-urgent-primary',
  },
  {
    id: 'high',
    title: 'High',
    iconColor: 'text-destructive',
    badgeClass: 'bg-destructive/10 text-destructive',
  },
  {
    id: 'medium',
    title: 'Medium',
    iconColor: 'text-warning-primary',
    badgeClass: 'bg-warning-primary text-warning-primary',
  },
  {
    id: 'low',
    title: 'Low',
    iconColor: 'text-success-primary',
    badgeClass: 'bg-success-primary text-success-primary',
  },
  {
    id: 'none',
    title: 'No Priority',
    iconColor: 'text-muted-foreground',
    badgeClass: 'bg-muted text-muted-foreground',
  },
];

export interface BoardTaskFilterParams {
  activeProjectId: string;
  query: string;
  showSubtasksInList: boolean;
  showCompleted: boolean;
  filterPriority?: string[];
  filterTags?: string[];
  filterOverdue: boolean;
  now: number;
}

export function matchesBoardProjectTask(task: Task, params: BoardTaskFilterParams): boolean {
  if (task.projectId !== params.activeProjectId) return false;
  if (!params.showSubtasksInList && task.parentId) return false;
  if (!params.showCompleted && task.completed) return false;
  if (params.filterOverdue && (task.completed || !task.dueDate || task.dueDate >= params.now)) {
    return false;
  }
  return matchesTaskMetadataFilters(task, {
    query: params.query,
    filterProjectIds: [],
    filterPriority: params.filterPriority,
    filterTags: params.filterTags,
  });
}

function getScheduledRank(task: Task): number {
  return task.scheduledDate ?? Number.MAX_SAFE_INTEGER;
}

const PRIMARY_BOARD_SORTERS: Record<string, (a: Task, b: Task) => number> = {
  'priority-desc': (a, b) => getTaskPriorityWeight(b.priority) - getTaskPriorityWeight(a.priority),
  'priority-asc': (a, b) => getTaskPriorityWeight(a.priority) - getTaskPriorityWeight(b.priority),
  'time-asc': (a, b) => getScheduledRank(a) - getScheduledRank(b),
  'time-desc': (a, b) => getScheduledRank(b) - getScheduledRank(a),
  'name-asc': (a, b) => a.title.localeCompare(b.title),
  'name-desc': (a, b) => b.title.localeCompare(a.title),
};

export function compareBoardProjectTasks(a: Task, b: Task, sortBy: string): number {
  const primarySorter = PRIMARY_BOARD_SORTERS[sortBy];
  if (primarySorter) {
    const diff = primarySorter(a, b);
    if (diff !== 0) return diff;
  }
  if (a.completed === b.completed) {
    return b.createdAt - a.createdAt;
  }
  return a.completed ? 1 : -1;
}

export function buildKanbanColumns(tasks: Task[], sortBy: string) {
  const cols =
    sortBy === 'priority-asc' ? [...KANBAN_BASE_COLUMNS].reverse() : KANBAN_BASE_COLUMNS;
  return cols.map((col) => ({
    ...col,
    tasks: tasks.filter((t) => (t.priority || 'none') === col.id),
  }));
}

export function renderActiveProjectHeaderIcon(project: Project) {
  return (
    <ProjectIcon
      icon={project.icon}
      colorClass={project.colorClass ?? DEFAULT_PRIMARY_COLOR}
      sizeClass="w-6 h-6"
    />
  );
}

export function resolveProjectCssColor(project: Project): string {
  const candidate = (project.colorClass || project.color || '').trim();
  if (
    candidate.startsWith('#') ||
    candidate.startsWith('var(') ||
    candidate.startsWith('rgb') ||
    candidate.startsWith('hsl') ||
    candidate.startsWith('oklch')
  ) {
    return candidate;
  }
  return DEFAULT_PRIMARY_COLOR;
}

export function getActiveProjectCardStyle(
  project: Project,
  isActive: boolean,
): React.CSSProperties {
  if (!isActive) return {};
  const cssColor = resolveProjectCssColor(project);
  const isHex = cssColor.startsWith('#');
  return {
    '--prj-color': cssColor,
    backgroundColor: isHex
      ? 'color-mix(in srgb, color-mix(in srgb, var(--prj-color) 70%, var(--foreground)) 10%, transparent)'
      : 'color-mix(in srgb, var(--prj-color) 10%, transparent)',
  } as React.CSSProperties;
}

export function getProjectProgressTrackStyle(project: Project): React.CSSProperties {
  const cssColor = resolveProjectCssColor(project);
  const isHex = cssColor.startsWith('#');
  return {
    '--prj-color': cssColor,
    backgroundColor: isHex
      ? 'color-mix(in srgb, color-mix(in srgb, var(--prj-color) 70%, var(--foreground)) 25%, transparent)'
      : 'color-mix(in srgb, var(--prj-color) 25%, transparent)',
  } as React.CSSProperties;
}
