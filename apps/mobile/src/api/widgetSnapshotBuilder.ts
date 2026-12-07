import { DEFAULT_WIDGET_CONFIG, type WidgetConfig } from '@notoplus/core';
import {
  formatLunarDayBadge,
  isTaskOverdue,
  startOfDay,
  useTasksStore,
  type Project,
  type Task,
} from '@notoplus/tasks';
import { STRINGS, useMobileLocaleStore } from '@/i18n';
import {
  buildGroupedWidgetRows,
  buildSubtaskCountMap,
  buildTimelineWeeksAndDays,
  type WidgetRowPayload,
} from './widgetSnapshotHelpers';

type WidgetModeKey = 'timeline' | 'unplanned' | 'overdue' | 'project';

const MAX_WIDGET_PROJECTS = 12;

interface WidgetProjectBucket {
  id: string;
  name: string;
  color: string;
  pendingCount: number;
  rows: WidgetRowPayload[];
}

function buildProjectBuckets(
  activeProjects: Project[],
  activeRoot: Task[],
  hideCompleted: boolean,
  baseRowCtx: Parameters<typeof buildGroupedWidgetRows>[3],
): WidgetProjectBucket[] {
  return activeProjects.slice(0, MAX_WIDGET_PROJECTS).map((proj) => {
    const grouped = buildGroupedWidgetRows(
      activeRoot.filter((t) => t.projectId === proj.id),
      hideCompleted,
      false,
      baseRowCtx,
    );
    return {
      id: proj.id,
      name: proj.name,
      color: proj.color ?? '',
      pendingCount: grouped.pendingCount,
      rows: grouped.rows,
    };
  });
}

function resolveDefaultWidgetMode(viewMode: string | undefined): WidgetModeKey {
  if (viewMode === 'unplanned' || viewMode === 'overdue' || viewMode === 'project') {
    return viewMode;
  }
  return 'timeline';
}

function resolveTargetProjectSummary(
  projectBuckets: WidgetProjectBucket[],
  preferredProjectId?: string,
) {
  const bucket = projectBuckets.find((p) => p.id === preferredProjectId) ?? projectBuckets[0];
  return {
    id: bucket?.id ?? '',
    title: bucket?.name ?? STRINGS.projects.title,
    rows: bucket?.rows ?? [],
    pendingCount: bucket?.pendingCount ?? 0,
  };
}

function buildWidgetHeaderSubtitle(nowDate: Date, locale: 'vi' | 'en', intlLocale: string): string {
  const solarLabel = nowDate.toLocaleDateString(intlLocale, {
    weekday: 'short',
    day: 'numeric',
    month: 'numeric',
  });
  const lunarLabel = formatLunarDayBadge(nowDate, { locale, shouldAlwaysIncludeMonth: true });
  return `${solarLabel} · ${lunarLabel} (${STRINGS.today.lunarSuffix})`;
}

export function buildWidgetSnapshotJson(
  tasks: Task[],
  projects: Project[],
  rawConfig?: WidgetConfig,
): string {
  const config = rawConfig ?? DEFAULT_WIDGET_CONFIG;
  const { locale, intlLocale } = useMobileLocaleStore.getState();
  const { showLunarCalendar, groupByTimeBlock } = useTasksStore.getState();
  const projectMap = new Map(projects.map((p) => [p.id, p]));
  const subtaskCounts = buildSubtaskCountMap(tasks);
  const now = Date.now();
  const todayStart = startOfDay(now);
  const activeRoot = tasks.filter((t) => !t.cancelled && !t.parentId);
  const activeProjects = projects.filter((p) => p.status !== 'archived');

  const baseRowCtx = {
    projectMap,
    subtaskCounts,
    now,
    intlLocale,
    shouldIncludeDateInMeta: true,
  };

  const { weeks, days, todayKey } = buildTimelineWeeksAndDays({
    allTasks: tasks,
    activeRoot,
    todayStart,
    locale,
    intlLocale,
    hideCompleted: config.hideCompleted,
    shouldGroupByTimeBlock: groupByTimeBlock,
    rowCtx: baseRowCtx,
  });

  const todayDay = days[todayKey];
  const todayRows = todayDay?.rows ?? [];
  const todayPendingCount = todayDay?.pendingCount ?? 0;

  const unplannedGrouped = buildGroupedWidgetRows(
    activeRoot.filter((t) => !t.dueDate && !t.scheduledDate),
    config.hideCompleted,
    false,
    { ...baseRowCtx, shouldIncludeDateInMeta: false },
  );
  const overdueGrouped = buildGroupedWidgetRows(
    activeRoot.filter((t) => isTaskOverdue(t, now)),
    true,
    false,
    baseRowCtx,
  );
  const projectBuckets = buildProjectBuckets(
    activeProjects,
    activeRoot,
    config.hideCompleted,
    baseRowCtx,
  );
  const targetProj = resolveTargetProjectSummary(projectBuckets, config.viewProjectId);

  const modes: Record<WidgetModeKey, { title: string; rows: WidgetRowPayload[] }> = {
    timeline: { title: STRINGS.calendar.title, rows: todayRows },
    unplanned: { title: STRINGS.inbox.title, rows: unplannedGrouped.rows },
    overdue: { title: STRINGS.widgets.modeOverdue, rows: overdueGrouped.rows },
    project: { title: targetProj.title, rows: targetProj.rows },
  };

  const defaultMode = resolveDefaultWidgetMode(config.viewMode);

  return JSON.stringify({
    headerTitle: modes[defaultMode].title,
    headerSubtitle: buildWidgetHeaderSubtitle(new Date(now), locale, intlLocale),
    locale,
    snapshotDateKey: todayKey,
    theme: config.theme === 'light' ? 'light' : 'dark',
    hideCompleted: config.hideCompleted,
    showLunar: showLunarCalendar,
    defaultMode,
    projectId: targetProj.id,
    labels: {
      today: STRINGS.today.title,
      calendar: STRINGS.calendar.title,
      inbox: STRINGS.inbox.title,
      overdue: STRINGS.widgets.modeOverdue,
      project: targetProj.title,
      quickAddPrompt: STRINGS.widgets.quickAddInputPrompt,
      emptyTitle: STRINGS.widgets.widgetEmptyTitle,
      addNow: STRINGS.widgets.widgetAddAction,
    },
    counts: {
      today: todayPendingCount,
      timeline: todayPendingCount,
      unplanned: unplannedGrouped.pendingCount,
      overdue: overdueGrouped.pendingCount,
      project: targetProj.pendingCount,
    },
    projects: projectBuckets,
    weeks,
    days,
    modes,
    tasks: modes[defaultMode].rows,
  });
}
