import AsyncStorage from '@react-native-async-storage/async-storage';
import { SNOOZE_DEFAULT_MINUTES } from '@/constants/tasks';

const STORAGE_KEY = 'nototasks_alarm_preferences_v1';

export interface AlarmPreferences {
  isAlarmDefault: boolean;
  defaultRingtoneUri: string;
  defaultRingtoneTitle: string;
  defaultSnoozeMinutes: number;
}

export const DEFAULT_ALARM_PREFERENCES: AlarmPreferences = {
  isAlarmDefault: false,
  defaultRingtoneUri: '',
  defaultRingtoneTitle: '',
  defaultSnoozeMinutes: SNOOZE_DEFAULT_MINUTES,
};

let cachedPrefs: AlarmPreferences = { ...DEFAULT_ALARM_PREFERENCES };

export function getCachedAlarmPreferences(): AlarmPreferences {
  return cachedPrefs;
}

export async function loadAlarmPreferences(): Promise<AlarmPreferences> {
  try {
    const raw = await AsyncStorage.getItem(STORAGE_KEY);
    if (!raw) return cachedPrefs;
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== 'object' || parsed === null) return cachedPrefs;
    const rec = parsed as Record<string, unknown>;
    cachedPrefs = {
      isAlarmDefault: typeof rec.isAlarmDefault === 'boolean' ? rec.isAlarmDefault : false,
      defaultRingtoneUri: typeof rec.defaultRingtoneUri === 'string' ? rec.defaultRingtoneUri : '',
      defaultRingtoneTitle: typeof rec.defaultRingtoneTitle === 'string' ? rec.defaultRingtoneTitle : '',
      defaultSnoozeMinutes:
        typeof rec.defaultSnoozeMinutes === 'number' && rec.defaultSnoozeMinutes > 0
          ? rec.defaultSnoozeMinutes
          : SNOOZE_DEFAULT_MINUTES,
    };
    return cachedPrefs;
  } catch (err) {
    console.warn('Failed to load alarm preferences', err);
    return cachedPrefs;
  }
}

export async function saveAlarmPreferences(patch: Partial<AlarmPreferences>): Promise<AlarmPreferences> {
  cachedPrefs = { ...cachedPrefs, ...patch };
  try {
    await AsyncStorage.setItem(STORAGE_KEY, JSON.stringify(cachedPrefs));
  } catch (err) {
    console.warn('Failed to save alarm preferences', err);
  }
  return cachedPrefs;
}
