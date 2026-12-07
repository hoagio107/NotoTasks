import lunarPkg from 'lunar-javascript';
import {
  DEFAULT_REMINDER_MORNING_MINUTES,
  MS_PER_MINUTE,
  addDays,
  startOfDay,
  startOfDayDate,
} from './dateUtils';
import { parseExplicitClockTime, parseRelativeOffsetMinutes } from './voiceTaskClockParser';

const { Lunar } = lunarPkg;

export interface TextSpan {
  start: number;
  end: number;
}

export interface ParsedVoiceSchedule {
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  isLunarDate: boolean;
  hasReminderIntent: boolean;
  reminderOffsetMinutes?: number;
  spansToStrip: TextSpan[];
}

interface ParsedCalendarDate {
  dayStartMs: number;
  isLunarDate: boolean;
  spans: TextSpan[];
}

const WEEKDAY_WORD_MAP: Record<string, number> = {
  'chủ nhật': 0, 'chu nhat': 0, cn: 0,
  'thứ hai': 1, 'thứ 2': 1, 'thu 2': 1,
  'thứ ba': 2, 'thứ 3': 2, 'thu 3': 2,
  'thứ tư': 3, 'thứ 4': 3, 'thu 4': 3,
  'thứ năm': 4, 'thứ 5': 4, 'thu 5': 4,
  'thứ sáu': 5, 'thứ 6': 5, 'thu 6': 5,
  'thứ bảy': 6, 'thứ bẩy': 6, 'thứ 7': 6, 'thu 7': 6,
};

function makeLocalDayDate(year: number, monthIndex: number, day: number): Date {
  return startOfDayDate(new Date(year, monthIndex, day, 12, 0, 0, 0));
}

function buildValidSolarDay(year: number, month: number, day: number): number | null {
  const candidate = makeLocalDayDate(year, month - 1, day);
  if (candidate.getMonth() !== month - 1 || candidate.getDate() !== day) return null;
  return candidate.getTime();
}

function resolveNextSolarDay(
  day: number,
  month: number,
  explicitYear: number | undefined,
  todayStartMs: number,
): number | null {
  if (month < 1 || month > 12 || day < 1 || day > 31) return null;
  const startYear = explicitYear ?? new Date(todayStartMs).getFullYear();
  const first = buildValidSolarDay(startYear, month, day);
  if (explicitYear !== undefined) return first;
  if (first !== null && first >= todayStartMs) return first;

  for (let offset = 1; offset <= 4; offset += 1) {
    const nextCandidate = buildValidSolarDay(startYear + offset, month, day);
    if (nextCandidate !== null && nextCandidate >= todayStartMs) return nextCandidate;
  }
  return first;
}

function resolveNextLunarSolarDay(day: number, month: number, todayStartMs: number): number | null {
  if (month < 1 || month > 12 || day < 1 || day > 30) return null;
  const currentYear = new Date(todayStartMs).getFullYear();
  for (let yr = currentYear - 1; yr <= currentYear + 3; yr += 1) {
    try {
      const solar = Lunar.fromYmd(yr, month, day).getSolar();
      const solarMs = makeLocalDayDate(solar.getYear(), solar.getMonth() - 1, solar.getDay()).getTime();
      if (solarMs >= todayStartMs) return solarMs;
    } catch (err) {
      console.warn('[voiceTaskDateParser] Skipped nonexistent lunar date in year', yr, err);
    }
  }
  return null;
}

function parseDurationFromNow(text: string, nowMs: number): ParsedVoiceSchedule | null {
  const regex =
    /(?<=^|[\s,;])(?:(?:vào|trong|sau)\s+|in\s+)(\d{1,3})\s*(giờ|tiếng|h|hour|hours|phút|p|min|mins|minute|minutes)(?:\s+(\d{1,2})\s*(?:phút|p|m))?(?=$|[\s,.;:!?])/i;
  const match = regex.exec(text);
  if (!match || match.index === undefined) return null;
  const val1 = Number.parseInt(match[1], 10);
  if (!Number.isFinite(val1) || val1 <= 0) return null;
  const unit = match[2].toLowerCase();
  const isHour = unit.startsWith('gi') || unit.startsWith('ti') || unit === 'h' || unit.startsWith('hour');
  const extraMins = match[3] ? Number.parseInt(match[3], 10) : 0;
  const deltaMinutes = (isHour ? val1 * 60 : val1) + (Number.isFinite(extraMins) && extraMins > 0 ? extraMins : 0);
  const targetMs = nowMs + deltaMinutes * MS_PER_MINUTE;
  return {
    scheduledDate: targetMs,
    dueDate: targetMs,
    hasTime: true,
    isLunarDate: false,
    hasReminderIntent: true,
    reminderOffsetMinutes: 0,
    spansToStrip: [{ start: match.index, end: match.index + match[0].length }],
  };
}

function parseLunarMonthNumber(token: string): number {
  const lower = token.toLowerCase();
  if (lower === 'giêng') return 1;
  if (lower === 'chạp') return 12;
  return Number.parseInt(lower, 10);
}

function parseLunarCalendarDate(text: string, todayStartMs: number): ParsedCalendarDate | null {
  const ramRegex =
    /(?<=^|[\s,;])(?:ngày\s+)?rằm\s+tháng\s+(\d{1,2}|giêng|chạp)(?:\s+âm(?:\s+lịch)?)?(?=$|[\s,.;:!?])/i;
  const ramMatch = ramRegex.exec(text);
  if (ramMatch && ramMatch.index !== undefined) {
    const resolved = resolveNextLunarSolarDay(15, parseLunarMonthNumber(ramMatch[1]), todayStartMs);
    if (resolved !== null) {
      return {
        dayStartMs: resolved,
        isLunarDate: true,
        spans: [{ start: ramMatch.index, end: ramMatch.index + ramMatch[0].length }],
      };
    }
  }

  const lunarNumericRegex =
    /(?<=^|[\s,;])(?:ngày\s+|mùng\s+|mồng\s+)?(\d{1,2})(?:\s+tháng\s+|\/|-)(\d{1,2}|giêng|chạp)\s+(?:âm\s*lịch|âm)(?=$|[\s,.;:!?])/i;
  const match = lunarNumericRegex.exec(text);
  if (!match || match.index === undefined) return null;
  const resolved = resolveNextLunarSolarDay(
    Number.parseInt(match[1], 10),
    parseLunarMonthNumber(match[2]),
    todayStartMs,
  );
  if (resolved === null) return null;
  return {
    dayStartMs: resolved,
    isLunarDate: true,
    spans: [{ start: match.index, end: match.index + match[0].length }],
  };
}

function parseSolarNumericDate(text: string, todayStartMs: number): ParsedCalendarDate | null {
  const fullMonthRegex =
    /(?<=^|[\s,;])(?:vào\s+)?(?:ngày\s+)?(\d{1,2})\s*(?:tháng|thg)\s*(\d{1,2})(?:\s*(?:năm|\/|-)\s*(\d{4}))?(?=$|[\s,.;:!?])/i;
  const mFull = fullMonthRegex.exec(text);
  if (mFull && mFull.index !== undefined) {
    const yr = mFull[3] ? Number.parseInt(mFull[3], 10) : undefined;
    const resolved = resolveNextSolarDay(
      Number.parseInt(mFull[1], 10),
      Number.parseInt(mFull[2], 10),
      yr,
      todayStartMs,
    );
    if (resolved !== null) {
      return {
        dayStartMs: resolved,
        isLunarDate: false,
        spans: [{ start: mFull.index, end: mFull.index + mFull[0].length }],
      };
    }
  }

  const slashRegex =
    /(?<=^|[\s,;])(?:vào\s+)?(?:ngày\s+)?(\d{1,2})[/-](\d{1,2})(?:[/-](\d{2,4}))?(?=$|[\s,.;:!?])/i;
  const mSlash = slashRegex.exec(text);
  if (!mSlash || mSlash.index === undefined) return null;
  const rawYr = mSlash[3] ? Number.parseInt(mSlash[3], 10) : undefined;
  const yr = rawYr !== undefined && rawYr < 100 ? 2000 + rawYr : rawYr;
  const resolved = resolveNextSolarDay(
    Number.parseInt(mSlash[1], 10),
    Number.parseInt(mSlash[2], 10),
    yr,
    todayStartMs,
  );
  if (resolved === null) return null;
  return {
    dayStartMs: resolved,
    isLunarDate: false,
    spans: [{ start: mSlash.index, end: mSlash.index + mSlash[0].length }],
  };
}

function computeRelativeDayOffset(word: string, todayStartMs: number): number {
  if (word.includes('mai') || word === 'tomorrow') return 1;
  if (word.includes('kia') || word.includes('mốt')) return 2;
  if (word.includes('cuối tuần')) {
    const todayDow = new Date(todayStartMs).getDay();
    return todayDow === 6 ? 0 : (6 - todayDow + 7) % 7;
  }
  if (word.includes('tuần')) return 7;
  return 0;
}

function parseRelativeOrWeekdayDate(text: string, todayStartMs: number): ParsedCalendarDate | null {
  const relRegex =
    /(?<=^|[\s,;])(hôm nay|bữa nay|today|ngày mai|mai|tomorrow|ngày kia|ngày mốt|mốt|cuối tuần(?: này)?|tuần sau|tuần tới|next week)(?=$|[\s,.;:!?])/i;
  const relMatch = relRegex.exec(text);
  if (relMatch && relMatch.index !== undefined) {
    return {
      dayStartMs: addDays(todayStartMs, computeRelativeDayOffset(relMatch[1].toLowerCase(), todayStartMs)),
      isLunarDate: false,
      spans: [{ start: relMatch.index, end: relMatch.index + relMatch[0].length }],
    };
  }

  const dowRegex =
    /(?<=^|[\s,;])(?:vào\s+)?(chủ nhật|chu nhat|cn|thứ\s*(?:hai|ba|tư|năm|sáu|bảy|bẩy|[2-7]))(?:\s+(tuần này|tuần sau|tuần tới))?(?=$|[\s,.;:!?])/i;
  const dowMatch = dowRegex.exec(text);
  if (!dowMatch || dowMatch.index === undefined) return null;
  const targetDow = WEEKDAY_WORD_MAP[dowMatch[1].toLowerCase().replace(/\s+/g, ' ')];
  if (targetDow === undefined) return null;

  const todayDow = new Date(todayStartMs).getDay();
  const baseDelta = (targetDow - todayDow + 7) % 7;
  const mod = dowMatch[2]?.toLowerCase() ?? '';
  const delta = mod.includes('sau') || mod.includes('tới') ? (baseDelta === 0 ? 7 : baseDelta + 7) : baseDelta;
  return {
    dayStartMs: addDays(todayStartMs, delta),
    isLunarDate: false,
    spans: [{ start: dowMatch.index, end: dowMatch.index + dowMatch[0].length }],
  };
}

export function applyClockToLocalDay(dayStartMs: number, hours: number, minutes: number): number {
  const d = startOfDayDate(dayStartMs);
  d.setHours(hours, minutes, 0, 0);
  return d.getTime();
}

function resolveCombinedTimestamp(
  dateResult: ParsedCalendarDate | null,
  timeResult: ReturnType<typeof parseExplicitClockTime>,
  todayStartMs: number,
  nowMs: number,
): { scheduledDate?: number; hasTime: boolean } {
  let targetDayMs = dateResult?.dayStartMs;
  if (targetDayMs === undefined && timeResult) {
    const todayCandidate = applyClockToLocalDay(todayStartMs, timeResult.hours, timeResult.minutes);
    targetDayMs = todayCandidate < nowMs ? addDays(todayStartMs, 1) : todayStartMs;
  }
  if (targetDayMs === undefined) return { scheduledDate: undefined, hasTime: false };
  if (timeResult) {
    return {
      scheduledDate: applyClockToLocalDay(targetDayMs, timeResult.hours, timeResult.minutes),
      hasTime: true,
    };
  }
  return { scheduledDate: targetDayMs, hasTime: false };
}

function resolveReminderOffset(
  explicitOffset: number | undefined,
  scheduledDate: number | undefined,
  hasTime: boolean,
  hasReminderIntent: boolean,
): number | undefined {
  if (explicitOffset !== undefined) return explicitOffset;
  if (scheduledDate === undefined) return undefined;
  if (hasTime) return 0;
  return hasReminderIntent ? DEFAULT_REMINDER_MORNING_MINUTES : undefined;
}

export function parseVoiceScheduleAndReminders(
  rawText: string,
  nowMs = Date.now(),
): ParsedVoiceSchedule {
  const todayStartMs = startOfDay(nowMs);
  const hasReminderIntent =
    /(?<=^|[\s,;(#[])(?:nhắc|báo\s*thức|báo\s*trước|đổ\s*chuông|bật\s*chuông|chuông\s*báo|baothuc|remind|alarm)/i.test(
      rawText,
    );

  const durationResult = parseDurationFromNow(rawText, nowMs);
  if (durationResult) return durationResult;

  const relOffsetResult = parseRelativeOffsetMinutes(rawText);
  const dateResult =
    parseLunarCalendarDate(rawText, todayStartMs) ??
    parseSolarNumericDate(rawText, todayStartMs) ??
    parseRelativeOrWeekdayDate(rawText, todayStartMs);
  const timeResult = parseExplicitClockTime(rawText);

  const { scheduledDate, hasTime } = resolveCombinedTimestamp(
    dateResult,
    timeResult,
    todayStartMs,
    nowMs,
  );
  const reminderOffsetMinutes = resolveReminderOffset(
    relOffsetResult.offsetMinutes,
    scheduledDate,
    hasTime,
    hasReminderIntent,
  );

  return {
    scheduledDate,
    dueDate: scheduledDate,
    hasTime,
    isLunarDate: dateResult?.isLunarDate ?? false,
    hasReminderIntent,
    reminderOffsetMinutes,
    spansToStrip: [
      ...relOffsetResult.spans,
      ...(dateResult?.spans ?? []),
      ...(timeResult?.spans ?? []),
    ],
  };
}
