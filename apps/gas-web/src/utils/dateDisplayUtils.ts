import { Lunar } from 'lunar-javascript';
import {
  addDays,
  collectTaskDateKeysInRange,
  startOfDay,
  toLocalDateKey,
  type Task,
} from '@notoplus/tasks';

const WEEKDAY_SHORT_VI = ['CN', 'T2', 'T3', 'T4', 'T5', 'T6', 'T7'] as const;

export interface WeekStripDay {
  dateKey: string;
  timestampMs: number;
  weekdayLabel: string;
  solarDay: number;
  lunarLabel: string;
  isToday: boolean;
  isSelected: boolean;
  hasTasks: boolean;
}

export function formatLunarDayShort(timestampMs: number): string {
  const lunar = Lunar.fromDate(new Date(timestampMs));
  const day = lunar.getDay();
  const month = Math.abs(lunar.getMonth());
  return day === 1 ? `${day}/${month}` : String(day);
}

export function getMondayOfWeek(timestampMs: number): number {
  const dayStart = new Date(startOfDay(timestampMs));
  const jsDay = dayStart.getDay();
  const offsetToMonday = jsDay === 0 ? -6 : 1 - jsDay;
  return addDays(dayStart.getTime(), offsetToMonday);
}

export function buildWeekStripDays(
  weekAnchorMs: number,
  selectedDayMs: number,
  tasks: Task[],
): WeekStripDay[] {
  const mondayMs = getMondayOfWeek(weekAnchorMs);
  const sundayEndMs = addDays(mondayMs, 7) - 1;
  const daysWithTasks = collectTaskDateKeysInRange(tasks, mondayMs, sundayEndMs);

  const todayKey = toLocalDateKey(Date.now());
  const selectedKey = toLocalDateKey(selectedDayMs);

  const days: WeekStripDay[] = [];
  for (let i = 0; i < 7; i += 1) {
    const ts = addDays(mondayMs, i);
    const d = new Date(ts);
    const key = toLocalDateKey(ts);
    days.push({
      dateKey: key,
      timestampMs: ts,
      weekdayLabel: WEEKDAY_SHORT_VI[d.getDay()],
      solarDay: d.getDate(),
      lunarLabel: formatLunarDayShort(ts),
      isToday: key === todayKey,
      isSelected: key === selectedKey,
      hasTasks: daysWithTasks.has(key),
    });
  }
  return days;
}

export function formatTimeHHmm(timestampMs: number): string {
  const d = new Date(timestampMs);
  const hh = String(d.getHours()).padStart(2, '0');
  const mm = String(d.getMinutes()).padStart(2, '0');
  return `${hh}:${mm}`;
}

export function formatShortDateVi(timestampMs: number): string {
  const d = new Date(timestampMs);
  const todayMs = startOfDay(Date.now());
  const targetMs = startOfDay(timestampMs);
  if (targetMs === todayMs) return 'Hôm nay';
  if (targetMs === addDays(todayMs, 1)) return 'Ngày mai';
  if (targetMs === addDays(todayMs, -1)) return 'Hôm qua';
  return `${String(d.getDate()).padStart(2, '0')}/${String(d.getMonth() + 1).padStart(2, '0')}`;
}

export function toDateInputValue(timestampMs?: number): string {
  if (!timestampMs) return '';
  const d = new Date(timestampMs);
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

export function toTimeInputValue(timestampMs?: number): string {
  if (!timestampMs) return '';
  return formatTimeHHmm(timestampMs);
}

export function combineDateAndTimeInputs(dateStr: string, timeStr: string): {
  timestampMs?: number;
  hasTime: boolean;
} {
  if (!dateStr) return { timestampMs: undefined, hasTime: false };
  const [y, m, d] = dateStr.split('-').map(Number);
  if (!y || !m || !d) return { timestampMs: undefined, hasTime: false };

  if (timeStr && timeStr.includes(':')) {
    const [hh, mm] = timeStr.split(':').map(Number);
    return {
      timestampMs: new Date(y, m - 1, d, hh || 0, mm || 0, 0, 0).getTime(),
      hasTime: true,
    };
  }
  return {
    timestampMs: new Date(y, m - 1, d, 0, 0, 0, 0).getTime(),
    hasTime: false,
  };
}
