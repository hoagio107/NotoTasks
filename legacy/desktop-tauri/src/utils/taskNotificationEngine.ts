import { invoke, isTauri } from '@tauri-apps/api/core';
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';
import {
  endOfDay,
  hasExplicitTime,
  MS_PER_DAY,
  MS_PER_MINUTE,
  resolveTaskReminders,
  startOfDay,
  type Reminder,
  type Task,
} from '@notoplus/tasks';
import type { NotificationPreferences } from './notificationSettings';

const FIRED_REMINDERS_STORAGE_KEY = 'localnote-fired-reminders';
const MAX_REMINDER_LOOKBACK_MS = MS_PER_DAY;
const FIRED_RETENTION_MS = 7 * MS_PER_DAY;
const DEFAULT_CONSTANT_SNOOZE_MINS = 5;
const DAILY_DIGEST_HOUR = 8;

export interface PendingNotificationAlert {
  heading: string;
  body: string;
  taskId?: string;
  ringtonePath?: string;
}

export interface TaskReminderMutation {
  taskId: string;
  reminders: Reminder[];
}

export interface NotificationEvaluationBatch {
  alerts: PendingNotificationAlert[];
  reminderMutations: TaskReminderMutation[];
  hasFiredChanges: boolean;
}

export function loadFiredReminderMap(now: number): Record<string, number> {
  try {
    const raw = localStorage.getItem(FIRED_REMINDERS_STORAGE_KEY);
    if (!raw) return {};
    const parsed = JSON.parse(raw) as Record<string, number>;
    const pruned: Record<string, number> = {};
    for (const [key, ts] of Object.entries(parsed)) {
      if (typeof ts === 'number' && now - ts <= FIRED_RETENTION_MS) {
        pruned[key] = ts;
      }
    }
    return pruned;
  } catch (err) {
    console.warn('Failed to parse fired reminder ledger', err);
    return {};
  }
}

export function saveFiredReminderMap(map: Record<string, number>): void {
  try {
    localStorage.setItem(FIRED_REMINDERS_STORAGE_KEY, JSON.stringify(map));
  } catch (err) {
    console.warn('Failed to persist fired reminder ledger', err);
  }
}

async function trySendTauriToast(title: string, body: string, isSilent: boolean): Promise<boolean> {
  try {
    await invoke('send_os_notification', { title, body, silent: isSilent });
    return true;
  } catch (err) {
    console.warn('send_os_notification invoke fallback to plugin-notification', err);
  }

  try {
    let isGranted = await isPermissionGranted();
    if (!isGranted) {
      const perm = await requestPermission();
      isGranted = perm === 'granted';
    }
    if (isGranted) {
      sendNotification({ title, body });
      return true;
    }
  } catch (err) {
    console.error('Plugin notification dispatch failed', err);
  }
  return false;
}

async function trySendWebToast(title: string, body: string, isSilent: boolean): Promise<void> {
  if (typeof Notification === 'undefined') return;
  try {
    if (Notification.permission === 'default') {
      await Notification.requestPermission();
    }
    if (Notification.permission === 'granted') {
      new Notification(title, { body, silent: isSilent });
    }
  } catch (err) {
    console.warn('Web Notification fallback unavailable', err);
  }
}

export async function dispatchNativeOsToast(title: string, body: string, isSilent: boolean): Promise<void> {
  if (isTauri()) {
    const isDelivered = await trySendTauriToast(title, body, isSilent);
    if (isDelivered) return;
  }
  await trySendWebToast(title, body, isSilent);
}

function shouldFireReminderItem(
  rem: Reminder,
  fireKey: string,
  now: number,
  firedMap: Record<string, number>,
): { shouldFire: boolean; shouldMarkTriggered: boolean } {
  if (rem.time <= 0 || rem.time > now || now - rem.time > MAX_REMINDER_LOOKBACK_MS) {
    return { shouldFire: false, shouldMarkTriggered: false };
  }

  const lastFired = firedMap[fireKey];
  if (rem.constant) {
    const snoozeMs = (rem.snoozeMinutes ?? DEFAULT_CONSTANT_SNOOZE_MINS) * MS_PER_MINUTE;
    const shouldFire = !lastFired || now - lastFired >= snoozeMs;
    return { shouldFire, shouldMarkTriggered: false };
  }

  const shouldFire = rem.status !== 'triggered' && !lastFired;
  return { shouldFire, shouldMarkTriggered: shouldFire };
}

function evaluateExplicitTaskReminders(
  task: Task,
  now: number,
  firedMap: Record<string, number>,
): { alerts: PendingNotificationAlert[]; updatedReminders: Reminder[] | null } {
  const baseDate = task.dueDate ?? task.scheduledDate;
  const resolved = resolveTaskReminders(task.reminders, baseDate, task.hasTime) ?? [];
  const alerts: PendingNotificationAlert[] = [];
  let hasStatusMutation = false;

  const updatedReminders = resolved.map((rem) => {
    const fireKey = `rem:${task.id}:${rem.id}:${rem.time}`;
    const { shouldFire, shouldMarkTriggered } = shouldFireReminderItem(rem, fireKey, now, firedMap);
    if (!shouldFire) return rem;

    firedMap[fireKey] = now;
    alerts.push({
      heading: 'Task Reminder',
      body: task.title,
      taskId: task.id,
      ringtonePath: rem.ringtonePath,
    });
    if (shouldMarkTriggered) {
      hasStatusMutation = true;
      return { ...rem, status: 'triggered' as const };
    }
    return rem;
  });

  return { alerts, updatedReminders: hasStatusMutation ? updatedReminders : null };
}

function evaluateDueClockAlert(
  task: Task,
  now: number,
  firedMap: Record<string, number>,
): PendingNotificationAlert | null {
  const baseDate = task.dueDate ?? task.scheduledDate;
  const hasDueClock = Boolean(baseDate && (task.hasTime || hasExplicitTime(baseDate)));
  if (!baseDate || !hasDueClock || baseDate > now || now - baseDate > MAX_REMINDER_LOOKBACK_MS) {
    return null;
  }

  const dueKey = `due:${task.id}:${baseDate}`;
  if (firedMap[dueKey]) return null;

  firedMap[dueKey] = now;
  return {
    heading: 'Task Due',
    body: task.title,
    taskId: task.id,
  };
}

function evaluateDailyDigestAlert(
  tasks: Task[],
  now: number,
  todayKey: string,
  firedMap: Record<string, number>,
): { alert: PendingNotificationAlert | null; hasRecordedDigest: boolean } {
  if (new Date(now).getHours() < DAILY_DIGEST_HOUR) {
    return { alert: null, hasRecordedDigest: false };
  }
  const digestKey = `digest:${todayKey}`;
  if (firedMap[digestKey]) {
    return { alert: null, hasRecordedDigest: false };
  }

  firedMap[digestKey] = now;
  const dayStart = startOfDay(now);
  const dayEnd = endOfDay(now);
  const dueTodayCount = tasks.filter((t) => {
    if (t.completed || t.cancelled || t.parentId) return false;
    const target = t.dueDate ?? t.scheduledDate;
    return Boolean(target && target >= dayStart && target <= dayEnd);
  }).length;

  if (dueTodayCount === 0) {
    return { alert: null, hasRecordedDigest: true };
  }

  return {
    alert: {
      heading: 'Daily Digest',
      body: `You have ${dueTodayCount} task${dueTodayCount > 1 ? 's' : ''} scheduled for today.`,
    },
    hasRecordedDigest: true,
  };
}

function collectSingleTaskAlerts(
  task: Task,
  now: number,
  firedMap: Record<string, number>,
  alerts: PendingNotificationAlert[],
  reminderMutations: TaskReminderMutation[],
): boolean {
  if (task.completed || task.cancelled) return false;

  if (task.reminders && task.reminders.length > 0) {
    const { alerts: explicitAlerts, updatedReminders } = evaluateExplicitTaskReminders(task, now, firedMap);
    if (updatedReminders) {
      reminderMutations.push({ taskId: task.id, reminders: updatedReminders });
    }
    if (explicitAlerts.length === 0) return false;
    alerts.push(...explicitAlerts);
    return true;
  }

  const dueAlert = evaluateDueClockAlert(task, now, firedMap);
  if (!dueAlert) return false;
  alerts.push(dueAlert);
  return true;
}

export function collectDueNotificationBatch(
  tasks: Task[],
  prefs: NotificationPreferences,
  now: number,
  todayKey: string,
  firedMap: Record<string, number>,
): NotificationEvaluationBatch {
  const alerts: PendingNotificationAlert[] = [];
  const reminderMutations: TaskReminderMutation[] = [];
  let hasFiredChanges = false;

  if (prefs.taskReminders) {
    for (const task of tasks) {
      if (collectSingleTaskAlerts(task, now, firedMap, alerts, reminderMutations)) {
        hasFiredChanges = true;
      }
    }
  }

  if (prefs.dailyDigest) {
    const { alert, hasRecordedDigest } = evaluateDailyDigestAlert(tasks, now, todayKey, firedMap);
    if (hasRecordedDigest) hasFiredChanges = true;
    if (alert) alerts.push(alert);
  }

  return { alerts, reminderMutations, hasFiredChanges };
}
