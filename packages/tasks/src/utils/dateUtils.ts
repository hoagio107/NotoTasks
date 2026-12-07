import lunarPkg from 'lunar-javascript';
import { SHARED_DOMAIN_LABELS } from '@notoplus/core';
import type { AppLocale } from '@notoplus/core';
import type { Reminder, Task } from '../types';

const { Lunar } = lunarPkg;

export const MS_PER_MINUTE = 60_000;
export const MS_PER_HOUR = 3_600_000;
export const MS_PER_DAY = 86_400_000;
export const DEFAULT_REMINDER_MORNING_MINUTES = 540; // 09:00 AM

/**
 * Returns a Date normalized to local midnight (00:00:00.000).
 */
export function startOfDayDate(input: number | Date): Date {
  const d = new Date(input);
  d.setHours(0, 0, 0, 0);
  return d;
}

/**
 * Returns a local-midnight timestamp in milliseconds.
 */
export function startOfDay(input: number | Date): number {
  return startOfDayDate(input).getTime();
}

/**
 * Returns the final millisecond (23:59:59.999) of the local calendar day (DST-safe).
 */
export function endOfDay(input: number | Date): number {
  const d = new Date(input);
  d.setHours(23, 59, 59, 999);
  return d.getTime();
}

/**
 * Adds a whole number of calendar days preserving local clock time.
 */
export function addDays(timestamp: number, days: number): number {
  const d = new Date(timestamp);
  d.setDate(d.getDate() + days);
  return d.getTime();
}

export function isSameLocalDay(a: number | Date, b: number | Date): boolean {
  const da = new Date(a);
  const db = new Date(b);
  return (
    da.getFullYear() === db.getFullYear() &&
    da.getMonth() === db.getMonth() &&
    da.getDate() === db.getDate()
  );
}

/**
 * Formats YYYY-MM-DD in local timezone (never shifts via UTC toISOString).
 */
export function toLocalDateKey(input: number | Date): string {
  const d = new Date(input);
  const year = d.getFullYear();
  const month = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

export function hasExplicitTime(timestamp?: number): boolean {
  if (timestamp === undefined) return false;
  const d = new Date(timestamp);
  return d.getHours() !== 0 || d.getMinutes() !== 0;
}

export function formatLocalTime(timestamp: number, locale?: AppLocale): string {
  const intlLocale = locale ? (locale === 'en' ? 'en-US' : 'vi-VN') : undefined;
  return new Date(timestamp).toLocaleTimeString(intlLocale, {
    hour: '2-digit',
    minute: '2-digit',
  });
}

/**
 * Formats a Lunar date badge without ever displaying negative month numbers (`1/-6` -> `1/6N` or `1/6L`).
 */
export function formatLunarDayBadge(
  input: number | Date,
  options?: { locale?: AppLocale; shouldAlwaysIncludeMonth?: boolean },
): string {
  const lunar = Lunar.fromDate(new Date(input));
  const rawMonth = lunar.getMonth();
  const isLeap = rawMonth < 0;
  const absMonth = Math.abs(rawMonth);
  const day = lunar.getDay();
  const locale = options?.locale ?? 'vi';
  const suffix = isLeap ? SHARED_DOMAIN_LABELS[locale].lunarLeapSuffix : '';

  if (options?.shouldAlwaysIncludeMonth || day === 1) {
    return `${day}/${absMonth}${suffix}`;
  }
  return `${day}`;
}

/**
 * Applies the local hour/minute/second of sourceTimeMs onto targetDayMidnightMs.
 */
export function preserveTimeOfDay(targetDayMidnightMs: number, sourceTimeMs: number): number {
  const src = new Date(sourceTimeMs);
  const dst = new Date(targetDayMidnightMs);
  dst.setHours(src.getHours(), src.getMinutes(), src.getSeconds(), src.getMilliseconds());
  return dst.getTime();
}

/**
 * Resolves a signed relative offset (in minutes from baseDate) to an absolute timestamp.
 */
export function computeReminderTimestamp(
  baseDate: number | undefined,
  signedOffsetMinutes: number,
  hasTimeOverride?: boolean,
): number {
  if (!baseDate) return 0;
  const hasClockTime = hasTimeOverride ?? hasExplicitTime(baseDate);
  const anchorMs = hasClockTime ? baseDate : startOfDay(baseDate);
  return anchorMs + signedOffsetMinutes * MS_PER_MINUTE;
}

/**
 * Computes signed offsetMinutes for custom Day/Week early reminders at a specific clock time (HH:mm).
 */
export function computeDayClockReminderOffset(
  baseDate: number | undefined,
  daysBefore: number,
  clockHours: number,
  clockMinutes: number,
): number {
  const targetClockMins = clockHours * 60 + clockMinutes;
  if (!baseDate || !hasExplicitTime(baseDate)) {
    return -daysBefore * 1440 + targetClockMins;
  }
  const d = new Date(baseDate);
  const baseClockMins = d.getHours() * 60 + d.getMinutes();
  return -daysBefore * 1440 + (targetClockMins - baseClockMins);
}

/**
 * Migrates legacy positive-before offsets created by older mobile builds into signed Desktop offsets.
 */
export function normalizeSignedReminderOffset(
  rem: Reminder,
  baseDate: number | undefined,
): number {
  const rawOffset = rem.offsetMinutes ?? 0;
  if (rawOffset <= 0 || !baseDate) return rawOffset;

  const legacyTrigger = baseDate - rawOffset * MS_PER_MINUTE;
  if (rem.time > 0 && Math.abs(rem.time - legacyTrigger) < MS_PER_MINUTE) {
    return -rawOffset;
  }
  return rawOffset;
}

/**
 * Recomputes trigger timestamps on relative reminders whenever task due/scheduled date changes.
 */
export function resolveTaskReminders(
  reminders: Reminder[] | undefined,
  baseDueDate: number | undefined,
  hasTimeOverride?: boolean,
): Reminder[] | undefined {
  if (!reminders) return undefined;
  return reminders.map((rem) => {
    if (rem.reminderMode === 'relative') {
      const signedOffset = normalizeSignedReminderOffset(rem, baseDueDate);
      const nextTime = computeReminderTimestamp(baseDueDate, signedOffset, hasTimeOverride);
      const shouldResetStatus = nextTime !== rem.time;
      return {
        ...rem,
        offsetMinutes: signedOffset,
        time: nextTime,
        snoozedUntil: shouldResetStatus ? undefined : rem.snoozedUntil,
        status: shouldResetStatus ? undefined : rem.status,
      };
    }
    return rem;
  });
}

/**
 * Checks whether a single-day or multi-day task spans across [dayStartMs, dayEndMs].
 */
export function isTaskSpanningDate(task: Task, dayStartMs: number, dayEndMs: number): boolean {
  const rawStart = task.scheduledDate ?? task.dueDate;
  if (!rawStart) return false;
  const rawEnd = task.dueDate && task.dueDate > rawStart ? task.dueDate : rawStart;
  const spanStart = startOfDay(rawStart);
  const spanEnd = endOfDay(rawEnd);
  return spanStart <= dayEndMs && spanEnd >= dayStartMs;
}
