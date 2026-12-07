import { generateId } from '@notoplus/core';
import type { AddTaskOptions } from '../stores/types';
import type { Reminder, RepeatConfig, Task } from '../types';
import { MS_PER_MINUTE, startOfDay } from './dateUtils';
import { calculateFirstOccurrence } from './repeatUtils';
import { parseVoiceScheduleAndReminders, type TextSpan } from './voiceTaskDateParser';
import { extractProjectFromText, type KnownProjectRef } from './voiceTaskProjectParser';

export interface ParseNaturalTaskOptions {
  knownProjects?: ReadonlyArray<KnownProjectRef>;
}

export interface ParsedVoiceTask {
  title: string;
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  isAlarm: boolean;
  priority: NonNullable<Task['priority']>;
  tags: string[];
  projectId?: string;
  projectName?: string;
  isNewProject?: boolean;
  reminders: Reminder[];
  repeatConfig?: RepeatConfig;
  rawText: string;
}

const PRIORITY_PATTERNS: ReadonlyArray<{ pattern: RegExp; priority: NonNullable<Task['priority']> }> = [
  { pattern: /(?<=^|[\s,;])(rất gấp|khẩn cấp|cực gấp|urgent)(?=$|[\s,.;:!?])/i, priority: 'urgent' },
  { pattern: /(?<=^|[\s,;])(ưu tiên cao|quan trọng|high priority)(?=$|[\s,.;:!?])/i, priority: 'high' },
  { pattern: /(?<=^|[\s,;])(ưu tiên trung bình|medium priority)(?=$|[\s,.;:!?])/i, priority: 'medium' },
  { pattern: /(?<=^|[\s,;])(ưu tiên thấp|không gấp|low priority)(?=$|[\s,.;:!?])/i, priority: 'low' },
];

const REPEAT_PATTERNS: ReadonlyArray<{ pattern: RegExp; unit: RepeatConfig['repeatUnit'] }> = [
  { pattern: /(?<=^|[\s,;])(hằng ngày|hàng ngày|mỗi ngày|daily|every day)(?=$|[\s,.;:!?])/i, unit: 'Day' },
  { pattern: /(?<=^|[\s,;])(hằng tuần|hàng tuần|mỗi tuần|weekly|every week)(?=$|[\s,.;:!?])/i, unit: 'Week' },
  { pattern: /(?<=^|[\s,;])(hằng tháng|hàng tháng|mỗi tháng|monthly|every month)(?=$|[\s,.;:!?])/i, unit: 'Month' },
  { pattern: /(?<=^|[\s,;])(hằng năm|hàng năm|mỗi năm|yearly|every year)(?=$|[\s,.;:!?])/i, unit: 'Year' },
];

const ALARM_PHRASE_PATTERNS: ReadonlyArray<RegExp> = [
  /(?<=^|[\s,.;:!?])(?:(?:và|rồi|với|kèm|có|nhớ|hãy)\s+)?(?:bật|đặt|hẹn|mở|cài|kèm|để|phát)?\s*(?:chuông\s+)?báo\s+thức(?:\s+(?:cho\s+(?:tôi|mình|em|anh|chị)|lên|nhé|nha|đi))?(?=$|[\s,.;:!?])/gi,
  /(?<=^|[\s,.;:!?])(?:(?:và|rồi|với|kèm|có|nhớ|hãy)\s+)?(?:bật|đổ|reo|hẹn|mở)\s+chuông(?:\s+(?:báo\s+thức|lên|nhé|nha))?(?=$|[\s,.;:!?])/gi,
  /(?<=^|[\s,.;:!?])(?:(?:and|with)\s+)?(?:(?:set|turn\s+on|enable|ring|with)\s+)?alarm(?:\s+clock)?(?=$|[\s,.;:!?])/gi,
  /(?<=^|[\s,.;:!?])#(?:baothuc|báothức|alarm)(?=$|[\s,.;:!?])/gi,
  /\[(?:báo\s*thức|baothuc|alarm)\]/gi,
];

const RESERVED_ALARM_TAGS = new Set(['alarm', 'baothuc', 'báothức']);

const LEADING_INTENT_PREFIX_REGEX =
  /^(?:(?:hey|ok|ê|này)\s+noto(?:tasks)?(?:\s+ơi)?[\s,.:-]*|(?:mở\s+)?noto(?:tasks)?\s+(?:và\s+)?|(?:thêm|tạo|ghi)\s+(?:công\s+)?việc(?:\s+mới)?(?:\s+là)?[\s,.:-]*|(?:nhắc(?:\s+nhở)?\s+(?:tôi|mình|em|anh|chị|giùm)?|báo\s+thức(?:\s+cho\s+tôi)?|remind\s+me(?:\s+to)?|add\s+(?:a\s+)?task(?:\s+to)?)[\s,.:-]*)+/i;

const TRAILING_ORPHAN_CONNECTOR_REGEX =
  /(?:\s+(?:và|với|rồi|kèm|lúc|vào|and|with))+$/i;

function stripSpansFromText(raw: string, spans: TextSpan[]): string {
  if (spans.length === 0) return raw;
  const sorted = [...spans].sort((a, b) => a.start - b.start);
  let cursor = 0;
  let result = '';

  for (const span of sorted) {
    if (span.start < cursor) {
      cursor = Math.max(cursor, span.end);
      continue;
    }
    result += `${raw.slice(cursor, span.start)} `;
    cursor = span.end;
  }
  result += raw.slice(cursor);
  return result;
}

export function extractAlarmIntentFromText(text: string): { isAlarm: boolean; spans: TextSpan[] } {
  const spans: TextSpan[] = [];
  for (const baseRegex of ALARM_PHRASE_PATTERNS) {
    const regex = new RegExp(baseRegex.source, baseRegex.flags);
    let m: RegExpExecArray | null = regex.exec(text);
    while (m !== null) {
      spans.push({ start: m.index, end: m.index + m[0].length });
      m = regex.exec(text);
    }
  }
  return { isAlarm: spans.length > 0, spans };
}

function extractTagsFromText(text: string): { tags: string[]; spans: TextSpan[] } {
  const tags: string[] = [];
  const spans: TextSpan[] = [];
  const seen = new Set<string>();

  const hashRegex = /#([\p{L}\p{N}_-]+)/gu;
  let m: RegExpExecArray | null = hashRegex.exec(text);
  while (m !== null) {
    const clean = m[1].trim();
    const lower = clean.toLowerCase();
    if (clean && !RESERVED_ALARM_TAGS.has(lower) && !seen.has(lower)) {
      seen.add(lower);
      tags.push(clean);
    }
    spans.push({ start: m.index, end: m.index + m[0].length });
    m = hashRegex.exec(text);
  }

  return { tags, spans };
}

function extractPriorityFromText(text: string): {
  priority: NonNullable<Task['priority']>;
  spans: TextSpan[];
} {
  for (const entry of PRIORITY_PATTERNS) {
    const match = entry.pattern.exec(text);
    if (match && match.index !== undefined) {
      return {
        priority: entry.priority,
        spans: [{ start: match.index, end: match.index + match[0].length }],
      };
    }
  }
  return { priority: 'none', spans: [] };
}

function extractRepeatFromText(
  text: string,
  scheduledDate: number | undefined,
  isLunarDate: boolean,
  nowMs: number,
): { repeatConfig?: RepeatConfig; spans: TextSpan[] } {
  for (const entry of REPEAT_PATTERNS) {
    const match = entry.pattern.exec(text);
    if (match && match.index !== undefined) {
      const config: RepeatConfig = {
        repeatUnit: entry.unit,
        repeatInterval: 1,
        startDate: startOfDay(scheduledDate ?? nowMs),
        calendarType: isLunarDate ? 'lunar' : 'solar',
        endMode: 'never',
      };
      if (entry.unit === 'Week' && scheduledDate !== undefined) {
        config.selectedWeekDays = [new Date(scheduledDate).getDay()];
      }
      return {
        repeatConfig: config,
        spans: [{ start: match.index, end: match.index + match[0].length }],
      };
    }
  }
  return { spans: [] };
}

function cleanTaskTitle(rawRemaining: string): string {
  const stripped = rawRemaining
    .replace(LEADING_INTENT_PREFIX_REGEX, ' ')
    .replace(/^(?:để|phải|về\s+việc|là)\s+/i, ' ')
    .replace(/\s+/g, ' ')
    .replace(/^[\s,.:;-]+|[\s,.:;-]+$/g, '')
    .replace(TRAILING_ORPHAN_CONNECTOR_REGEX, '')
    .replace(/^[\s,.:;-]+|[\s,.:;-]+$/g, '')
    .trim();

  if (!stripped) return '';
  return stripped.charAt(0).toUpperCase() + stripped.slice(1);
}

export function parseNaturalTaskCommand(
  rawText: string,
  nowMs = Date.now(),
  options?: ParseNaturalTaskOptions,
): ParsedVoiceTask {
  const trimmed = rawText.trim();
  const schedule = parseVoiceScheduleAndReminders(trimmed, nowMs);
  const alarmExtract = extractAlarmIntentFromText(trimmed);
  const tagExtract = extractTagsFromText(trimmed);
  const priorityExtract = extractPriorityFromText(trimmed);
  const repeatExtract = extractRepeatFromText(
    trimmed,
    schedule.scheduledDate,
    schedule.isLunarDate,
    nowMs,
  );

  let scheduledDate = schedule.scheduledDate;
  let dueDate = schedule.dueDate;
  const { hasTime } = schedule;

  if (repeatExtract.repeatConfig && scheduledDate === undefined) {
    const first = calculateFirstOccurrence(startOfDay(nowMs), repeatExtract.repeatConfig);
    if (first !== null) {
      scheduledDate = first;
      dueDate = first;
    }
  }

  const baseSpans: TextSpan[] = [
    ...schedule.spansToStrip,
    ...alarmExtract.spans,
    ...tagExtract.spans,
    ...priorityExtract.spans,
    ...repeatExtract.spans,
  ];
  const projectExtract = extractProjectFromText(trimmed, baseSpans, options?.knownProjects);
  const allSpans: TextSpan[] = [...baseSpans, ...projectExtract.spans];
  const remainingText = stripSpansFromText(trimmed, allSpans);
  const title = cleanTaskTitle(remainingText) || cleanTaskTitle(trimmed) || trimmed;

  const reminders: Reminder[] = [];
  if (schedule.reminderOffsetMinutes !== undefined && scheduledDate !== undefined) {
    const anchorMs = dueDate ?? scheduledDate;
    const triggerMs = anchorMs + schedule.reminderOffsetMinutes * MS_PER_MINUTE;
    reminders.push({
      id: generateId(),
      type: 'once',
      time: triggerMs,
      reminderMode: 'relative',
      offsetMinutes: schedule.reminderOffsetMinutes,
      isAlarm: alarmExtract.isAlarm,
      status: 'pending',
    });
  }

  return {
    title,
    scheduledDate,
    dueDate,
    hasTime,
    isAlarm: alarmExtract.isAlarm,
    priority: priorityExtract.priority,
    tags: tagExtract.tags,
    projectId: projectExtract.projectId,
    projectName: projectExtract.projectName,
    isNewProject: projectExtract.isNewProject,
    reminders,
    repeatConfig: repeatExtract.repeatConfig,
    rawText: trimmed,
  };
}

export function parsedVoiceTaskToAddOptions(parsed: ParsedVoiceTask): AddTaskOptions {
  return {
    scheduledDate: parsed.scheduledDate,
    dueDate: parsed.dueDate,
    hasTime: parsed.hasTime,
    priority: parsed.priority,
    projectId: parsed.projectId,
    tags: parsed.tags.length > 0 ? parsed.tags : undefined,
    reminders: parsed.reminders.length > 0 ? parsed.reminders : undefined,
    repeatConfig: parsed.repeatConfig,
  };
}
