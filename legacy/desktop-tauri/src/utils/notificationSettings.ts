export interface NotificationPreferences {
  pushEnabled: boolean;
  inAppEnabled: boolean;
  soundsEnabled: boolean;
  soundType: string;
  taskReminders: boolean;
  dailyDigest: boolean;
  systemSync: boolean;
  dndEnabled: boolean;
  dndStart: string;
  dndEnd: string;
}

export const NOTIFICATION_PREFS_STORAGE_KEY = 'localnote-notifications';

export const DEFAULT_NOTIFICATION_PREFERENCES: NotificationPreferences = {
  pushEnabled: true,
  inAppEnabled: true,
  soundsEnabled: true,
  soundType: 'chime',
  taskReminders: true,
  dailyDigest: false,
  systemSync: true,
  dndEnabled: false,
  dndStart: '22:00',
  dndEnd: '07:00',
};

export function readNotificationPreferences(): NotificationPreferences {
  if (typeof window === 'undefined') return DEFAULT_NOTIFICATION_PREFERENCES;
  try {
    const raw = localStorage.getItem(NOTIFICATION_PREFS_STORAGE_KEY);
    if (!raw) return DEFAULT_NOTIFICATION_PREFERENCES;
    const parsed = JSON.parse(raw) as Partial<NotificationPreferences>;
    return { ...DEFAULT_NOTIFICATION_PREFERENCES, ...parsed };
  } catch (err) {
    console.warn('Failed to parse notification preferences', err);
    return DEFAULT_NOTIFICATION_PREFERENCES;
  }
}

function parseClockMinutes(clock: string, fallbackMinutes: number): number {
  const parts = clock.split(':');
  if (parts.length !== 2) return fallbackMinutes;
  const hh = Number.parseInt(parts[0], 10);
  const mm = Number.parseInt(parts[1], 10);
  if (Number.isNaN(hh) || Number.isNaN(mm)) return fallbackMinutes;
  return hh * 60 + mm;
}

export function isWithinDndHours(prefs: NotificationPreferences, nowDate: Date): boolean {
  if (!prefs.dndEnabled) return false;
  const startMins = parseClockMinutes(prefs.dndStart, 22 * 60);
  const endMins = parseClockMinutes(prefs.dndEnd, 7 * 60);
  const currentMins = nowDate.getHours() * 60 + nowDate.getMinutes();

  if (startMins === endMins) return false;
  if (startMins < endMins) {
    return currentMins >= startMins && currentMins < endMins;
  }
  // Overnight window (e.g. 22:00 -> 07:00)
  return currentMins >= startMins || currentMins < endMins;
}

