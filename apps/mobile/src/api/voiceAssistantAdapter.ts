import AsyncStorage from '@react-native-async-storage/async-storage';
import { PermissionsAndroid, Platform } from 'react-native';
import type { AppLocale } from '@notoplus/core';
import NotoVoiceModule, { type VoiceRecognitionStatus } from '@modules/noto-voice/src/NotoVoiceModule';

const VOICE_AUTO_SAVE_STORAGE_KEY = 'nototasks_voice_auto_save_v1';

export interface VoiceListenerCallbacks {
  onPartial: (text: string) => void;
  onResult: (text: string) => void;
  onError: (code: number, message: string) => void;
  onStatus: (status: VoiceRecognitionStatus) => void;
}

export async function readVoiceAutoSavePref(): Promise<boolean> {
  try {
    const val = await AsyncStorage.getItem(VOICE_AUTO_SAVE_STORAGE_KEY);
    if (val === 'false') return false;
    return true;
  } catch (err) {
    console.warn('[voiceAssistantAdapter] Failed reading voice auto-save pref', err);
    return true;
  }
}

export async function writeVoiceAutoSavePref(isEnabled: boolean): Promise<void> {
  try {
    await AsyncStorage.setItem(VOICE_AUTO_SAVE_STORAGE_KEY, isEnabled ? 'true' : 'false');
  } catch (err) {
    console.warn('[voiceAssistantAdapter] Failed saving voice auto-save pref', err);
  }
}

export async function ensureMicrophonePermission(): Promise<boolean> {
  if (Platform.OS !== 'android') return false;
  if (NotoVoiceModule?.hasAudioPermission()) return true;

  try {
    const granted = await PermissionsAndroid.request(PermissionsAndroid.PERMISSIONS.RECORD_AUDIO);
    return granted === PermissionsAndroid.RESULTS.GRANTED;
  } catch (err) {
    console.warn('[voiceAssistantAdapter] Failed requesting RECORD_AUDIO permission', err);
    return false;
  }
}

export function isVoiceRecognitionAvailable(): boolean {
  if (!NotoVoiceModule) return false;
  try {
    return NotoVoiceModule.isAvailable();
  } catch (err) {
    console.warn('[voiceAssistantAdapter] Failed checking SpeechRecognizer availability', err);
    return false;
  }
}

export function startNativeVoiceRecognition(locale: AppLocale): boolean {
  if (!NotoVoiceModule) return false;
  try {
    const localeTag = locale === 'vi' ? 'vi-VN' : 'en-US';
    return NotoVoiceModule.startListening(localeTag);
  } catch (err) {
    console.warn('[voiceAssistantAdapter] Failed starting native speech recognizer', err);
    return false;
  }
}

export function stopNativeVoiceRecognition(): void {
  try {
    NotoVoiceModule?.stopListening();
  } catch (err) {
    console.warn('[voiceAssistantAdapter] Failed stopping native speech recognizer', err);
  }
}

export function cancelNativeVoiceRecognition(): void {
  try {
    NotoVoiceModule?.cancelListening();
  } catch (err) {
    console.warn('[voiceAssistantAdapter] Failed cancelling native speech recognizer', err);
  }
}

export function subscribeVoiceEvents(callbacks: VoiceListenerCallbacks): () => void {
  if (!NotoVoiceModule) return () => {};
  const subs = [
    NotoVoiceModule.addListener('onVoicePartial', (e) => callbacks.onPartial(e.text)),
    NotoVoiceModule.addListener('onVoiceResult', (e) => callbacks.onResult(e.text)),
    NotoVoiceModule.addListener('onVoiceError', (e) => callbacks.onError(e.code, e.message)),
    NotoVoiceModule.addListener('onVoiceStatus', (e) => callbacks.onStatus(e.status)),
  ];
  return () => {
    for (const sub of subs) {
      sub.remove();
    }
  };
}
