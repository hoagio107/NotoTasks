import {
  addDays,
  endOfDay,
  formatLocalTime,
  formatLunarDayBadge,
  hasExplicitTime,
  isTaskOverdue,
  isTaskSpanningDate,
  projectRecurringTasksForDateRange,
  sortTasksList,
  startOfDay,
  toLocalDateKey,
  type Project,
  type Task,
} from '@notoplus/tasks';
import { groupTasksByTimeBlock } from '@/constants/tasks';
import { STRINGS } from '@/i18n';

export interface WidgetSectionRowPayload {
  rowType: 'section';
  id: string;
  title: string;
  timeText: string;
  tone: string;
  count: number;
}

export interface WidgetTaskRowPayload {
  rowType: 'task';
  id: string;
  sourceTaskId: string;
  title: string;
  subtitle: string;
  timeText: string;
  projectName: string;
  projectColor: string;
  completed: boolean;
  isOverdue: boolean;
  priority: NonNullable<Task['priority']>;
  hasAlarm: boolean;
  hasReminder: boolean;
  hasRepeat: boolean;
  dueDateKey: string;
  isLastInSection?: boolean;
}

export type WidgetRowPayload = WidgetSectionRowPayload | WidgetTaskRowPayload;

export interface WidgetDayPayload {
  dateKey: string;
  dowLabel: string;
  dayNum: string;
  lunarShort: string;
  lunarFull: string;
  summaryTitle: string;
  pendingCount: number;
  hasPending: boolean;
  rows: WidgetRowPayload[];
}

export interface WidgetWeekPayload {
  weekOffset: number;
  monthLabel: string;
  dayKeys: string[];
}

export interface WidgetRowBuildContext {
  projectMap: Map<string, Project>;
  subtaskCounts: Map<string, { done: number; total: number }>;
  now: number;
  intlLocale: string;
  shouldIncludeDateInMeta: boolean;
}

const MAX_WIDGET_ROWS = 20;
const MAX_SHOWN_TAGS = 2;

export function buildSubtaskCountMap(tasks: Task[]): Map<string, { done: number; total: number }> {
  const map = new Map<string, { done: number; total: number }>();
  for (const t of tasks) {
    if (!t.parentId || t.cancelled) continue;
    const prev = map.get(t.parentId) ?? { done: 0, total: 0 };
    prev.total += 1;
    if (t.completed) prev.done += 1;
    map.set(t.parentId, prev);
  }
  return map;
}

function buildTaskMetaSubtitle(
  task: Task,
  ts: number | undefined,
  sourceId: string,
  ctx: WidgetRowBuildContext,
): string {
  const parts: string[] = [];
  if (ctx.shouldIncludeDateInMeta && ts) {
    parts.push(new Date(ts).toLocaleDateString(ctx.intlLocale, { day: 'numeric', month: 'numeric' }));
  }
  const sub = ctx.subtaskCounts.get(sourceId);
  if (sub && sub.total > 0) parts.push(`✓ ${sub.done}/${sub.total}`);
  if (task.tags && task.tags.length > 0) {
    parts.push(task.tags.slice(0, MAX_SHOWN_TAGS).map((tag) => `#${tag}`).join(' '));
  }
  return parts.join(' · ');
}

function resolveTaskTimeText(task: Task, ts: number | undefined): string {
  if (!ts) return '';
  return (task.hasTime ?? hasExplicitTime(ts)) ? formatLocalTime(ts) : '';
}

export function mapTaskToWidgetRow(task: Task, ctx: WidgetRowBuildContext): WidgetTaskRowPayload {
  const ts = task.dueDate ?? task.scheduledDate;
  const project = task.projectId ? ctx.projectMap.get(task.projectId) : undefined;
  const sourceId = task.virtualSourceTaskId ?? task.id;
  const reminders = task.reminders ?? [];
  return {
    rowType: 'task',
    id: task.id,
    sourceTaskId: sourceId,
    title: task.title,
    subtitle: buildTaskMetaSubtitle(task, ts, sourceId, ctx),
    timeText: resolveTaskTimeText(task, ts),
    projectName: project?.name ?? '',
    projectColor: project?.color ?? '',
    completed: task.completed,
    isOverdue: isTaskOverdue(task, ctx.now),
    priority: task.priority ?? 'none',
    hasAlarm: reminders.some((r) => Boolean(r.isAlarm)),
    hasReminder: reminders.length > 0,
    hasRepeat: Boolean(task.repeatConfig),
    dueDateKey: ts ? toLocalDateKey(ts) : '',
  };
}

function appendPendingWidgetRows(
  rows: WidgetRowPayload[],
  pending: Task[],
  hasCompleted: boolean,
  shouldGroupByTimeBlock: boolean,
  ctx: WidgetRowBuildContext,
): void {
  if (pending.length === 0) return;
  if (shouldGroupByTimeBlock) {
    for (const block of groupTasksByTimeBlock(pending)) {
      rows.push({
        rowType: 'section',
        id: `sec:tb:${block.id}`,
        title: block.title,
        timeText: block.timeStr,
        tone: block.tone,
        count: block.tasks.length,
      });
      for (const task of block.tasks) rows.push(mapTaskToWidgetRow(task, ctx));
    }
    return;
  }
  if (hasCompleted) {
    rows.push({
      rowType: 'section',
      id: 'sec:todo',
      title: STRINGS.calendar.todoSectionTitle,
      timeText: '',
      tone: 'primary',
      count: pending.length,
    });
  }
  for (const task of pending) rows.push(mapTaskToWidgetRow(task, ctx));
}

function markLastRowsInSections(rows: WidgetRowPayload[]): WidgetRowPayload[] {
  return rows.map((row, idx) => {
    if (row.rowType !== 'task') return row;
    const next = rows[idx + 1];
    return !next || next.rowType === 'section' ? { ...row, isLastInSection: true } : row;
  });
}

export function buildGroupedWidgetRows(
  source: Task[],
  hideCompleted: boolean,
  shouldGroupByTimeBlock: boolean,
  ctx: WidgetRowBuildContext,
): { pendingCount: number; rows: WidgetRowPayload[] } {
  const pending = sortTasksList(source.filter((t) => !t.completed), 'time-asc');
  const completed = hideCompleted ? [] : sortTasksList(source.filter((t) => t.completed), 'time-asc');
  const rows: WidgetRowPayload[] = [];
  appendPendingWidgetRows(rows, pending, completed.length > 0, shouldGroupByTimeBlock, ctx);
  if (completed.length > 0) {
    rows.push({
      rowType: 'section',
      id: 'sec:completed',
      title: STRINGS.calendar.completedSectionTitle,
      timeText: '',
      tone: 'success',
      count: completed.length,
    });
    for (const task of completed) rows.push(mapTaskToWidgetRow(task, ctx));
  }
  return {
    pendingCount: pending.length,
    rows: markLastRowsInSections(rows.slice(0, MAX_WIDGET_ROWS)),
  };
}

function getMondayStartMs(referenceMs: number): number {
  const d = new Date(startOfDay(referenceMs));
  const day = d.getDay();
  return addDays(d.getTime(), day === 0 ? -6 : 1 - day);
}

function formatWeekMonthLabel(weekStartMs: number, intlLocale: string): string {
  const startDate = new Date(weekStartMs);
  const endDate = new Date(addDays(weekStartMs, 6));
  const label =
    startDate.getMonth() === endDate.getMonth()
      ? startDate.toLocaleDateString(intlLocale, { month: 'long', year: 'numeric' })
      : `${startDate.toLocaleDateString(intlLocale, { month: 'short' })} – ${endDate.toLocaleDateString(intlLocale, { month: 'short', year: 'numeric' })}`;
  return label.charAt(0).toUpperCase() + label.slice(1);
}

export function buildTimelineWeeksAndDays(params: {
  allTasks: Task[];
  activeRoot: Task[];
  todayStart: number;
  locale: 'vi' | 'en';
  intlLocale: string;
  hideCompleted: boolean;
  shouldGroupByTimeBlock: boolean;
  rowCtx: WidgetRowBuildContext;
}): { weeks: WidgetWeekPayload[]; days: Record<string, WidgetDayPayload>; todayKey: string } {
  const { allTasks, activeRoot, todayStart, locale, intlLocale, hideCompleted, shouldGroupByTimeBlock, rowCtx } = params;
  const todayKey = toLocalDateKey(todayStart);
  const currentMonday = getMondayStartMs(todayStart);
  const projectedVirtual = projectRecurringTasksForDateRange(
    allTasks,
    addDays(currentMonday, -7),
    endOfDay(addDays(currentMonday, 13)),
  );
  const weeks: WidgetWeekPayload[] = [];
  const days: Record<string, WidgetDayPayload> = {};

  for (const weekOffset of [-1, 0, 1]) {
    const weekMonday = addDays(currentMonday, weekOffset * 7);
    const dayKeys: string[] = [];
    for (let offset = 0; offset < 7; offset++) {
      const dayStart = addDays(weekMonday, offset);
      const dayEnd = endOfDay(dayStart);
      const dayDate = new Date(dayStart);
      const dateKey = toLocalDateKey(dayStart);
      const concrete = activeRoot.filter((t) => isTaskSpanningDate(t, dayStart, dayEnd));
      const concreteSeriesIds = new Set(concrete.map((t) => t.seriesId ?? t.id));
      const virtualForDay = projectedVirtual.filter(
        (v) =>
          isTaskSpanningDate(v, dayStart, dayEnd) &&
          !concreteSeriesIds.has(v.seriesId ?? v.virtualSourceTaskId ?? v.id),
      );
      const grouped = buildGroupedWidgetRows(
        virtualForDay.length > 0 ? [...concrete, ...virtualForDay] : concrete,
        hideCompleted,
        shouldGroupByTimeBlock,
        { ...rowCtx, shouldIncludeDateInMeta: false },
      );
      const lunarFullBase = formatLunarDayBadge(dayDate, { locale, shouldAlwaysIncludeMonth: true });
      days[dateKey] = {
        dateKey,
        dowLabel: STRINGS.calendar.weekdaysShort[dayDate.getDay()] ?? '',
        dayNum: String(dayDate.getDate()),
        lunarShort: formatLunarDayBadge(dayDate, { locale }),
        lunarFull: `${lunarFullBase} (${STRINGS.today.lunarSuffix})`,
        summaryTitle:
          dateKey === todayKey
            ? STRINGS.today.title
            : dayDate.toLocaleDateString(intlLocale, { weekday: 'short', day: 'numeric', month: 'numeric' }),
        pendingCount: grouped.pendingCount,
        hasPending: grouped.pendingCount > 0,
        rows: grouped.rows,
      };
      dayKeys.push(dateKey);
    }
    weeks.push({ weekOffset, monthLabel: formatWeekMonthLabel(weekMonday, intlLocale), dayKeys });
  }
  return { weeks, days, todayKey };
}
