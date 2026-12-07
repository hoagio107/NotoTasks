import { NativeModule, requireOptionalNativeModule } from 'expo';

export interface QuickNotifConfig {
  isEnabled: boolean;
  resurfaceMinutes: number;
}

declare class NotoWidgetModule extends NativeModule<Record<string, never>> {
  syncWidgetData(payloadJson: string): void;
  drainPendingToggles(): string;
  drainPendingQuickAdds(): string;
  configureQuickNotif(isEnabled: boolean, resurfaceMinutes: number): void;
  getQuickNotifConfig(): QuickNotifConfig;
  requestPinWidget(kind: 'list' | 'quick_add'): boolean;
}

export default requireOptionalNativeModule<NotoWidgetModule>('NotoWidget');
