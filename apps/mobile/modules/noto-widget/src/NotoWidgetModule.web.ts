import type { QuickNotifConfig } from './NotoWidgetModule';

export default {
  syncWidgetData(_payloadJson: string): void {},
  drainPendingToggles(): string {
    return '[]';
  },
  drainPendingQuickAdds(): string {
    return '[]';
  },
  configureQuickNotif(_isEnabled: boolean, _resurfaceMinutes: number): void {},
  getQuickNotifConfig(): QuickNotifConfig {
    return { isEnabled: false, resurfaceMinutes: 15 };
  },
  requestPinWidget(_kind: 'list' | 'quick_add'): boolean {
    return false;
  },
};
