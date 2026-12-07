import { generateId, type GoogleSyncTaskRecord } from '@notoplus/core';
import type { Reminder, Task } from '../types';
import {
  DEFAULT_REMINDER_MORNING_MINUTES,
  computeReminderTimestamp,
  preserveTimeOfDay,
} from './dateUtils';
import {
  extractAlarmIntentFromText,
  parseNaturalTaskCommand,
  type ParsedVoiceTask,
} from './voiceTaskParser';
import type { KnownProjectRef } from './voiceTaskProjectParser';

export interface GoogleTaskEnrichOptions {
  defaultRingtonePath?: string;
  defaultSnoozeMinutes?: number;
  knownProjects?: ReadonlyArray<KnownProjectRef>;
  nowMs?: number;
}

export interface GoogleTaskEnrichResult<TTask extends Task> {
  task: TTask;
  wasEnriched: boolean;
  newProjectName?: string;
}

function resolveEnrichedSchedule(
  fields: GoogleSyncTaskRecord,
  parsed: ParsedVoiceTask,
): { scheduledDate?: number; hasTime: boolean } {
  const baseDate = fields.scheduledDate;
  if (baseDate !== undefined && parsed.hasTime && parsed.scheduledDate !== undefined) {
    return { scheduledDate: preserveTimeOfDay(baseDate, parsed.scheduledDate), hasTime: true };
  }
  if (baseDate !== undefined) {
    return { scheduledDate: baseDate, hasTime: Boolean(fields.hasTime) };
  }
  return { scheduledDate: parsed.scheduledDate, hasTime: parsed.hasTime };
}

function hasEnrichableCue(parsed: ParsedVoiceTask, isAlarm: boolean): boolean {
  return (
    isAlarm ||
    parsed.hasTime ||
    parsed.reminders.length > 0 ||
    Boolean(parsed.repeatConfig) ||
    Boolean(parsed.projectName) ||
    parsed.priority !== 'none' ||
    parsed.tags.length > 0
  );
}

function buildEnrichedReminders(params: {
  existingParsed: Reminder[];
  anchorDate: number | undefined;
  hasTime: boolean;
  isAlarm: boolean;
  options?: GoogleTaskEnrichOptions;
}): Reminder[] | undefined {
  const { existingParsed, anchorDate, hasTime, isAlarm, options } = params;
  if (anchorDate === undefined) return undefined;

  if (existingParsed.length > 0) {
    return existingParsed.map((rem) => {
      const offset = rem.offsetMinutes ?? (hasTime ? 0 : DEFAULT_REMINDER_MORNING_MINUTES);
      return {
        ...rem,
        offsetMinutes: offset,
        time: computeReminderTimestamp(anchorDate, offset, hasTime),
        isAlarm: Boolean(rem.isAlarm || isAlarm),
        ringtonePath: rem.ringtonePath ?? options?.defaultRingtonePath,
        snoozeMinutes: rem.snoozeMinutes ?? options?.defaultSnoozeMinutes,
      };
    });
  }

  if (!isAlarm) return undefined;
  const offset = hasTime ? 0 : DEFAULT_REMINDER_MORNING_MINUTES;
  return [
    {
      id: generateId(),
      type: 'once',
      time: computeReminderTimestamp(anchorDate, offset, hasTime),
      reminderMode: 'relative',
      offsetMinutes: offset,
      isAlarm: true,
      ringtonePath: options?.defaultRingtonePath,
      snoozeMinutes: options?.defaultSnoozeMinutes,
      status: 'pending',
    },
  ];
}

/**
 * Enriches newly imported Google Tasks (including Hey Google voice tasks) by extracting
 * natural-language alarm/clock/repeat/priority/tag cues that Google Tasks REST API strips.
 */
export function enrichImportedGoogleTask(
  fields: GoogleSyncTaskRecord,
  options?: GoogleTaskEnrichOptions,
): GoogleTaskEnrichResult<Task> {
  const nowMs = options?.nowMs ?? Date.now();
  const parsed = parseNaturalTaskCommand(fields.title, nowMs, {
    knownProjects: options?.knownProjects,
  });
  const notesAlarm = fields.description
    ? extractAlarmIntentFromText(fields.description).isAlarm
    : false;
  const isAlarm = parsed.isAlarm || notesAlarm;

  if (!hasEnrichableCue(parsed, isAlarm)) {
    return { task: { ...fields }, wasEnriched: false };
  }

  const { scheduledDate, hasTime } = resolveEnrichedSchedule(fields, parsed);
  const reminders = buildEnrichedReminders({
    existingParsed: parsed.reminders,
    anchorDate: scheduledDate,
    hasTime,
    isAlarm,
    options,
  });

  const enrichedTask: Task = {
    ...fields,
    title: parsed.title || fields.title,
    scheduledDate,
    dueDate: scheduledDate,
    hasTime,
    projectId: parsed.projectId ?? fields.projectId,
    priority: parsed.priority !== 'none' ? parsed.priority : undefined,
    tags: parsed.tags.length > 0 ? parsed.tags : undefined,
    repeatConfig: parsed.repeatConfig,
    reminders,
  };

  return {
    task: enrichedTask,
    wasEnriched: true,
    newProjectName: parsed.isNewProject ? parsed.projectName : undefined,
  };
}
