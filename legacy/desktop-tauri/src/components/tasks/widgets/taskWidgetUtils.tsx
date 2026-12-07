import {
  IconLayoutGrid,
  IconCalendar,
  IconInbox,
  IconAlertCircle,
} from '@tabler/icons-react';
import React from 'react';
import { invoke } from '@tauri-apps/api/core';
import { startOfDay, startOfDayDate, type Project, type Task } from '@notoplus/tasks';
import type { DEFAULT_WIDGET_CONFIG } from '@notoplus/core';
import { ProjectIcon } from '../ProjectIcon';

export type WidgetConfigState = typeof DEFAULT_WIDGET_CONFIG;

export interface WidgetTaskGroup {
  id: string;
  name: string;
  tasks: Task[];
}

type EffectiveSortMode =
  | { kind: 'priority'; dir: 1 | -1 }
  | { kind: 'name'; dir: 1 | -1 }
  | { kind: 'date'; dir: 1 | -1 }
  | { kind: 'order' };

const PRIORITY_WEIGHT: Record<string, number> = {
  none: 0,
  low: 1,
  medium: 2,
  high: 3,
  urgent: 4,
};

const WIDGET_SORT_MODES: Record<string, EffectiveSortMode> = {
  priority: { kind: 'priority', dir: -1 },
  name: { kind: 'name', dir: 1 },
  date: { kind: 'date', dir: -1 },
};

const GLOBAL_SORT_MODES: Record<string, EffectiveSortMode> = {
  'priority-asc': { kind: 'priority', dir: 1 },
  'priority-desc': { kind: 'priority', dir: -1 },
  'name-asc': { kind: 'name', dir: 1 },
  'name-desc': { kind: 'name', dir: -1 },
  'time-asc': { kind: 'date', dir: 1 },
  'time-desc': { kind: 'date', dir: -1 },
};

const HEADER_ICON_CLASS = 'w-4 h-4 mr-2';

function renderProjectHeaderIcon(project?: Project | null): React.ReactNode {
  return (
    <ProjectIcon
      icon={project?.icon}
      colorClass={project?.colorClass ?? 'var(--color-primary)'}
      sizeClass="w-4 h-4"
      className="mr-2"
    />
  );
}

export function getWidgetViewTitleContent(
  viewMode: WidgetConfigState['viewMode'],
  viewProjectId: string | undefined,
  projects: Project[],
): { text: string; icon: React.ReactNode } {
  switch (viewMode) {
    case 'timeline':
      return { text: 'Timeline', icon: <IconLayoutGrid className={HEADER_ICON_CLASS} /> };
    case 'calendar':
      return { text: 'Diary', icon: <IconCalendar className={HEADER_ICON_CLASS} /> };
    case 'project': {
      const project = viewProjectId ? projects.find((p) => p.id === viewProjectId) : null;
      return { text: project?.name || 'Project', icon: renderProjectHeaderIcon(project) };
    }
    case 'unplanned':
      return { text: 'Unplanned', icon: <IconInbox className={HEADER_ICON_CLASS} /> };
    case 'overdue':
      return { text: 'Overdue', icon: <IconAlertCircle className={HEADER_ICON_CLASS} /> };
    default:
      return { text: 'Tasks', icon: null };
  }
}

function comparePrimaryByMode(a: Task, b: Task, mode: EffectiveSortMode): number {
  if (mode.kind === 'priority') {
    const pa = PRIORITY_WEIGHT[a.priority || 'none'] ?? 0;
    const pb = PRIORITY_WEIGHT[b.priority || 'none'] ?? 0;
    return (pa - pb) * mode.dir;
  }
  if (mode.kind === 'name') {
    return a.title.localeCompare(b.title) * mode.dir;
  }
  if (mode.kind === 'date') {
    const da = a.scheduledDate ?? a.dueDate ?? a.createdAt;
    const db = b.scheduledDate ?? b.dueDate ?? b.createdAt;
    return (da - db) * mode.dir;
  }
  return 0;
}

export function sortWidgetTasks(
  taskList: Task[],
  widgetSortBy: string,
  globalSortBy: string,
): Task[] {
  const mode: EffectiveSortMode =
    widgetSortBy === 'default'
      ? (GLOBAL_SORT_MODES[globalSortBy] ?? { kind: 'order' })
      : (WIDGET_SORT_MODES[widgetSortBy] ?? { kind: 'order' });

  return [...taskList].sort((a, b) => {
    const primary = comparePrimaryByMode(a, b, mode);
    if (primary !== 0) return primary;
    return (a.order ?? 0) - (b.order ?? 0);
  });
}

function groupTasksByList(taskList: Task[], projects: Project[]): WidgetTaskGroup[] {
  const groups: Record<string, Task[]> = {};
  for (const task of taskList) {
    const pId = task.projectId || 'inbox';
    if (!groups[pId]) groups[pId] = [];
    groups[pId].push(task);
  }
  return Object.keys(groups).map((pId) => ({
    id: pId,
    name: pId === 'inbox' ? 'Inbox' : (projects.find((p) => p.id === pId)?.name ?? 'List'),
    tasks: groups[pId],
  }));
}

function groupTasksByDate(taskList: Task[]): WidgetTaskGroup[] {
  const buckets: Record<'past' | 'today' | 'tomorrow' | 'upcoming' | 'nodate', Task[]> = {
    past: [],
    today: [],
    tomorrow: [],
    upcoming: [],
    nodate: [],
  };

  const todayStartMs = startOfDay(Date.now());
  const tomorrowDate = startOfDayDate(Date.now());
  tomorrowDate.setDate(tomorrowDate.getDate() + 1);
  const tomorrowStartMs = tomorrowDate.getTime();

  for (const task of taskList) {
    const ts = task.scheduledDate ?? task.dueDate;
    if (!ts) {
      buckets.nodate.push(task);
      continue;
    }
    const taskDayMs = startOfDay(ts);
    if (taskDayMs < todayStartMs) buckets.past.push(task);
    else if (taskDayMs === todayStartMs) buckets.today.push(task);
    else if (taskDayMs === tomorrowStartMs) buckets.tomorrow.push(task);
    else buckets.upcoming.push(task);
  }

  return [
    { id: 'past', name: 'Past', tasks: buckets.past },
    { id: 'today', name: 'Today', tasks: buckets.today },
    { id: 'tomorrow', name: 'Tomorrow', tasks: buckets.tomorrow },
    { id: 'upcoming', name: 'Upcoming', tasks: buckets.upcoming },
    { id: 'nodate', name: 'No Date', tasks: buckets.nodate },
  ].filter((g) => g.tasks.length > 0);
}

export function groupWidgetTasks(
  taskList: Task[],
  groupBy: string,
  projects: Project[],
): WidgetTaskGroup[] {
  if (groupBy === 'list') return groupTasksByList(taskList, projects);
  if (groupBy === 'date') return groupTasksByDate(taskList);
  return [{ id: 'all', name: 'Tasks', tasks: taskList }];
}

function applyGlobalWidgetFilters(
  taskList: Task[],
  filterPriority?: string[],
  filterTags?: string[],
): Task[] {
  let result = taskList;
  if (filterPriority && filterPriority.length > 0) {
    result = result.filter((t) => filterPriority.includes(t.priority || 'none'));
  }
  if (filterTags && filterTags.length > 0) {
    result = result.filter((t) => filterTags.some((tag) => t.tags?.includes(tag)));
  }
  return result;
}

export function filterWidgetTaskBuckets(params: {
  tasks: Task[];
  viewMode: WidgetConfigState['viewMode'];
  viewProjectId?: string;
  filterPriority?: string[];
  filterTags?: string[];
}): { filteredPending: Task[]; filteredCompleted: Task[] } {
  const { tasks, viewMode, viewProjectId, filterPriority, filterTags } = params;
  let pending = tasks.filter((t) => !t.completed);
  let completed = tasks.filter((t) => t.completed);

  if (viewMode === 'project') {
    pending = pending.filter((t) => t.projectId === viewProjectId);
    completed = completed.filter((t) => t.projectId === viewProjectId);
  } else if (viewMode === 'unplanned') {
    pending = pending.filter((t) => !t.scheduledDate);
    completed = completed.filter((t) => !t.scheduledDate);
  } else if (viewMode === 'overdue') {
    const now = Date.now();
    pending = pending.filter((t) => Boolean(t.dueDate && t.dueDate < now));
    completed = [];
  }

  return {
    filteredPending: applyGlobalWidgetFilters(pending, filterPriority, filterTags),
    filteredCompleted: applyGlobalWidgetFilters(completed, filterPriority, filterTags),
  };
}

export async function openWidgetConfigWindow(widgetId: string, e: React.MouseEvent): Promise<void> {
  try {
    const configWidth = 400;
    const configHeight = 600;
    let x = e.screenX;
    let y = e.screenY;

    if (x + configWidth > window.screen.availWidth) {
      x = window.screen.availWidth - configWidth - 20;
    }
    if (y + configHeight > window.screen.availHeight) {
      y = window.screen.availHeight - configHeight - 20;
    }

    await invoke('spawn_widget_config', { widgetId, x, y });
  } catch (error) {
    console.error('Failed to open widget config', error);
  }
}
