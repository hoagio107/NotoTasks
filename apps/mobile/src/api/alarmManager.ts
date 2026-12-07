import { AppRegistry, PermissionsAndroid, Platform } from 'react-native';
import {
  computeReminderTimestamp,
  normalizeSignedReminderOffset,
  useTasksStore,
  type Reminder,
  type Task,
} from '@notoplus/tasks';
import NotoAlarmModule, {
  type AlarmPermissionStatus,
  type NativeAlarmRingtone,
} from '@modules/noto-alarm/src/NotoAlarmModule';
import { SNOOZE_DEFAULT_MINUTES } from '@/constants/tasks';
import { getCachedAlarmPreferences } from './alarmPreferences';
import { mobileStorageAdapter } from './mobileStorageAdapter';

export type { AlarmPermissionStatus, NativeAlarmRingtone };

const ALARM_KEY_SEPARATOR = '::';
const MINUTE_MS = 60_000;
const ANDROID_13_API_LEVEL = 33;
export const MAX_SCHEDULED_NATIVE_ALARMS = 100;

let inMemoryScheduledKeys = new Set<string>();

export function encodeAlarmKey(taskId: string, reminderId: string): string {
  return `${taskId}${ALARM_KEY_SEPARATOR}${reminderId}`;
}

export function decodeAlarmKey(alarmId: string): { taskId: string; reminderId?: string } {
  const sepIndex = alarmId.indexOf(ALARM_KEY_SEPARATOR);
  if (sepIndex === -1) return { taskId: alarmId };
  return {
    taskId: alarmId.slice(0, sepIndex),
    reminderId: alarmId.slice(sepIndex + ALARM_KEY_SEPARATOR.length),
  };
}

export function resolveReminderTriggerTime(task: Task, reminder: Reminder): number {
  if (typeof reminder.snoozedUntil === 'number' && reminder.snoozedUntil > 0) {
    return reminder.snoozedUntil;
  }
  if (reminder.reminderMode === 'relative') {
    const anchor = task.dueDate ?? task.scheduledDate;
    const signedOffset = normalizeSignedReminderOffset(reminder, anchor);
    return computeReminderTimestamp(anchor, signedOffset, task.hasTime);
  }
  return reminder.time;
}

export interface ScheduleAlarmOptions {
  isAlarm?: boolean;
  ringtonePath?: string;
  snoozeMinutes?: number;
}

export async function scheduleTaskAlarm(
  alarmKey: string,
  timestamp: number,
  title: string,
  options?: ScheduleAlarmOptions,
): Promise<void> {
  if (!NotoAlarmModule) return;
  try {
    const prefs = getCachedAlarmPreferences();
    const isAlarm = Boolean(options?.isAlarm);
    const ringtoneUri = options?.ringtonePath || prefs.defaultRingtoneUri || '';
    const snoozeMinutes = options?.snoozeMinutes ?? prefs.defaultSnoozeMinutes ?? SNOOZE_DEFAULT_MINUTES;
    NotoAlarmModule.setAlarm(alarmKey, timestamp, title, isAlarm, ringtoneUri, snoozeMinutes);
  } catch (err) {
    console.warn('Failed to schedule native alarm', alarmKey, err);
  }
}

export async function cancelTaskAlarm(alarmKey: string): Promise<void> {
  if (!NotoAlarmModule) return;
  try {
    NotoAlarmModule.cancelAlarm(alarmKey);
  } catch (err) {
    console.warn('Failed to cancel native alarm', alarmKey, err);
  }
}

export function startNativeAlarmSound(ringtoneUri?: string, shouldVibrate = true): void {
  if (!NotoAlarmModule) return;
  try {
    const prefs = getCachedAlarmPreferences();
    NotoAlarmModule.startAlarmSound(ringtoneUri || prefs.defaultRingtoneUri || '', shouldVibrate);
  } catch (err) {
    console.warn('Failed to start native alarm sound', err);
  }
}

export function stopNativeAlarmSound(): void {
  if (!NotoAlarmModule) return;
  try {
    NotoAlarmModule.stopAlarmSound();
  } catch (err) {
    console.warn('Failed to stop native alarm sound', err);
  }
}

export function listAvailableAlarmRingtones(): NativeAlarmRingtone[] {
  if (!NotoAlarmModule) return [];
  try {
    return NotoAlarmModule.getAvailableAlarmRingtones();
  } catch (err) {
    console.warn('Failed to list alarm ringtones', err);
    return [];
  }
}

export function getAlarmPermissionStatus(): AlarmPermissionStatus {
  if (!NotoAlarmModule) {
    return {
      canScheduleExactAlarms: true,
      hasNotificationPermission: true,
      canUseFullScreenIntent: true,
    };
  }
  try {
    return NotoAlarmModule.getAlarmPermissionStatus();
  } catch (err) {
    console.warn('Failed to read alarm permission status', err);
    return {
      canScheduleExactAlarms: false,
      hasNotificationPermission: false,
      canUseFullScreenIntent: false,
    };
  }
}

export async function requestNotificationPermission(): Promise<boolean> {
  if (Platform.OS !== 'android' || Platform.Version < ANDROID_13_API_LEVEL) {
    return true;
  }
  try {
    const result = await PermissionsAndroid.request(
      PermissionsAndroid.PERMISSIONS.POST_NOTIFICATIONS,
    );
    return result === PermissionsAndroid.RESULTS.GRANTED;
  } catch (err) {
    console.warn('Failed to request POST_NOTIFICATIONS permission', err);
    return false;
  }
}

export function openExactAlarmSettings(): void {
  try {
    NotoAlarmModule?.openExactAlarmSettings();
  } catch (err) {
    console.warn('Failed to open exact alarm settings', err);
  }
}

export function openFullScreenIntentSettings(): void {
  try {
    NotoAlarmModule?.openFullScreenIntentSettings();
  } catch (err) {
    console.warn('Failed to open full-screen intent settings', err);
  }
}

export function triggerTestNativeAlarm(title?: string, ringtoneUri?: string, snoozeMinutes?: number): void {
  if (!NotoAlarmModule) return;
  try {
    const prefs = getCachedAlarmPreferences();
    NotoAlarmModule.triggerTestAlarm(
      title,
      ringtoneUri ?? prefs.defaultRingtoneUri,
      snoozeMinutes ?? prefs.defaultSnoozeMinutes,
    );
  } catch (err) {
    console.warn('Failed to trigger test alarm', err);
  }
}

function readNativeScheduledAlarmIds(): string[] {
  if (!NotoAlarmModule) return [];
  try {
    return NotoAlarmModule.getScheduledAlarmIds();
  } catch (err) {
    console.warn('Failed to read scheduled native alarm IDs', err);
    return [];
  }
}

interface PendingAlarmCandidate {
  alarmKey: string;
  triggerTime: number;
  title: string;
  isAlarm: boolean;
  ringtonePath?: string;
  snoozeMinutes?: number;
}

function collectPendingAlarmCandidates(tasks: Task[], now: number): PendingAlarmCandidate[] {
  const candidates: PendingAlarmCandidate[] = [];
  for (const task of tasks) {
    if (task.completed || task.cancelled || task.isVirtualOccurrence || !task.reminders?.length) {
      continue;
    }
    for (const rem of task.reminders) {
      if (rem.status === 'triggered') continue;
      const triggerTime = resolveReminderTriggerTime(task, rem);
      if (triggerTime > now) {
        candidates.push({
          alarmKey: encodeAlarmKey(task.id, rem.id),
          triggerTime,
          title: task.title,
          isAlarm: Boolean(rem.isAlarm),
          ringtonePath: rem.ringtonePath,
          snoozeMinutes: rem.snoozeMinutes,
        });
      }
    }
  }
  return candidates;
}

export async function reconcileNativeAlarms(tasks: Task[]): Promise<void> {
  if (!NotoAlarmModule) return;
  const candidates = collectPendingAlarmCandidates(tasks, Date.now());
  candidates.sort((a, b) => a.triggerTime - b.triggerTime);
  const soonestAlarms = candidates.slice(0, MAX_SCHEDULED_NATIVE_ALARMS);
  const nextKeys = new Set<string>();
  const knownPreviousKeys = new Set<string>([
    ...inMemoryScheduledKeys,
    ...readNativeScheduledAlarmIds(),
  ]);

  for (const item of soonestAlarms) {
    nextKeys.add(item.alarmKey);
    await scheduleTaskAlarm(item.alarmKey, item.triggerTime, item.title, {
      isAlarm: item.isAlarm,
      ringtonePath: item.ringtonePath,
      snoozeMinutes: item.snoozeMinutes,
    });
  }

  for (const prevKey of knownPreviousKeys) {
    if (!nextKeys.has(prevKey)) {
      await cancelTaskAlarm(prevKey);
    }
  }

  inMemoryScheduledKeys = nextKeys;
}

export async function applyAlarmActionToStore(
  alarmId: string,
  action: 'DISMISS' | 'SNOOZE',
): Promise<void> {
  const store = useTasksStore.getState();
  if (!store.isInitialized) {
    await store.initStore(mobileStorageAdapter);
  }

  const { taskId, reminderId } = decodeAlarmKey(alarmId);
  const task = useTasksStore.getState().tasks.find((t) => t.id === taskId);
  if (!task?.reminders?.length) {
    await cancelTaskAlarm(alarmId);
    return;
  }

  const now = Date.now();
  const updatedReminders: Reminder[] = task.reminders.map((rem) => {
    const isTarget = !reminderId || rem.id === reminderId;
    if (!isTarget) return rem;

    if (action === 'SNOOZE') {
      const snoozeMins = rem.snoozeMinutes ?? SNOOZE_DEFAULT_MINUTES;
      const snoozedUntil = now + snoozeMins * MINUTE_MS;
      return {
        ...rem,
        snoozedUntil,
        status: 'pending' as const,
      };
    }

    return {
      ...rem,
      status: 'triggered' as const,
      snoozedUntil: undefined,
    };
  });

  await useTasksStore.getState().updateTaskMetadata(taskId, {
    reminders: updatedReminders,
  });
  await reconcileNativeAlarms(useTasksStore.getState().tasks);
}

const AlarmHeadlessTask = async (taskData: { ALARM_ID?: string; ACTION?: string }) => {
  const { ALARM_ID, ACTION } = taskData;
  if (!ALARM_ID || (ACTION !== 'DISMISS' && ACTION !== 'SNOOZE')) return;
  try {
    await applyAlarmActionToStore(ALARM_ID, ACTION);
  } catch (err) {
    console.error('AlarmHeadlessTask failed handling alarm action', err);
  }
};

AppRegistry.registerHeadlessTask('AlarmHeadlessTask', () => AlarmHeadlessTask);
