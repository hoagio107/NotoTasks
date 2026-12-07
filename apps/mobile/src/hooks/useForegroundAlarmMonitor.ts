import { useCallback, useEffect, useState } from 'react';
import { useTasksStore } from '@notoplus/tasks';
import {
  applyAlarmActionToStore,
  encodeAlarmKey,
  startNativeAlarmSound,
  stopNativeAlarmSound,
} from '@/api/alarmManager';
import { resolveReminderTriggerTime } from '@/api/useTaskAlarmsSync';
import { SNOOZE_DEFAULT_MINUTES } from '@/constants/tasks';

const MINUTE_MS = 60_000;
const ALARM_POLL_INTERVAL_MS = 15_000;
const RECENT_DUE_WINDOW_MS = 10 * MINUTE_MS;

export interface ActiveRingingAlarm {
  alarmKey: string;
  taskId: string;
  reminderId: string;
  taskTitle: string;
  snoozeMinutes: number;
  isAlarm: boolean;
  ringtonePath?: string;
}

export function useForegroundAlarmMonitor() {
  const tasks = useTasksStore((s) => s.tasks);
  const isInitialized = useTasksStore((s) => s.isInitialized);
  const [ringingAlarm, setRingingAlarm] = useState<ActiveRingingAlarm | null>(null);

  const scanDueAlarms = useCallback(() => {
    if (!isInitialized) return;
    const now = Date.now();
    for (const task of tasks) {
      if (task.completed || task.cancelled || !task.reminders?.length) continue;
      for (const rem of task.reminders) {
        if (rem.status === 'triggered' || !rem.isAlarm) continue;
        const triggerTime = resolveReminderTriggerTime(task, rem);
        if (triggerTime > 0 && triggerTime <= now && now - triggerTime <= RECENT_DUE_WINDOW_MS) {
          setRingingAlarm((prev) => {
            const nextKey = encodeAlarmKey(task.id, rem.id);
            if (prev?.alarmKey === nextKey) return prev;
            return {
              alarmKey: nextKey,
              taskId: task.id,
              reminderId: rem.id,
              taskTitle: task.title,
              snoozeMinutes: rem.snoozeMinutes ?? SNOOZE_DEFAULT_MINUTES,
              isAlarm: Boolean(rem.isAlarm),
              ringtonePath: rem.ringtonePath,
            };
          });
          return;
        }
      }
    }
  }, [tasks, isInitialized]);

  useEffect(() => {
    scanDueAlarms();
    const timer = setInterval(scanDueAlarms, ALARM_POLL_INTERVAL_MS);
    return () => clearInterval(timer);
  }, [scanDueAlarms]);

  useEffect(() => {
    if (!ringingAlarm?.isAlarm) return;
    startNativeAlarmSound(ringingAlarm.ringtonePath, true);
    return () => {
      stopNativeAlarmSound();
    };
  }, [ringingAlarm]);

  const snoozeAlarm = useCallback(async () => {
    if (!ringingAlarm) return;
    const key = ringingAlarm.alarmKey;
    stopNativeAlarmSound();
    setRingingAlarm(null);
    await applyAlarmActionToStore(key, 'SNOOZE');
  }, [ringingAlarm]);

  const dismissAlarm = useCallback(async () => {
    if (!ringingAlarm) return;
    const key = ringingAlarm.alarmKey;
    stopNativeAlarmSound();
    setRingingAlarm(null);
    await applyAlarmActionToStore(key, 'DISMISS');
  }, [ringingAlarm]);

  return {
    ringingAlarm,
    snoozeAlarm,
    dismissAlarm,
  };
}
