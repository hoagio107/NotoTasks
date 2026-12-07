import { NativeModule, requireOptionalNativeModule } from 'expo';

export interface NativeAlarmRingtone {
  uri: string;
  title: string;
}

export interface AlarmPermissionStatus {
  canScheduleExactAlarms: boolean;
  hasNotificationPermission: boolean;
  canUseFullScreenIntent: boolean;
}

declare class NotoAlarmModule extends NativeModule<Record<string, never>> {
  setAlarm(
    id: string,
    timestamp: number,
    title?: string,
    isAlarm?: boolean,
    ringtoneUri?: string,
    snoozeMinutes?: number,
  ): void;
  scheduleAlarm(
    id: string,
    timestamp: number,
    title?: string,
    isAlarm?: boolean,
    ringtoneUri?: string,
    snoozeMinutes?: number,
  ): void;
  cancelAlarm(id: string): void;
  cancelAllAlarms(): void;
  getScheduledAlarmIds(): string[];
  startAlarmSound(ringtoneUri?: string, shouldVibrate?: boolean): void;
  stopAlarmSound(): void;
  getAvailableAlarmRingtones(): NativeAlarmRingtone[];
  getAlarmPermissionStatus(): AlarmPermissionStatus;
  openExactAlarmSettings(): void;
  openFullScreenIntentSettings(): void;
  triggerTestAlarm(title?: string, ringtoneUri?: string, snoozeMinutes?: number): void;
}

export default requireOptionalNativeModule<NotoAlarmModule>('NotoAlarm');
