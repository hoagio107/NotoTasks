import type { TextSpan } from './voiceTaskDateParser';

export interface ParsedClockTime {
  hours: number;
  minutes: number;
  spans: TextSpan[];
}

const PM_TOKENS = new Set(['pm', 'chiều', 'chieu', 'tối', 'toi', 'đêm', 'khuya']);
const AM_TOKENS = new Set(['am', 'sáng', 'sang']);

const PERIOD_DEFAULT_HOURS: Record<string, { hours: number; minutes: number }> = {
  sáng: { hours: 8, minutes: 0 },
  sang: { hours: 8, minutes: 0 },
  morning: { hours: 8, minutes: 0 },
  trưa: { hours: 12, minutes: 0 },
  trua: { hours: 12, minutes: 0 },
  noon: { hours: 12, minutes: 0 },
  chiều: { hours: 14, minutes: 0 },
  chieu: { hours: 14, minutes: 0 },
  afternoon: { hours: 14, minutes: 0 },
  tối: { hours: 19, minutes: 30 },
  toi: { hours: 19, minutes: 30 },
  evening: { hours: 19, minutes: 30 },
  đêm: { hours: 21, minutes: 0 },
  khuya: { hours: 22, minutes: 0 },
  night: { hours: 21, minutes: 0 },
};

function normalizeHourWithMeridiem(hour: number, meridiem?: string): number {
  const token = meridiem?.toLowerCase() ?? '';
  if (PM_TOKENS.has(token) && hour < 12) return hour + 12;
  if (AM_TOKENS.has(token) && hour === 12) return 0;
  if ((token === 'trưa' || token === 'trua') && hour < 10) return hour + 12;
  return hour;
}

export function parseRelativeOffsetMinutes(text: string): { offsetMinutes?: number; spans: TextSpan[] } {
  const regex =
    /(?<=^|[\s,;])(?:nhắc|báo|remind(?:\s+me)?)\s+(?:trước|before)\s+(\d{1,3})\s*(phút|p|min|mins|minute|minutes|tiếng|giờ|h|hour|hours)(?=$|[\s,.;:!?])/i;
  const match = regex.exec(text);
  if (!match || match.index === undefined) return { spans: [] };
  const amount = Number.parseInt(match[1], 10);
  if (!Number.isFinite(amount) || amount <= 0) return { spans: [] };
  const unit = match[2].toLowerCase();
  const isHour =
    unit.startsWith('ti') || unit.startsWith('gi') || unit === 'h' || unit.startsWith('hour');
  return {
    offsetMinutes: -(isHour ? amount * 60 : amount),
    spans: [{ start: match.index, end: match.index + match[0].length }],
  };
}

export function parseExplicitClockTime(text: string): ParsedClockTime | null {
  const fullHourRegex =
    /(?<=^|[\s,;])(?:(?:lúc|vào|từ|at)\s+)?(\d{1,2})\s*(?:giờ|g|h|:)\s*(\d{1,2})?\s*(?:phút|p)?\s*(sáng|sang|trưa|trua|chiều|chieu|tối|toi|đêm|khuya|am|pm)?(?=$|[\s,.;:!?])/i;
  const match = fullHourRegex.exec(text);
  if (match && match.index !== undefined) {
    const rawHour = Number.parseInt(match[1], 10);
    const rawMin = match[2] ? Number.parseInt(match[2], 10) : 0;
    const hasUnit = /giờ|g|h|:|am|pm|sáng|trưa|chiều|tối/i.test(match[0]);
    if (hasUnit && rawHour >= 0 && rawHour <= 23 && rawMin >= 0 && rawMin <= 59) {
      return {
        hours: normalizeHourWithMeridiem(rawHour, match[3]),
        minutes: rawMin,
        spans: [{ start: match.index, end: match.index + match[0].length }],
      };
    }
  }

  const periodRegex =
    /(?<=^|[\s,;])(?:(?:lúc|vào|buổi)\s+)?(sáng|sang|trưa|trua|chiều|chieu|tối|toi|morning|afternoon|evening)(?=$|[\s,.;:!?])/i;
  const pMatch = periodRegex.exec(text);
  if (!pMatch || pMatch.index === undefined) return null;

  const mapped = PERIOD_DEFAULT_HOURS[pMatch[1].toLowerCase()];
  if (!mapped) return null;
  const hasPrep = /(?:lúc|vào|buổi)\s+/i.test(pMatch[0]);
  const trailing = text.slice(pMatch.index + pMatch[0].length);
  const isAdjacentToDay = /^\s+(?:nay|mai|mốt|kia|thứ|t\d|chủ nhật|today|tomorrow)/i.test(trailing);
  if (!hasPrep && !isAdjacentToDay) return null;

  return {
    hours: mapped.hours,
    minutes: mapped.minutes,
    spans: [{ start: pMatch.index, end: pMatch.index + pMatch[0].length }],
  };
}
