import * as rruleNamespace from 'rrule';
import type { RRule as RRuleType, RRuleSet as RRuleSetType, Weekday, Options } from 'rrule';
import type { RepeatConfig } from '../types';
import { startOfDay, startOfDayDate } from './dateUtils';
import {
  lunarMatchesConfig,
  findNextLunarOccurrence,
  getLunarOccurrencesBetween,
} from './lunarRepeatUtils';
import {
  findNextSolarCustomOccurrence,
  getSolarCustomOccurrencesBetween,
  shouldUseCustomSolarStepper,
} from './solarRepeatUtils';

const defaultExport =
  'default' in rruleNamespace
    ? (rruleNamespace as Record<string, unknown>).default
    : undefined;

const resolvedRRuleModule = (
  defaultExport && typeof defaultExport === 'object' && 'RRule' in defaultExport
    ? defaultExport
    : rruleNamespace
) as typeof rruleNamespace;
const { RRule, RRuleSet } = resolvedRRuleModule;

const JS_WEEKDAY_TO_RRULE: Weekday[] = [
  RRule.SU,
  RRule.MO,
  RRule.TU,
  RRule.WE,
  RRule.TH,
  RRule.FR,
  RRule.SA,
];

const UNIT_TO_FREQ: Record<string, number> = {
  Day: RRule.DAILY,
  Week: RRule.WEEKLY,
  Month: RRule.MONTHLY,
  Year: RRule.YEARLY,
};

const MAX_EXDATE_SKIPS = 366;

function toUtcNoon(date: Date): Date {
  return new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate(), 12, 0, 0));
}

function buildExcludedSet(config: RepeatConfig): Set<number> {
  return new Set((config.excludedDates ?? []).map((ts) => startOfDay(ts)));
}

function applyWeekOrDayOptions(
  options: Partial<Options>,
  config: RepeatConfig,
  dtstart: Date,
): void {
  if (config.repeatUnit === 'Week') {
    if (config.skipWeekends) {
      options.byweekday = [RRule.MO, RRule.TU, RRule.WE, RRule.TH, RRule.FR];
    } else if (config.selectedWeekDays && config.selectedWeekDays.length > 0) {
      options.byweekday = config.selectedWeekDays.map((d) => JS_WEEKDAY_TO_RRULE[d]);
    } else {
      options.byweekday = [JS_WEEKDAY_TO_RRULE[dtstart.getDay()]];
    }
  }
}

function applyMonthOptions(options: Partial<Options>, config: RepeatConfig, dtstart: Date): void {
  if (config.monthRepeatMode === 'on_the' && config.monthOnTheRows && config.monthOnTheRows.length > 0) {
    options.byweekday = config.monthOnTheRows.map((row) =>
      JS_WEEKDAY_TO_RRULE[row.day].nth(row.position === -1 ? -1 : row.position),
    );
    return;
  }
  options.bymonthday =
    config.selectedMonthDays && config.selectedMonthDays.length > 0
      ? config.selectedMonthDays
      : [dtstart.getDate()];
}

function combineRules(rules: RRuleType[]): RRuleType | RRuleSetType {
  if (rules.length === 1) return rules[0];
  const set = new RRuleSet();
  rules.forEach((rule) => set.rrule(rule));
  return set;
}

function buildYearlyRuleSet(
  baseOptions: Partial<Options>,
  config: RepeatConfig,
  dtstart: Date,
): RRuleType | RRuleSetType {
  if (config.yearRepeatMode === 'on_the' && config.yearOnTheRows?.length) {
    const rules = config.yearOnTheRows.map(
      (row) =>
        new RRule({
          ...baseOptions,
          bymonth: [row.month],
          byweekday: [JS_WEEKDAY_TO_RRULE[row.day].nth(row.position === -1 ? -1 : row.position)],
        }),
    );
    return combineRules(rules);
  }

  const rows = config.yearEachRows?.length
    ? config.yearEachRows
    : [{ id: '1', month: dtstart.getMonth() + 1, days: [dtstart.getDate()] }];

  return combineRules(
    rows.map((row) => new RRule({ ...baseOptions, bymonth: [row.month], bymonthday: row.days })),
  );
}

/**
 * Converts a RepeatConfig (solar calendar) to an RRule or RRuleSet instance.
 */
export function buildRRule(config: RepeatConfig, dtstart: Date): RRuleType | RRuleSetType | null {
  if (config.calendarType === 'lunar') return null;

  const freq = UNIT_TO_FREQ[config.repeatUnit];
  if (freq === undefined) return null;

  const options: Partial<Options> = {
    freq,
    interval: Math.max(1, config.repeatInterval),
    dtstart: toUtcNoon(dtstart),
  };

  if (config.endMode === 'date' && config.endDate) {
    const ed = startOfDayDate(config.endDate);
    options.until = new Date(Date.UTC(ed.getFullYear(), ed.getMonth(), ed.getDate(), 23, 59, 59));
  }

  try {
    if (config.repeatUnit === 'Year') {
      return buildYearlyRuleSet(options, config, dtstart);
    }
    applyWeekOrDayOptions(options, config, dtstart);
    if (config.repeatUnit === 'Month') {
      applyMonthOptions(options, config, dtstart);
    }
    return new RRule(options);
  } catch (err) {
    console.warn('Invalid repeat config passed to buildRRule', err);
    return null;
  }
}

function computeRawNextOccurrence(
  baseTimestamp: number,
  config: RepeatConfig,
  startD: Date,
  isInclusive: boolean,
): number | null {
  const searchDate = startOfDayDate(baseTimestamp);

  if (config.calendarType === 'lunar') {
    return findNextLunarOccurrence(searchDate.getTime(), config, startD, isInclusive);
  }
  if (shouldUseCustomSolarStepper(config)) {
    return findNextSolarCustomOccurrence(searchDate.getTime(), config, startD, isInclusive);
  }

  const rule = buildRRule(config, startD);
  if (!rule) return null;

  const next = rule.after(toUtcNoon(searchDate), isInclusive);
  if (!next) return null;

  const localTs = startOfDay(
    new Date(next.getUTCFullYear(), next.getUTCMonth(), next.getUTCDate()),
  );
  if (config.endMode === 'date' && config.endDate && localTs > startOfDay(config.endDate)) {
    return null;
  }
  return localTs;
}

export function calculateNextOccurrence(
  baseTimestamp: number,
  config: RepeatConfig,
  options?: { isInclusive?: boolean },
): number | null {
  if (!config) return null;

  const startD = startOfDayDate(config.startDate ?? Date.now());
  const excludedSet = buildExcludedSet(config);

  let nextTs = computeRawNextOccurrence(
    baseTimestamp,
    config,
    startD,
    Boolean(options?.isInclusive),
  );
  let skips = 0;

  while (nextTs !== null && excludedSet.has(startOfDay(nextTs)) && skips < MAX_EXDATE_SKIPS) {
    nextTs = computeRawNextOccurrence(nextTs, config, startD, false);
    skips += 1;
  }

  return nextTs;
}

export function calculateFirstOccurrence(
  anchorTimestamp: number,
  config: RepeatConfig,
): number | null {
  return calculateNextOccurrence(anchorTimestamp, config, { isInclusive: true });
}

export function getOccurrencesBetween(
  config: RepeatConfig,
  fromTimestamp: number,
  toTimestamp: number,
): number[] {
  if (!config) return [];

  const startD = startOfDayDate(config.startDate ?? Date.now());
  const excludedSet = buildExcludedSet(config);
  let rawOccurrences: number[];

  if (config.calendarType === 'lunar') {
    rawOccurrences = getLunarOccurrencesBetween(config, fromTimestamp, toTimestamp, startD);
  } else if (shouldUseCustomSolarStepper(config)) {
    rawOccurrences = getSolarCustomOccurrencesBetween(config, fromTimestamp, toTimestamp, startD);
  } else {
    const rule = buildRRule(config, startD);
    if (!rule) return [];

    const fromD = new Date(fromTimestamp);
    const toD = new Date(toTimestamp);
    const fromDate = new Date(
      Date.UTC(fromD.getFullYear(), fromD.getMonth(), fromD.getDate(), 0, 0, 0),
    );
    const toDate = new Date(
      Date.UTC(toD.getFullYear(), toD.getMonth(), toD.getDate(), 23, 59, 59),
    );

    rawOccurrences = rule
      .between(fromDate, toDate, true)
      .map((occ) => startOfDay(new Date(occ.getUTCFullYear(), occ.getUTCMonth(), occ.getUTCDate())));
  }

  if (excludedSet.size === 0) return rawOccurrences;
  return rawOccurrences.filter((ts) => !excludedSet.has(startOfDay(ts)));
}

export function alignRepeatStartWithAnchor(
  config: RepeatConfig,
  anchorTs: number | undefined,
  fallbackNow?: number,
): RepeatConfig {
  if (anchorTs === undefined) {
    if (config.startDate !== undefined || fallbackNow === undefined) return config;
    return { ...config, startDate: fallbackNow };
  }
  const anchorDay = startOfDay(anchorTs);
  if (config.startDate === undefined || anchorDay < startOfDay(config.startDate)) {
    return { ...config, startDate: anchorDay };
  }
  return config;
}

export { lunarMatchesConfig as matchesConfig };
