import type { RepeatConfig } from '../types';
import { addDays, MS_PER_DAY, startOfDay } from './dateUtils';

const EPOCH_MONDAY_UTC_MS = Date.UTC(1970, 0, 5);
const MAX_SOLAR_SEARCH_DAYS = 366 * 12;

export function isWeekendDate(date: Date): boolean {
  const day = date.getDay();
  return day === 0 || day === 6;
}

export function getWeekdayOrdinal(date: Date, shouldClampWeekendForward: boolean): number | null {
  const utcMs = Date.UTC(date.getFullYear(), date.getMonth(), date.getDate());
  const totalDays = Math.floor((utcMs - EPOCH_MONDAY_UTC_MS) / MS_PER_DAY);
  const fullWeeks = Math.floor(totalDays / 7);
  const dayOffset = ((totalDays % 7) + 7) % 7;

  if (dayOffset >= 5) {
    return shouldClampWeekendForward ? fullWeeks * 5 + 5 : null;
  }
  return fullWeeks * 5 + dayOffset;
}

function getDaysInSolarMonth(year: number, monthZeroBased: number): number {
  return new Date(year, monthZeroBased + 1, 0).getDate();
}

function matchesClampedDayList(
  targetDays: number[],
  actualDay: number,
  daysInMonth: number,
  shouldClampMissing: boolean,
): boolean {
  return targetDays.some(
    (d) => d === actualDay || (shouldClampMissing && d > daysInMonth && actualDay === daysInMonth),
  );
}

function matchesSolarMonthEach(testDate: Date, config: RepeatConfig, startD: Date): boolean {
  const monthDiff =
    (testDate.getFullYear() - startD.getFullYear()) * 12 +
    (testDate.getMonth() - startD.getMonth());
  if (monthDiff < 0 || monthDiff % config.repeatInterval !== 0) return false;
  if (config.skipWeekends && isWeekendDate(testDate)) return false;

  const days = config.selectedMonthDays?.length ? config.selectedMonthDays : [startD.getDate()];
  const daysInMonth = getDaysInSolarMonth(testDate.getFullYear(), testDate.getMonth());
  return matchesClampedDayList(
    days,
    testDate.getDate(),
    daysInMonth,
    config.missingDayStrategy === 'notify',
  );
}

function matchesSolarYearEach(testDate: Date, config: RepeatConfig, startD: Date): boolean {
  const yearDiff = testDate.getFullYear() - startD.getFullYear();
  if (yearDiff < 0 || yearDiff % config.repeatInterval !== 0) return false;
  if (config.skipWeekends && isWeekendDate(testDate)) return false;

  const rows = config.yearEachRows?.length
    ? config.yearEachRows
    : [{ id: '1', month: startD.getMonth() + 1, days: [startD.getDate()] }];

  const currentMonth = testDate.getMonth() + 1;
  const daysInMonth = getDaysInSolarMonth(testDate.getFullYear(), testDate.getMonth());
  const shouldClamp = config.missingDayStrategy === 'notify';

  return rows.some(
    (row) =>
      row.month === currentMonth &&
      matchesClampedDayList(row.days, testDate.getDate(), daysInMonth, shouldClamp),
  );
}

export function shouldUseCustomSolarStepper(config: RepeatConfig): boolean {
  if (config.calendarType === 'lunar') return false;
  if (config.repeatUnit === 'Day' && config.skipWeekends) return true;
  if (
    config.repeatUnit === 'Month' &&
    config.monthRepeatMode !== 'on_the' &&
    (config.missingDayStrategy === 'notify' || Boolean(config.skipWeekends))
  ) {
    return true;
  }
  return (
    config.repeatUnit === 'Year' &&
    config.yearRepeatMode !== 'on_the' &&
    (Boolean(config.yearEachRows?.length) ||
      config.missingDayStrategy === 'notify' ||
      Boolean(config.skipWeekends))
  );
}

export function solarStepperMatchesDate(
  testDate: Date,
  config: RepeatConfig,
  startD: Date,
): boolean {
  if (startOfDay(testDate) < startOfDay(startD)) return false;

  if (config.repeatUnit === 'Day') {
    const startOrd = getWeekdayOrdinal(startD, true) ?? 0;
    const testOrd = getWeekdayOrdinal(testDate, false);
    if (testOrd === null) return false;
    const diff = testOrd - startOrd;
    return diff >= 0 && diff % Math.max(1, config.repeatInterval) === 0;
  }
  if (config.repeatUnit === 'Month') {
    return matchesSolarMonthEach(testDate, config, startD);
  }
  if (config.repeatUnit === 'Year') {
    return matchesSolarYearEach(testDate, config, startD);
  }
  return false;
}

export function findNextSolarCustomOccurrence(
  searchFromMs: number,
  config: RepeatConfig,
  startD: Date,
  isInclusive: boolean,
): number | null {
  let cursorMs = isInclusive ? startOfDay(searchFromMs) : addDays(startOfDay(searchFromMs), 1);
  if (cursorMs < startOfDay(startD)) {
    cursorMs = startOfDay(startD);
  }
  const endMs =
    config.endMode === 'date' && config.endDate ? startOfDay(config.endDate) : Infinity;

  for (let steps = 0; steps < MAX_SOLAR_SEARCH_DAYS; steps += 1) {
    if (cursorMs > endMs) return null;
    const candidate = new Date(cursorMs);
    if (solarStepperMatchesDate(candidate, config, startD)) {
      return cursorMs;
    }
    cursorMs = addDays(cursorMs, 1);
  }
  return null;
}

export function getSolarCustomOccurrencesBetween(
  config: RepeatConfig,
  fromTimestamp: number,
  toTimestamp: number,
  startD: Date,
): number[] {
  const results: number[] = [];
  let cursorMs = Math.max(startOfDay(fromTimestamp), startOfDay(startD));
  const rangeEndMs = startOfDay(toTimestamp);
  const configEndMs =
    config.endMode === 'date' && config.endDate ? startOfDay(config.endDate) : Infinity;
  const limitMs = Math.min(rangeEndMs, configEndMs);

  let steps = 0;
  while (cursorMs <= limitMs && steps < MAX_SOLAR_SEARCH_DAYS) {
    if (solarStepperMatchesDate(new Date(cursorMs), config, startD)) {
      results.push(cursorMs);
    }
    cursorMs = addDays(cursorMs, 1);
    steps += 1;
  }
  return results;
}

