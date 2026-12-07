import { useEffect, useRef, useState } from 'react';
import {
  computeReminderTimestamp,
  hasExplicitTime,
  normalizeSignedReminderOffset,
  preserveTimeOfDay,
  startOfDay,
  type Reminder,
  type RepeatConfig,
} from '@notoplus/tasks';

export type PickerView = 'main' | 'reminder' | 'custom_reminder' | 'repeat' | 'duration';

export interface DateTimePickerSavePayload {
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  reminders: Reminder[];
  repeatConfig?: RepeatConfig;
  duration?: number;
}

export interface DateTimeDraftInputProps {
  isVisible: boolean;
  initialView?: PickerView;
  onClose: () => void;
  scheduledDate?: number;
  dueDate?: number;
  hasTime?: boolean;
  reminders?: Reminder[];
  repeatConfig?: RepeatConfig;
  duration?: number;
  onSave: (payload: DateTimePickerSavePayload) => void;
}

function pickOverride<K extends keyof DateTimePickerSavePayload>(
  overrides: Partial<DateTimePickerSavePayload> | undefined,
  key: K,
  fallback: DateTimePickerSavePayload[K],
): DateTimePickerSavePayload[K] {
  return overrides && key in overrides
    ? (overrides[key] as DateTimePickerSavePayload[K])
    : fallback;
}

export function syncReminderTimestamps(
  reminders: Reminder[],
  anchorDate?: number,
  hasTime?: boolean,
): Reminder[] {
  return reminders.map((r) => {
    if (r.reminderMode !== 'relative') return r;
    const offset = normalizeSignedReminderOffset(r, anchorDate);
    return { ...r, offsetMinutes: offset, time: computeReminderTimestamp(anchorDate, offset, hasTime) };
  });
}

function resolveMultiDayRange(
  pickedTs: number,
  draftStart?: number,
  draftEnd?: number,
): { start: number; end: number } {
  const pickedDay = startOfDay(pickedTs);
  if (draftStart === undefined) return { start: pickedTs, end: pickedTs };
  const startDay = startOfDay(draftStart);
  const endDay = draftEnd !== undefined ? startOfDay(draftEnd) : startDay;
  if (endDay > startDay || pickedDay < startDay) {
    return { start: pickedTs, end: pickedTs };
  }
  return { start: draftStart, end: pickedTs };
}

export function useDateTimeDraft(props: DateTimeDraftInputProps) {
  const {
    isVisible,
    initialView = 'main',
    scheduledDate,
    dueDate,
    hasTime,
    reminders,
    repeatConfig,
    duration,
    onSave,
    onClose,
  } = props;
  const [view, setView] = useState<PickerView>(initialView);
  const [isMultiDay, setIsMultiDay] = useState(false);
  const [isLunar, setIsLunar] = useState(false);
  const [draftStart, setDraftStart] = useState<number | undefined>(scheduledDate ?? dueDate);
  const [draftEnd, setDraftEnd] = useState<number | undefined>(dueDate ?? scheduledDate);
  const [draftHasTime, setDraftHasTime] = useState<boolean>(
    hasTime ?? hasExplicitTime(dueDate ?? scheduledDate),
  );
  const [draftReminders, setDraftReminders] = useState<Reminder[]>(reminders ?? []);
  const [draftRepeat, setDraftRepeat] = useState<RepeatConfig | undefined>(repeatConfig);
  const [draftDuration, setDraftDuration] = useState<number | undefined>(duration);
  const [isTimePickerVisible, setIsTimePickerVisible] = useState(false);
  const [isCustomRepeatVisible, setIsCustomRepeatVisible] = useState(false);

  const wasVisibleRef = useRef(false);

  useEffect(() => {
    if (!isVisible) {
      wasVisibleRef.current = false;
      return;
    }
    if (wasVisibleRef.current) return;
    wasVisibleRef.current = true;

    const hasDistinctSpan =
      scheduledDate !== undefined &&
      dueDate !== undefined &&
      startOfDay(scheduledDate) !== startOfDay(dueDate);
    setView(initialView);
    setIsMultiDay(hasDistinctSpan);
    setIsLunar(repeatConfig?.calendarType === 'lunar');
    setDraftStart(scheduledDate ?? dueDate);
    setDraftEnd(dueDate ?? scheduledDate);
    setDraftHasTime(hasTime ?? hasExplicitTime(dueDate ?? scheduledDate));
    setDraftReminders(reminders ?? []);
    setDraftRepeat(repeatConfig);
    setDraftDuration(duration);
  }, [isVisible, initialView, scheduledDate, dueDate, hasTime, reminders, repeatConfig, duration]);

  const applyRepeatAnchorSync = (pickedTs: number) => {
    if (draftRepeat?.startDate !== undefined && startOfDay(pickedTs) < startOfDay(draftRepeat.startDate)) {
      setDraftRepeat({ ...draftRepeat, startDate: startOfDay(pickedTs) });
    }
  };

  const handlePickCalendarDate = (pickedTs: number | undefined) => {
    if (pickedTs === undefined) {
      setDraftStart(undefined);
      setDraftEnd(undefined);
      setDraftHasTime(false);
      setIsMultiDay(false);
      return;
    }
    applyRepeatAnchorSync(pickedTs);
    if (!isMultiDay) {
      setDraftStart(pickedTs);
      setDraftEnd(pickedTs);
      setDraftReminders((prev) => syncReminderTimestamps(prev, pickedTs, draftHasTime));
      return;
    }
    const range = resolveMultiDayRange(pickedTs, draftStart, draftEnd);
    setDraftStart(range.start);
    setDraftEnd(range.end);
    setDraftReminders((prev) => syncReminderTimestamps(prev, range.end, draftHasTime));
  };

  const handleSelectShortcut = (shortcutMidnight: number) => {
    const resolvedStart =
      draftHasTime && draftStart !== undefined
        ? preserveTimeOfDay(shortcutMidnight, draftStart)
        : shortcutMidnight;
    const resolvedEnd =
      isMultiDay && draftEnd !== undefined && draftEnd >= resolvedStart ? draftEnd : resolvedStart;
    applyRepeatAnchorSync(resolvedStart);
    setDraftStart(resolvedStart);
    setDraftEnd(resolvedEnd);
    setDraftReminders((prev) => syncReminderTimestamps(prev, resolvedEnd, draftHasTime));
  };

  const handleConfirmTime = (timeDate: Date) => {
    setIsTimePickerVisible(false);
    const baseStart = draftStart ? startOfDay(draftStart) : startOfDay(Date.now());
    const nextStart = preserveTimeOfDay(baseStart, timeDate.getTime());
    const nextEnd =
      isMultiDay && draftEnd !== undefined && startOfDay(draftEnd) > baseStart
        ? preserveTimeOfDay(startOfDay(draftEnd), timeDate.getTime())
        : nextStart;
    setDraftHasTime(true);
    setDraftStart(nextStart);
    setDraftEnd(nextEnd);
    setDraftReminders((prev) => syncReminderTimestamps(prev, nextEnd, true));
  };

  const handleClearTime = () => {
    setDraftHasTime(false);
    if (draftStart !== undefined) setDraftStart(startOfDay(draftStart));
    if (draftEnd !== undefined) {
      const clearedEnd = startOfDay(draftEnd);
      setDraftEnd(clearedEnd);
      setDraftReminders((prev) => syncReminderTimestamps(prev, clearedEnd, false));
    }
  };

  const handleAddCustomReminder = (newRem: Reminder) => {
    setDraftReminders((prev) => [...prev, newRem]);
    setView('reminder');
  };

  const handleSave = (overrides?: Partial<DateTimePickerSavePayload>) => {
    const nextStart = pickOverride(overrides, 'scheduledDate', draftStart);
    const rawEnd = pickOverride(overrides, 'dueDate', draftEnd);
    const resolvedEnd = isMultiDay ? (rawEnd ?? nextStart) : nextStart;
    const resolvedHasTime = Boolean(resolvedEnd && pickOverride(overrides, 'hasTime', draftHasTime));
    const syncedReminders = syncReminderTimestamps(draftReminders, resolvedEnd, resolvedHasTime);

    onSave({
      scheduledDate: nextStart,
      dueDate: resolvedEnd,
      hasTime: resolvedHasTime,
      reminders: pickOverride(overrides, 'reminders', syncedReminders),
      repeatConfig: pickOverride(overrides, 'repeatConfig', draftRepeat),
      duration: pickOverride(overrides, 'duration', draftDuration),
    });
    onClose();
  };

  return {
    view, setView, isMultiDay, setIsMultiDay, isLunar, setIsLunar,
    draftStart, draftEnd, draftHasTime, draftReminders, setDraftReminders,
    draftRepeat, setDraftRepeat, draftDuration, setDraftDuration,
    isTimePickerVisible, setIsTimePickerVisible, isCustomRepeatVisible, setIsCustomRepeatVisible,
    handlePickCalendarDate, handleSelectShortcut, handleConfirmTime, handleClearTime,
    handleAddCustomReminder, handleSave,
  };
}
