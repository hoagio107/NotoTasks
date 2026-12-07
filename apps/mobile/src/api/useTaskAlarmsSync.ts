import { useEffect } from 'react';
import { useTasksStore } from '@notoplus/tasks';
import { reconcileNativeAlarms, resolveReminderTriggerTime } from './alarmManager';
import { loadAlarmPreferences } from './alarmPreferences';

export { resolveReminderTriggerTime };

export const useTaskAlarmsSync = () => {
  const tasks = useTasksStore((s) => s.tasks);
  const isInitialized = useTasksStore((s) => s.isInitialized);

  useEffect(() => {
    void loadAlarmPreferences();
  }, []);

  useEffect(() => {
    if (!isInitialized) return;
    void reconcileNativeAlarms(tasks);
  }, [tasks, isInitialized]);
};
