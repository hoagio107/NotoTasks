import lunarPkg from 'lunar-javascript';
import type { Lunar as LunarType } from 'lunar-javascript';
import type { RepeatConfig } from '../types';
import { addDays, MS_PER_DAY, startOfDay } from './dateUtils';
import { getWeekdayOrdinal, isWeekendDate } from './solarRepeatUtils';

const { Lunar, LunarMonth, LunarYear } = lunarPkg;

function matchesMonthDayPosition(
  lDay: number,
  weekDay: number,
  daysInMonth: number,
  position: number,
  targetDay: number,
): boolean {
  if (weekDay !== targetDay) return false;
  if (position === -1) return lDay > daysInMonth - 7;
  const minDay = (position - 1) * 7 + 1;
  const maxDay = position * 7;
  return lDay >= minDay && lDay <= maxDay;
}

/**
 * Counts exact sequential lunar months elapsed from startLunar to targetLunar,
 * accurately accounting for 13-month leap years (negative month numbers in lunar-javascript).
 */
function countLunarMonthsElapsed(startLunar: LunarType, targetLunar: LunarType): number {
  const startYear = startLunar.getYear();
  const targetYear = targetLunar.getYear();
  if (targetYear < startYear) return -1;

  const findMonthIndexInYear = (year: number, rawMonth: number): { index: number; total: number } => {
    const months = LunarYear.fromYear(year).getMonthsInYear();
    const index = months.findIndex((m) => m.getMonth() === rawMonth);
    return { index: index === -1 ? Math.abs(rawMonth) - 1 : index, total: months.length };
  };

  const startPos = findMonthIndexInYear(startYear, startLunar.getMonth());
  const targetPos = findMonthIndexInYear(targetYear, targetLunar.getMonth());

  if (startYear === targetYear) {
    return targetPos.index - startPos.index;
  }

  let steps = startPos.total - startPos.index;
  for (let y = startYear + 1; y < targetYear; y += 1) {
    steps += LunarYear.fromYear(y).getMonthsInYear().length;
  }
  steps += targetPos.index;
  return steps;
}

function matchesLunarMonth(
  lunar: LunarType,
  daysInMonth: number,
  config: RepeatConfig,
  startLunar: LunarType,
): boolean {
  const monthSteps = countLunarMonthsElapsed(startLunar, lunar);
  if (monthSteps < 0 || monthSteps % Math.max(1, config.repeatInterval) !== 0) return false;

  if (config.monthRepeatMode === 'on_the' && config.monthOnTheRows?.length) {
    return config.monthOnTheRows.some((row) =>
      matchesMonthDayPosition(lunar.getDay(), lunar.getWeek(), daysInMonth, row.position, row.day),
    );
  }

  const days = config.selectedMonthDays?.length ? config.selectedMonthDays : [startLunar.getDay()];
  return days.some(
    (d) =>
      d === lunar.getDay() ||
      (d > daysInMonth && lunar.getDay() === daysInMonth && config.missingDayStrategy === 'notify'),
  );
}

function matchesAnnualLunarMonthTarget(
  lunar: LunarType,
  targetAbsMonth: number,
  wasAnchoredOnLeapMonth: boolean,
  missingDayStrategy: RepeatConfig['missingDayStrategy'],
): boolean {
  const rawMonth = lunar.getMonth();
  const isCandidateLeap = rawMonth < 0;
  if (Math.abs(rawMonth) !== targetAbsMonth) return false;

  if (!wasAnchoredOnLeapMonth) {
    // Normal annual lunar dates (e.g. Tết 1/1, Rằm tháng 6) fire ONLY in the regular month, never twice in leap years.
    return !isCandidateLeap;
  }

  const yearLeapMonth = LunarYear.fromYear(lunar.getYear()).getLeapMonth();
  if (yearLeapMonth === targetAbsMonth) {
    return isCandidateLeap;
  }
  return missingDayStrategy !== 'skip' && !isCandidateLeap;
}

function matchesLunarYear(
  lunar: LunarType,
  daysInMonth: number,
  config: RepeatConfig,
  startLunar: LunarType,
): boolean {
  const yearDiff = lunar.getYear() - startLunar.getYear();
  if (yearDiff < 0 || yearDiff % Math.max(1, config.repeatInterval) !== 0) return false;

  const hasCustomRows = Boolean(
    (config.yearRepeatMode === 'on_the' && config.yearOnTheRows?.length) ||
      config.yearEachRows?.length,
  );
  const wasStartLeap = !hasCustomRows && startLunar.getMonth() < 0;

  if (config.yearRepeatMode === 'on_the' && config.yearOnTheRows?.length) {
    return config.yearOnTheRows.some(
      (row) =>
        matchesAnnualLunarMonthTarget(lunar, row.month, false, config.missingDayStrategy) &&
        matchesMonthDayPosition(lunar.getDay(), lunar.getWeek(), daysInMonth, row.position, row.day),
    );
  }

  const rows = config.yearEachRows?.length
    ? config.yearEachRows
    : [{ id: '1', month: Math.abs(startLunar.getMonth()), days: [startLunar.getDay()] }];

  return rows.some(
    (row) =>
      matchesAnnualLunarMonthTarget(lunar, row.month, wasStartLeap, config.missingDayStrategy) &&
      row.days.some(
        (d) =>
          d === lunar.getDay() ||
          (d > daysInMonth &&
            lunar.getDay() === daysInMonth &&
            config.missingDayStrategy === 'notify'),
      ),
  );
}

function matchesLunarDayOrWeek(testDate: Date, config: RepeatConfig, startDate: Date): boolean {
  if (config.repeatUnit === 'Week') {
    const startWeekTime = startOfDay(startDate) - startDate.getDay() * MS_PER_DAY;
    const testWeekTime = startOfDay(testDate) - testDate.getDay() * MS_PER_DAY;
    const diffWeeks = Math.round((testWeekTime - startWeekTime) / (MS_PER_DAY * 7));
    if (diffWeeks < 0 || diffWeeks % Math.max(1, config.repeatInterval) !== 0) return false;
    const days = config.selectedWeekDays?.length ? config.selectedWeekDays : [startDate.getDay()];
    return days.includes(testDate.getDay());
  }

  const diffDays = Math.round((startOfDay(testDate) - startOfDay(startDate)) / MS_PER_DAY);
  if (diffDays < 0) return false;
  if (config.skipWeekends) {
    const startOrd = getWeekdayOrdinal(startDate, true) ?? 0;
    const testOrd = getWeekdayOrdinal(testDate, false);
    if (testOrd === null) return false;
    return (
      testOrd - startOrd >= 0 && (testOrd - startOrd) % Math.max(1, config.repeatInterval) === 0
    );
  }
  return diffDays % Math.max(1, config.repeatInterval) === 0;
}

export function lunarMatchesConfig(
  testDate: Date,
  config: RepeatConfig,
  startDate: Date,
  startLunar: LunarType,
): boolean {
  if (startOfDay(testDate) < startOfDay(startDate)) return false;
  if (config.skipWeekends && isWeekendDate(testDate)) return false;

  if (config.repeatUnit === 'Day' || config.repeatUnit === 'Week') {
    return matchesLunarDayOrWeek(testDate, config, startDate);
  }

  const lunar = Lunar.fromDate(testDate);
  const monthObj = LunarMonth.fromYm(lunar.getYear(), lunar.getMonth());
  const daysInMonth = monthObj ? monthObj.getDayCount() : 30;

  if (config.repeatUnit === 'Month') return matchesLunarMonth(lunar, daysInMonth, config, startLunar);
  if (config.repeatUnit === 'Year') return matchesLunarYear(lunar, daysInMonth, config, startLunar);
  return false;
}

function getFirstSolarMidnightOfLunarYear(lunarYear: number): number {
  const solar = Lunar.fromYmd(lunarYear, 1, 1).getSolar();
  return new Date(solar.getYear(), solar.getMonth() - 1, solar.getDay(), 0, 0, 0, 0).getTime();
}

function computeMultiYearLunarJump(
  candidateDate: Date,
  cursorMs: number,
  config: RepeatConfig,
  startYear: number,
): { nextCursorMs: number; jumpedDays: number } | null {
  if (config.repeatUnit !== 'Year' || config.repeatInterval <= 1) return null;
  const lunar = Lunar.fromDate(candidateDate);
  const interval = Math.max(1, config.repeatInterval);
  const remainder = (((lunar.getYear() - startYear) % interval) + interval) % interval;
  if (remainder === 0) return null;

  const targetStartMs = getFirstSolarMidnightOfLunarYear(lunar.getYear() + (interval - remainder));
  if (targetStartMs <= cursorMs) return null;

  return {
    nextCursorMs: targetStartMs,
    jumpedDays: Math.max(1, Math.round((targetStartMs - cursorMs) / MS_PER_DAY)),
  };
}

export function findNextLunarOccurrence(
  searchAfterMs: number,
  config: RepeatConfig,
  startD: Date,
  isInclusive = false,
): number | null {
  let cursorMs = isInclusive ? startOfDay(searchAfterMs) : addDays(startOfDay(searchAfterMs), 1);
  if (cursorMs < startOfDay(startD)) {
    cursorMs = startOfDay(startD);
  }

  const startLunarRef = Lunar.fromDate(startD);
  const endD =
    config.endMode === 'date' && config.endDate ? startOfDay(config.endDate) : Infinity;
  const maxSearchDays = 365 * 12;
  let daysSearched = 0;

  while (daysSearched < maxSearchDays) {
    if (cursorMs > endD) return null;
    const candidateDate = new Date(cursorMs);
    if (lunarMatchesConfig(candidateDate, config, startD, startLunarRef)) {
      return cursorMs;
    }

    const multiYearJump = computeMultiYearLunarJump(
      candidateDate,
      cursorMs,
      config,
      startLunarRef.getYear(),
    );
    if (multiYearJump) {
      cursorMs = multiYearJump.nextCursorMs;
      daysSearched += multiYearJump.jumpedDays;
      continue;
    }

    cursorMs = addDays(cursorMs, 1);
    daysSearched += 1;
  }
  return null;
}

export function getLunarOccurrencesBetween(
  config: RepeatConfig,
  fromTimestamp: number,
  toTimestamp: number,
  startD: Date,
): number[] {
  const results: number[] = [];
  let cursorMs = Math.max(startOfDay(fromTimestamp), startOfDay(startD));
  const configEndMs =
    config.endMode === 'date' && config.endDate ? startOfDay(config.endDate) : Infinity;
  const endMs = Math.min(startOfDay(toTimestamp), configEndMs);
  const startLunarRef = Lunar.fromDate(startD);
  let daysSearched = 0;

  while (cursorMs <= endMs && daysSearched < 365 * 5) {
    if (lunarMatchesConfig(new Date(cursorMs), config, startD, startLunarRef)) {
      results.push(cursorMs);
    }
    cursorMs = addDays(cursorMs, 1);
    daysSearched += 1;
  }
  return results;
}
