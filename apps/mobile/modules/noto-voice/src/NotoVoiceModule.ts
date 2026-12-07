import { NativeModule, requireOptionalNativeModule } from 'expo';

export type VoiceRecognitionStatus = 'listening' | 'processing' | 'idle';

type NotoVoiceModuleEvents = {
  onVoicePartial: (event: { text: string }) => void;
  onVoiceResult: (event: { text: string }) => void;
  onVoiceError: (event: { code: number; message: string }) => void;
  onVoiceStatus: (event: { status: VoiceRecognitionStatus }) => void;
  onVoiceRms: (event: { rms: number }) => void;
};

declare class NotoVoiceModule extends NativeModule<NotoVoiceModuleEvents> {
  isAvailable(): boolean;
  hasAudioPermission(): boolean;
  startListening(localeTag: string): boolean;
  stopListening(): void;
  cancelListening(): void;
}

export default requireOptionalNativeModule<NotoVoiceModule>('NotoVoice');
