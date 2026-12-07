import {
  parsedVoiceTaskToAddOptions,
  useTasksStore,
  type AddTaskOptions,
  type ParsedVoiceTask,
} from '@notoplus/tasks';
import { getCachedAlarmPreferences } from '@/api/alarmPreferences';
import { COLOR_SWATCH_PALETTE } from '@/constants/theme';

export async function resolveVoiceTaskAddOptions(
  parsedTask: ParsedVoiceTask,
): Promise<AddTaskOptions> {
  const baseOptions = parsedVoiceTaskToAddOptions(parsedTask);

  if (!baseOptions.projectId && parsedTask.projectName) {
    const store = useTasksStore.getState();
    const normalizedTarget = parsedTask.projectName.trim().toLowerCase();
    const existing = store.projects.find(
      (p) => p.status !== 'archived' && p.name.trim().toLowerCase() === normalizedTarget,
    );
    if (existing) {
      baseOptions.projectId = existing.id;
    } else {
      const colorIdx = store.projects.length % COLOR_SWATCH_PALETTE.length;
      const created = await store.addProject(
        parsedTask.projectName,
        COLOR_SWATCH_PALETTE[colorIdx],
        'folder',
      );
      if (created) baseOptions.projectId = created.id;
    }
  }

  const alarmPrefs = getCachedAlarmPreferences();
  if (baseOptions.reminders?.length) {
    baseOptions.reminders = baseOptions.reminders.map((rem) => ({
      ...rem,
      isAlarm: Boolean(rem.isAlarm || alarmPrefs.isAlarmDefault),
      ringtonePath: rem.ringtonePath || alarmPrefs.defaultRingtoneUri || undefined,
      snoozeMinutes: rem.snoozeMinutes ?? alarmPrefs.defaultSnoozeMinutes,
    }));
  }

  return baseOptions;
}
