import type { Task } from '../types';
import { addDays, endOfDay, startOfDay } from './dateUtils';
import { isTaskOverdue } from './taskQueryUtils';

export type StatsMetric = 'completed' | 'created' | 'overdue';
export type StatsTimeframe = '7d' | '30d' | 'year';

export interface StatsDataPoint {
  key: string;
  label: string;
  value: number;
}

export interface TaskStatisticsResult {
  totalCompleted: number;
  totalCreated: number;
  totalOverdue: number;
  totalPending: number;
  completionRate: number;
  points: StatsDataPoint[];
}

interface TimeBucket {
  key: string;
  label: string;
  startMs: number;
  endMs: number;
}

function buildDailyBuckets(daysCount: number, nowMs: number): TimeBucket[] {
  const todayStart = startOfDay(nowMs);
  const buckets: TimeBucket[] = [];

  for (let offset = daysCount - 1; offset >= 0; offset--) {
    const dayStart = addDays(todayStart, -offset);
    const d = new Date(dayStart);
    const label = `${d.getDate()}/${d.getMonth() + 1}`;
    buckets.push({
      key: `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()}`,
      label,
      startMs: dayStart,
      endMs: endOfDay(dayStart),
    });
  }
  return buckets;
}

function buildMonthlyBuckets(nowMs: number, shortMonthNames?: readonly string[]): TimeBucket[] {
  const year = new Date(nowMs).getFullYear();
  const buckets: TimeBucket[] = [];

  for (let monthIdx = 0; monthIdx < 12; monthIdx++) {
    const startMs = new Date(year, monthIdx, 1, 0, 0, 0, 0).getTime();
    const endMs = new Date(year, monthIdx + 1, 0, 23, 59, 59, 999).getTime();
    const label = shortMonthNames?.[monthIdx] ?? `T${monthIdx + 1}`;
    buckets.push({
      key: `${year}-${monthIdx + 1}`,
      label,
      startMs,
      endMs,
    });
  }
  return buckets;
}

function getTaskTimestampForMetric(task: Task, metric: StatsMetric, nowMs: number): number | null {
  if (task.cancelled || task.parentId) return null;
  if (metric === 'completed') {
    return task.completed ? (task.completedAt ?? task.updatedAt) : null;
  }
  if (metric === 'created') {
    return task.createdAt;
  }
  if (!isTaskOverdue(task, nowMs)) return null;
  return task.dueDate ?? task.scheduledDate ?? null;
}

export function computeTaskStatistics(
  tasks: Task[],
  metric: StatsMetric,
  timeframe: StatsTimeframe,
  nowMs: number = Date.now(),
  shortMonthNames?: readonly string[],
): TaskStatisticsResult {
  const rootTasks = tasks.filter((t) => !t.cancelled && !t.parentId);
  const totalCompleted = rootTasks.filter((t) => t.completed).length;
  const totalCreated = rootTasks.length;
  const totalOverdue = rootTasks.filter((t) => isTaskOverdue(t, nowMs)).length;
  const totalPending = rootTasks.filter((t) => !t.completed).length;
  const completionRate = totalCreated > 0 ? Math.round((totalCompleted / totalCreated) * 100) : 0;

  let buckets: TimeBucket[];
  if (timeframe === 'year') {
    buckets = buildMonthlyBuckets(nowMs, shortMonthNames);
  } else {
    buckets = buildDailyBuckets(timeframe === '7d' ? 7 : 30, nowMs);
  }

  const counts = buckets.map(() => 0);
  for (const task of rootTasks) {
    const ts = getTaskTimestampForMetric(task, metric, nowMs);
    if (ts === null) continue;
    const idx = buckets.findIndex((b) => ts >= b.startMs && ts <= b.endMs);
    if (idx !== -1) counts[idx] += 1;
  }

  const points: StatsDataPoint[] = buckets.map((b, i) => ({
    key: b.key,
    label: b.label,
    value: counts[i],
  }));

  return {
    totalCompleted,
    totalCreated,
    totalOverdue,
    totalPending,
    completionRate,
    points,
  };
}

