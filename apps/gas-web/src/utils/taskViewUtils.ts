import {
  endOfDay,
  projectRecurringTasksForDateRange,
  startOfDay,
  toLocalDateKey,
  type Task,
} from '@notoplus/tasks';
import type { NavView } from '@/components/Sidebar';

function matchesSearchQuery(task: Task, query: string): boolean {
  if (!query) return true;
  if (task.title.toLowerCase().includes(query)) return true;
  if (task.description?.toLowerCase().includes(query)) return true;
  return Boolean(task.tags?.some((tag) => tag.toLowerCase().includes(query)));
}

function isPastDueTask(task: Task, anchor: number, todayStart: number, nowMs: number): boolean {
  return task.hasTime ? anchor < nowMs : startOfDay(anchor) < todayStart;
}

export function filterTasksForView(
  tasks: Task[],
  activeView: NavView,
  selectedDayMs: number,
  searchQuery: string,
): Task[] {
  const query = searchQuery.trim().toLowerCase();

  if (activeView.kind === 'timeline') {
    const dayStart = startOfDay(selectedDayMs);
    const dayEnd = endOfDay(selectedDayMs);
    const selectedKey = toLocalDateKey(dayStart);
    const projected = projectRecurringTasksForDateRange(tasks, dayStart, dayEnd);
    return [...tasks, ...projected].filter((t) => {
      if (t.cancelled || t.parentId) return false;
      const anchor = t.scheduledDate ?? t.dueDate;
      return Boolean(anchor && toLocalDateKey(anchor) === selectedKey && matchesSearchQuery(t, query));
    });
  }

  if (activeView.kind === 'inbox') {
    return tasks.filter(
      (t) => !t.cancelled && !t.parentId && !t.scheduledDate && !t.dueDate && matchesSearchQuery(t, query),
    );
  }

  if (activeView.kind === 'overdue') {
    const nowMs = Date.now();
    const todayStart = startOfDay(nowMs);
    return tasks.filter((t) => {
      if (t.completed || t.cancelled || t.parentId) return false;
      const anchor = t.scheduledDate ?? t.dueDate;
      return Boolean(anchor && isPastDueTask(t, anchor, todayStart, nowMs) && matchesSearchQuery(t, query));
    });
  }

  return tasks.filter(
    (t) => !t.cancelled && !t.parentId && t.projectId === activeView.projectId && matchesSearchQuery(t, query),
  );
}

export function sortTasksChronologically(list: Task[]): Task[] {
  return [...list].sort((a, b) => {
    const aTime = a.scheduledDate ?? a.dueDate ?? Number.MAX_SAFE_INTEGER;
    const bTime = b.scheduledDate ?? b.dueDate ?? Number.MAX_SAFE_INTEGER;
    if (aTime !== bTime) return aTime - bTime;
    return b.createdAt - a.createdAt;
  });
}

export interface SidebarCounts {
  todayCount: number;
  inboxCount: number;
  overdueCount: number;
  projectCounts: Record<string, number>;
}

export function computeSidebarCounts(tasks: Task[]): SidebarCounts {
  const nowMs = Date.now();
  const todayStart = startOfDay(nowMs);
  const todayKey = toLocalDateKey(todayStart);
  const projectCounts: Record<string, number> = {};
  let todayCount = 0;
  let inboxCount = 0;
  let overdueCount = 0;

  for (const t of tasks) {
    if (t.completed || t.cancelled || t.parentId) continue;
    if (t.projectId) {
      projectCounts[t.projectId] = (projectCounts[t.projectId] ?? 0) + 1;
    }
    const anchor = t.scheduledDate ?? t.dueDate;
    if (!anchor) {
      inboxCount += 1;
      continue;
    }
    if (toLocalDateKey(anchor) === todayKey) todayCount += 1;
    if (isPastDueTask(t, anchor, todayStart, nowMs)) overdueCount += 1;
  }

  return { todayCount, inboxCount, overdueCount, projectCounts };
}

export function computeSubtaskStatsByParent(
  tasks: Task[],
): Record<string, { completed: number; total: number }> {
  const map: Record<string, { completed: number; total: number }> = {};
  for (const t of tasks) {
    if (!t.parentId || t.cancelled) continue;
    const entry = map[t.parentId] ?? { completed: 0, total: 0 };
    entry.total += 1;
    if (t.completed) entry.completed += 1;
    map[t.parentId] = entry;
  }
  return map;
}
