import { registerWebModule, NativeModule } from 'expo';

class NotoAlarmModule extends NativeModule<Record<string, never>> {
  setAlarm(_id: string, _timestamp: number, _title?: string): void {}
  scheduleAlarm(_id: string, _timestamp: number, _title?: string): void {}
  cancelAlarm(_id: string): void {}
  cancelAllAlarms(): void {}
  getScheduledAlarmIds(): string[] {
    return [];
  }
}

export default registerWebModule(NotoAlarmModule, 'NotoAlarmModule');
