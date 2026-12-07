import type { RepeatConfig, SortOption, Task } from '@notoplus/tasks';
import { hasExplicitTime } from '@notoplus/tasks';
import type { SemanticTone } from './theme';
import { STRINGS, useMobileLocaleStore } from '../i18n';

export type TimeBlockId = 'morning' | 'afternoon' | 'evening' | 'anytime';

export interface TimeBlockMeta {
  id: TimeBlockId;
  readonly title: string;
  readonly timeStr: string;
  tone: SemanticTone;
}

export interface TimeBlockGroup extends TimeBlockMeta {
  tasks: Task[];
}

export const TIME_BLOCK_ORDER: TimeBlockId[] = ['morning', 'afternoon', 'evening', 'anytime'];

export const TIME_BLOCKS: Record<TimeBlockId, TimeBlockMeta> = {
  morning: {
    id: 'morning',
    get title() { return STRINGS.timeBlocks.morning; },
    timeStr: '00:00 – 11:59',
    tone: 'warning',
  },
  afternoon: {
    id: 'afternoon',
    get title() { return STRINGS.timeBlocks.afternoon; },
    timeStr: '12:00 – 17:59',
    tone: 'info',
  },
  evening: {
    id: 'evening',
    get title() { return STRINGS.timeBlocks.evening; },
    timeStr: '18:00 – 23:59',
    tone: 'accent',
  },
  anytime: {
    id: 'anytime',
    get title() { return STRINGS.timeBlocks.anytime; },
    get timeStr() { return STRINGS.timeBlocks.noSpecificTime; },
    tone: 'success',
  },
};

export function getTimeBlockId(timestamp?: number, explicitHasTime?: boolean): TimeBlockId {
  if (!timestamp) return 'anytime';
  const hasClockTime = explicitHasTime ?? hasExplicitTime(timestamp);
  if (!hasClockTime) return 'anytime';
  const hour = new Date(timestamp).getHours();
  if (hour >= 0 && hour < 12) return 'morning';
  if (hour >= 12 && hour < 18) return 'afternoon';
  return 'evening';
}

export function groupTasksByTimeBlock(tasks: Task[]): TimeBlockGroup[] {
  const buckets: Record<TimeBlockId, Task[]> = {
    morning: [],
    afternoon: [],
    evening: [],
    anytime: [],
  };

  for (const task of tasks) {
    const ts = task.scheduledDate ?? task.dueDate;
    buckets[getTimeBlockId(ts, task.hasTime)].push(task);
  }

  return TIME_BLOCK_ORDER.filter((id) => buckets[id].length > 0).map((id) => ({
    id,
    title: TIME_BLOCKS[id].title,
    timeStr: TIME_BLOCKS[id].timeStr,
    tone: TIME_BLOCKS[id].tone,
    tasks: buckets[id],
  }));
}

export const PRIORITY_TONE_MAP: Record<NonNullable<Task['priority']>, SemanticTone> = {
  none: 'muted',
  low: 'success',
  medium: 'warning',
  high: 'destructive',
  urgent: 'destructive',
};

export const PRIORITY_OPTIONS: Array<{
  id: NonNullable<Task['priority']>;
  readonly label: string;
  tone: SemanticTone;
}> = [
  { id: 'none', get label() { return STRINGS.priorities.none; }, tone: 'muted' },
  { id: 'low', get label() { return STRINGS.priorities.low; }, tone: 'success' },
  { id: 'medium', get label() { return STRINGS.priorities.medium; }, tone: 'warning' },
  { id: 'high', get label() { return STRINGS.priorities.high; }, tone: 'destructive' },
  { id: 'urgent', get label() { return STRINGS.priorities.urgent; }, tone: 'destructive' },
];

export const KANBAN_PRIORITY_COLUMNS: Array<{
  id: NonNullable<Task['priority']>;
  readonly label: string;
  tone: SemanticTone;
}> = [
  { id: 'urgent', get label() { return STRINGS.priorities.urgent; }, tone: 'destructive' },
  { id: 'high', get label() { return STRINGS.priorities.high; }, tone: 'destructive' },
  { id: 'medium', get label() { return STRINGS.priorities.medium; }, tone: 'warning' },
  { id: 'low', get label() { return STRINGS.priorities.low; }, tone: 'success' },
  { id: 'none', get label() { return STRINGS.priorities.none; }, tone: 'muted' },
];

export const SORT_OPTION_ITEMS: Array<{ id: SortOption; readonly label: string }> = [
  { id: 'default', get label() { return STRINGS.toolbar.sortDefault; } },
  { id: 'time-asc', get label() { return STRINGS.toolbar.sortTimeAsc; } },
  { id: 'time-desc', get label() { return STRINGS.toolbar.sortTimeDesc; } },
  { id: 'priority-desc', get label() { return STRINGS.toolbar.sortPriorityDesc; } },
  { id: 'priority-asc', get label() { return STRINGS.toolbar.sortPriorityAsc; } },
  { id: 'name-asc', get label() { return STRINGS.toolbar.sortNameAsc; } },
  { id: 'name-desc', get label() { return STRINGS.toolbar.sortNameDesc; } },
];

export type ProjectIconOption =
  | 'folder'
  | 'briefcase'
  | 'rocket'
  | 'star'
  | 'home'
  | 'sparkles'
  | 'flag'
  | 'calendar';

export const PROJECT_ICON_OPTIONS: ReadonlyArray<ProjectIconOption> = [
  'folder',
  'briefcase',
  'rocket',
  'star',
  'home',
  'sparkles',
  'flag',
  'calendar',
];

export const TIMED_REMINDER_PRESETS: ReadonlyArray<{ readonly label: string; minutes: number }> = [
  { get label() { return STRINGS.reminders.atTime; }, minutes: 0 },
  { get label() { return STRINGS.reminders.fiveMins; }, minutes: -5 },
  { get label() { return STRINGS.reminders.tenMins; }, minutes: -10 },
  { get label() { return STRINGS.reminders.fifteenMins; }, minutes: -15 },
  { get label() { return STRINGS.reminders.thirtyMins; }, minutes: -30 },
  { get label() { return STRINGS.reminders.oneHour; }, minutes: -60 },
  { get label() { return STRINGS.reminders.twoHours; }, minutes: -120 },
  { get label() { return STRINGS.reminders.oneDay; }, minutes: -1440 },
  { get label() { return STRINGS.reminders.twoDays; }, minutes: -2880 },
  { get label() { return STRINGS.reminders.oneWeek; }, minutes: -10080 },
];

export const DATE_ONLY_REMINDER_PRESETS: ReadonlyArray<{ readonly label: string; minutes: number }> = [
  { get label() { return STRINGS.reminders.onDay9am; }, minutes: 540 },
  { get label() { return STRINGS.reminders.oneDay9am; }, minutes: -900 },
  { get label() { return STRINGS.reminders.twoDays9am; }, minutes: -2340 },
  { get label() { return STRINGS.reminders.threeDays9am; }, minutes: -3780 },
  { get label() { return STRINGS.reminders.oneWeek9am; }, minutes: -9540 },
];

export const REMINDER_PRESETS = TIMED_REMINDER_PRESETS;

export const QUICK_REMINDER_PRESETS: ReadonlyArray<{ readonly label: string; minutes: number }> = [
  { get label() { return STRINGS.reminders.atTime; }, minutes: 0 },
  { get label() { return STRINGS.reminders.fiveMins; }, minutes: -5 },
  { get label() { return STRINGS.reminders.fifteenMins; }, minutes: -15 },
  { get label() { return STRINGS.reminders.thirtyMins; }, minutes: -30 },
  { get label() { return STRINGS.reminders.oneDay; }, minutes: -1440 },
];

export const DURATION_PRESETS: Array<{ readonly label: string; minutes?: number }> = [
  { get label() { return STRINGS.duration.none; }, minutes: undefined },
  { get label() { return STRINGS.duration.min15; }, minutes: 15 },
  { get label() { return STRINGS.duration.min30; }, minutes: 30 },
  { get label() { return STRINGS.duration.min45; }, minutes: 45 },
  { get label() { return STRINGS.duration.hour1; }, minutes: 60 },
  { get label() { return STRINGS.duration.hour1Half; }, minutes: 90 },
  { get label() { return STRINGS.duration.hour2; }, minutes: 120 },
  { get label() { return STRINGS.duration.hour3; }, minutes: 180 },
  { get label() { return STRINGS.duration.hour4; }, minutes: 240 },
  { get label() { return STRINGS.duration.hour8; }, minutes: 480 },
];

export const QUICK_DURATION_PRESETS: Array<{ readonly label: string; minutes: number }> = [
  { get label() { return STRINGS.duration.none; }, minutes: 0 },
  { get label() { return STRINGS.duration.min15; }, minutes: 15 },
  { get label() { return STRINGS.duration.min30; }, minutes: 30 },
  { get label() { return STRINGS.duration.hour1; }, minutes: 60 },
  { get label() { return STRINGS.duration.hour2; }, minutes: 120 },
];

export const REPEAT_UNIT_OPTIONS: Array<{
  readonly label: string;
  value: RepeatConfig['repeatUnit'] | 'None';
}> = [
  { get label() { return STRINGS.repeat.none; }, value: 'None' },
  { get label() { return STRINGS.repeat.daily; }, value: 'Day' },
  { get label() { return STRINGS.repeat.weekly; }, value: 'Week' },
  { get label() { return STRINGS.repeat.monthly; }, value: 'Month' },
  { get label() { return STRINGS.repeat.yearly; }, value: 'Year' },
];

function formatYearlyRuleDetail(config: RepeatConfig): string {
  if (config.yearRepeatMode === 'on_the' && (config.yearOnTheRows?.length ?? 0) > 0) {
    const items = (config.yearOnTheRows ?? []).map((row) => {
      const pos = STRINGS.repeat.positions[String(row.position)] ?? String(row.position);
      const dow = STRINGS.calendar.weekdaysShort[row.day] ?? String(row.day);
      const mon = STRINGS.calendar.monthsShort[row.month - 1] ?? `T${row.month}`;
      return `${pos} ${dow} ${mon}`;
    });
    return ` (${items.join(', ')})`;
  }
  if ((config.yearEachRows?.length ?? 0) > 0) {
    const pairs: Array<{ month: number; day: number }> = [];
    for (const row of config.yearEachRows ?? []) {
      for (const day of row.days) {
        pairs.push({ month: row.month, day });
      }
    }
    pairs.sort((a, b) => a.month - b.month || a.day - b.day);
    if (pairs.length === 0) return '';
    const MAX_SHOWN = 6;
    const labels = pairs.slice(0, MAX_SHOWN).map((p) => `${p.day}/${p.month}`);
    const suffix = pairs.length > MAX_SHOWN ? ` +${pairs.length - MAX_SHOWN}` : '';
    return ` (${labels.join(', ')}${suffix})`;
  }
  return '';
}

function formatMonthlyRuleDetail(config: RepeatConfig): string {
  if (config.monthRepeatMode === 'on_the' && (config.monthOnTheRows?.length ?? 0) > 0) {
    const items = (config.monthOnTheRows ?? []).map((row) => {
      const pos = STRINGS.repeat.positions[String(row.position)] ?? String(row.position);
      const dow = STRINGS.calendar.weekdaysShort[row.day] ?? String(row.day);
      return `${pos} ${dow}`;
    });
    return ` (${items.join(', ')})`;
  }
  if ((config.selectedMonthDays?.length ?? 0) > 0) {
    const sorted = [...(config.selectedMonthDays ?? [])].sort((a, b) => a - b);
    return ` (${sorted.join(', ')})`;
  }
  return '';
}

function formatRepeatRuleDetail(config: RepeatConfig): string {
  if (config.repeatUnit === 'Week' && (config.selectedWeekDays?.length ?? 0) > 0) {
    const names = [...(config.selectedWeekDays ?? [])]
      .sort((a, b) => a - b)
      .map((d) => STRINGS.calendar.weekdaysShort[d] ?? String(d));
    return ` (${names.join(', ')})`;
  }
  if (config.repeatUnit === 'Month') return formatMonthlyRuleDetail(config);
  if (config.repeatUnit === 'Year') return formatYearlyRuleDetail(config);
  return '';
}

function formatRepeatEndSuffix(config: RepeatConfig): string {
  if (config.endMode === 'date' && config.endDate) {
    const intlLocale = useMobileLocaleStore.getState().intlLocale;
    return STRINGS.repeat.previewUntil(new Date(config.endDate).toLocaleDateString(intlLocale));
  }
  if (config.endMode === 'occurrences' && config.endOccurrences) {
    return STRINGS.repeat.previewCount(config.endOccurrences);
  }
  return '';
}

export function formatRepeatConfigSummary(config?: RepeatConfig): string {
  if (!config) return STRINGS.repeat.none;
  const unitName = STRINGS.repeat.unitLabel[config.repeatUnit] ?? config.repeatUnit;
  const isLunar = config.calendarType === 'lunar';
  const prefix = STRINGS.repeat.previewPrefix(config.repeatInterval, unitName, isLunar);
  return `${prefix}${formatRepeatRuleDetail(config)}${formatRepeatEndSuffix(config)}`;
}

export const SYNC_DEBOUNCE_MS = 3000;
export const SYNC_RESUME_COOLDOWN_MS = 60_000;
export const MIDNIGHT_ROLLOVER_BUFFER_MS = 1_000;
export const TASK_LONG_PRESS_DELAY_MS = 450;
export const SNOOZE_DEFAULT_MINUTES = 5;
export const GITHUB_ISSUES_URL = 'https://github.com/hoagio107/NotoPlus/issues';
