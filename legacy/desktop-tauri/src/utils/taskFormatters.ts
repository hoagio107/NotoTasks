/**
 * taskFormatters.ts
 *
 * Centralized formatting helpers for task-related display.
 * Eliminates repeated inline helpers across TaskDetailPanel,
 * WidgetTaskDetailPanel, TaskAddPropertiesBar, TaskRepeatPopover, etc.
 */

import type { RepeatConfig } from '@notoplus/tasks';

// ─── Date format setting ──────────────────────────────────────────────────────

/** Read the user preferred date format from localStorage. */
export function getDateFormatSetting(): 'DD/MM/YYYY' | 'MM/DD/YYYY' {
  const stored = localStorage.getItem('localnote-date-format');
  return stored === 'DD/MM/YYYY' ? 'DD/MM/YYYY' : 'MM/DD/YYYY';
}

// ─── Core helpers ─────────────────────────────────────────────────────────────

/**
 * Format a timestamp as a short date string, respecting the user date-format setting.
 * e.g. "03/08/2026" or "08/03/2026"
 */
export function formatDateStr(ts: number, fmt?: 'DD/MM/YYYY' | 'MM/DD/YYYY'): string {
  const f = fmt ?? getDateFormatSetting();
  const d = new Date(ts);
  const mm = (d.getMonth() + 1).toString().padStart(2, '0');
  const dd = d.getDate().toString().padStart(2, '0');
  const yyyy = d.getFullYear();
  return f === 'DD/MM/YYYY' ? `${dd}/${mm}/${yyyy}` : `${mm}/${dd}/${yyyy}`;
}

/**
 * Format a timestamp as a readable date string.
 * e.g. "Aug 3, 2026"
 */
export function formatDateReadable(ts: number): string {
  const d = new Date(ts);
  return d.toLocaleDateString([], { month: 'short', day: 'numeric', year: 'numeric' });
}

/**
 * Format a timestamp showing time + short date.
 * Returns null if ts is falsy.
 * e.g. "09:00 AM - Aug 3, 2026" | "Aug 3, 2026" (if midnight)
 */
export function formatTaskDateTime(ts?: number): string | null {
  if (!ts) return null;
  const d = new Date(ts);
  const dateStr = d.toLocaleDateString([], { month: 'short', day: 'numeric', year: 'numeric' });
  if (d.getHours() === 0 && d.getMinutes() === 0) return dateStr;
  const timeStr = d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  return `${timeStr} - ${dateStr}`;
}

/**
 * Format a date range for display in task detail panels.
 * e.g. "09:00 AM - Aug 3" to "Aug 5, 2026"
 */
export function formatTaskDateRange(scheduledDate?: number, dueDate?: number): string {
  const start = formatTaskDateTime(scheduledDate);
  const end = dueDate && dueDate !== scheduledDate ? formatTaskDateTime(dueDate) : null;
  if (start && end) return `${start} → ${end}`;
  return start || end || 'No Date';
}

/**
 * Format a start-end timestamp pair as compact date string.
 * Used in property bars (TaskAddPropertiesBar, WidgetTaskAddPropertiesBar).
 * e.g. "03/08/2026 ➔ 05/08/2026"
 */
export function formatDateTimeRange(start?: number, end?: number, fmt?: 'DD/MM/YYYY' | 'MM/DD/YYYY'): string {
  if (!start) return '';
  const startStr = formatDateStr(start, fmt);
  if (end && end !== start) return `${startStr} ➔ ${formatDateStr(end, fmt)}`;
  return startStr;
}

/**
 * Format a time timestamp.
 * e.g. "09:00 AM"
 */
export function formatTime(ts: number): string {
  const d = new Date(ts);
  return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
}

/**
 * Format a duration in minutes to a human-readable string.
 * e.g. 90 -> "1h30m" | 60 -> "1h" | 45 -> "45m"
 */
export function formatDuration(mins: number): string {
  if (mins < 60) return `${mins}m`;
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  return m === 0 ? `${h}h` : `${h}h${m}m`;
}

// ─── Repeat ───────────────────────────────────────────────────────────────────

/**
 * Generate a short human-readable label for a repeat config.
 * e.g. "Every Day" | "Every 2 Weeks"
 */
export function formatRepeatText(config?: RepeatConfig | null): string {
  if (!config) return '';
  const { repeatInterval, repeatUnit } = config;
  return `Every ${repeatInterval > 1 ? repeatInterval + ' ' : ''}${repeatUnit}s`;
}
