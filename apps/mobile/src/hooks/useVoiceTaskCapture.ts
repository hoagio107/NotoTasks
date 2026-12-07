import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { create } from 'zustand';
import type { VoiceRecognitionStatus } from '@modules/noto-voice/src/NotoVoiceModule';
import {
  parseNaturalTaskCommand,
  useTasksStore,
  type ParsedVoiceTask,
} from '@notoplus/tasks';
import {
  cancelNativeVoiceRecognition,
  ensureMicrophonePermission,
  isVoiceRecognitionAvailable,
  readVoiceAutoSavePref,
  startNativeVoiceRecognition,
  stopNativeVoiceRecognition,
  subscribeVoiceEvents,
  writeVoiceAutoSavePref,
} from '@/api/voiceAssistantAdapter';
import { useMobileLocale } from '@/i18n';
import { resolveVoiceTaskAddOptions } from './voiceTaskSaveHelper';

const AUTO_SAVE_DELAY_MS = 1800;
const AUTO_SAVE_TICK_MS = 100;
const POST_SAVE_CLOSE_MS = 1600;

interface VoiceCaptureStoreState {
  isOpen: boolean;
  initialText: string;
  isAutoSaveEnabled: boolean;
  openVoiceCapture: (initialText?: string) => void;
  closeVoiceCapture: () => void;
  setAutoSaveEnabled: (next: boolean) => Promise<void>;
  hydrateAutoSavePref: () => Promise<void>;
}

export const useVoiceCaptureStore = create<VoiceCaptureStoreState>((set) => ({
  isOpen: false,
  initialText: '',
  isAutoSaveEnabled: true,
  openVoiceCapture: (initialText = '') => set({ isOpen: true, initialText: initialText.trim() }),
  closeVoiceCapture: () => set({ isOpen: false, initialText: '' }),
  setAutoSaveEnabled: async (next) => {
    set({ isAutoSaveEnabled: next });
    await writeVoiceAutoSavePref(next);
  },
  hydrateAutoSavePref: async () => {
    const pref = await readVoiceAutoSavePref();
    set({ isAutoSaveEnabled: pref });
  },
}));

export interface VoiceTaskCaptureController {
  transcript: string;
  voiceStatus: VoiceRecognitionStatus;
  errorMessage: string | null;
  parsedTask: ParsedVoiceTask;
  autoSaveProgress: number;
  isAutoSaveCounting: boolean;
  savedTaskId: string | null;
  savedTitle: string | null;
  onChangeTranscript: (nextText: string) => void;
  startListening: () => Promise<void>;
  stopListening: () => void;
  saveNow: () => Promise<string | undefined>;
  undoSaved: () => Promise<void>;
  cancelAutoSave: () => void;
}

function mapVoiceErrorMessage(
  message: string,
  t: ReturnType<typeof useMobileLocale>['t'],
): string {
  if (message === 'NO_MATCH' || message === 'SPEECH_TIMEOUT') {
    return t.voice.noMatchError;
  }
  if (message === 'PERMISSION_DENIED') {
    return t.voice.permissionDenied;
  }
  return t.voice.unavailableError;
}

function useVoiceEventsSubscription(params: {
  isOpen: boolean;
  isAutoSaveEnabled: boolean;
  t: ReturnType<typeof useMobileLocale>['t'];
  setErrorMessage: (msg: string | null) => void;
  setTranscript: (text: string) => void;
  setIsAutoSaveCounting: (counting: boolean) => void;
  setVoiceStatus: (status: VoiceRecognitionStatus) => void;
}): void {
  const {
    isOpen,
    isAutoSaveEnabled,
    t,
    setErrorMessage,
    setTranscript,
    setIsAutoSaveCounting,
    setVoiceStatus,
  } = params;

  useEffect(() => {
    if (!isOpen) return undefined;
    return subscribeVoiceEvents({
      onPartial: (text) => {
        setErrorMessage(null);
        setTranscript(text);
      },
      onResult: (text) => {
        if (!text) {
          setErrorMessage(t.voice.noMatchError);
          return;
        }
        setTranscript(text);
        if (isAutoSaveEnabled) setIsAutoSaveCounting(true);
      },
      onError: (_code, message) => {
        setErrorMessage(mapVoiceErrorMessage(message, t));
      },
      onStatus: setVoiceStatus,
    });
  }, [
    isAutoSaveEnabled,
    isOpen,
    setErrorMessage,
    setIsAutoSaveCounting,
    setTranscript,
    setVoiceStatus,
    t,
  ]);
}

function useAutoSaveCountdown(params: {
  isAutoSaveCounting: boolean;
  saveNow: () => Promise<string | undefined>;
  onSavedAndAutoClosed: () => void;
}): {
  autoSaveProgress: number;
  resetAutoSaveProgress: () => void;
  clearCloseTimer: () => void;
} {
  const { isAutoSaveCounting, saveNow, onSavedAndAutoClosed } = params;
  const [autoSaveProgress, setAutoSaveProgress] = useState(0);
  const closeTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const clearCloseTimer = useCallback(() => {
    if (closeTimerRef.current) {
      clearTimeout(closeTimerRef.current);
      closeTimerRef.current = null;
    }
  }, []);

  const resetAutoSaveProgress = useCallback(() => {
    clearCloseTimer();
    setAutoSaveProgress(0);
  }, [clearCloseTimer]);

  useEffect(() => {
    if (!isAutoSaveCounting) return undefined;
    const startedAt = Date.now();
    const interval = setInterval(() => {
      const elapsed = Date.now() - startedAt;
      setAutoSaveProgress(Math.min(100, Math.round((elapsed / AUTO_SAVE_DELAY_MS) * 100)));
      if (elapsed >= AUTO_SAVE_DELAY_MS) {
        clearInterval(interval);
        void saveNow().then((createdId) => {
          if (!createdId) return;
          closeTimerRef.current = setTimeout(onSavedAndAutoClosed, POST_SAVE_CLOSE_MS);
        });
      }
    }, AUTO_SAVE_TICK_MS);

    return () => clearInterval(interval);
  }, [isAutoSaveCounting, onSavedAndAutoClosed, saveNow]);

  return { autoSaveProgress, resetAutoSaveProgress, clearCloseTimer };
}

export function useVoiceTaskCapture(
  onSavedAndAutoClosed: () => void,
): VoiceTaskCaptureController {
  const { locale, t } = useMobileLocale();
  const isOpen = useVoiceCaptureStore((s) => s.isOpen);
  const initialText = useVoiceCaptureStore((s) => s.initialText);
  const isAutoSaveEnabled = useVoiceCaptureStore((s) => s.isAutoSaveEnabled);
  const hydrateAutoSavePref = useVoiceCaptureStore((s) => s.hydrateAutoSavePref);
  const projects = useTasksStore((s) => s.projects);
  const addTask = useTasksStore((s) => s.addTask);
  const deleteTask = useTasksStore((s) => s.deleteTask);

  const [transcript, setTranscript] = useState('');
  const [voiceStatus, setVoiceStatus] = useState<VoiceRecognitionStatus>('idle');
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [isAutoSaveCounting, setIsAutoSaveCounting] = useState(false);
  const [savedTaskId, setSavedTaskId] = useState<string | null>(null);
  const [savedTitle, setSavedTitle] = useState<string | null>(null);
  const activeProjects = useMemo(
    () => projects.filter((p) => p.status !== 'archived'),
    [projects],
  );
  const parsedTask = useMemo(
    () => parseNaturalTaskCommand(transcript, undefined, { knownProjects: activeProjects }),
    [transcript, activeProjects],
  );

  const clearTimersRef = useRef<() => void>(() => undefined);

  const saveNow = useCallback(async (): Promise<string | undefined> => {
    clearTimersRef.current();
    const cleanTitle = parsedTask.title.trim();
    if (!cleanTitle) return undefined;
    const options = await resolveVoiceTaskAddOptions(parsedTask);
    const newId = await addTask(cleanTitle, options);
    setSavedTaskId(newId);
    setSavedTitle(cleanTitle);
    return newId;
  }, [addTask, parsedTask]);

  const { autoSaveProgress, resetAutoSaveProgress } = useAutoSaveCountdown({
    isAutoSaveCounting,
    saveNow,
    onSavedAndAutoClosed,
  });

  const clearTimers = useCallback(() => {
    resetAutoSaveProgress();
    setIsAutoSaveCounting(false);
  }, [resetAutoSaveProgress]);

  clearTimersRef.current = clearTimers;

  const undoSaved = useCallback(async () => {
    clearTimers();
    if (savedTaskId) await deleteTask(savedTaskId, 'instance');
    setSavedTaskId(null);
    setSavedTitle(null);
  }, [clearTimers, deleteTask, savedTaskId]);

  const startListening = useCallback(async () => {
    clearTimers();
    setSavedTaskId(null);
    setSavedTitle(null);
    setErrorMessage(null);
    if (!isVoiceRecognitionAvailable()) {
      setErrorMessage(t.voice.unavailableError);
      return;
    }
    const isPermitted = await ensureMicrophonePermission();
    if (!isPermitted) {
      setErrorMessage(t.voice.permissionDenied);
      return;
    }
    if (!startNativeVoiceRecognition(locale)) setErrorMessage(t.voice.unavailableError);
  }, [clearTimers, locale, t.voice.permissionDenied, t.voice.unavailableError]);

  const onChangeTranscript = useCallback(
    (nextText: string) => {
      clearTimers();
      setErrorMessage(null);
      setTranscript(nextText);
    },
    [clearTimers],
  );

  useEffect(() => {
    void hydrateAutoSavePref();
  }, [hydrateAutoSavePref]);

  useEffect(() => {
    if (!isOpen) {
      clearTimers();
      cancelNativeVoiceRecognition();
      setVoiceStatus('idle');
      return;
    }
    setTranscript(initialText);
    setErrorMessage(null);
    setSavedTaskId(null);
    setSavedTitle(null);
    if (initialText) {
      if (isAutoSaveEnabled) setIsAutoSaveCounting(true);
      return;
    }
    void startListening();
  }, [clearTimers, initialText, isAutoSaveEnabled, isOpen, startListening]);

  useVoiceEventsSubscription({
    isOpen,
    isAutoSaveEnabled,
    t,
    setErrorMessage,
    setTranscript,
    setIsAutoSaveCounting,
    setVoiceStatus,
  });

  return {
    transcript,
    voiceStatus,
    errorMessage,
    parsedTask,
    autoSaveProgress,
    isAutoSaveCounting,
    savedTaskId,
    savedTitle,
    onChangeTranscript,
    startListening,
    stopListening: stopNativeVoiceRecognition,
    saveNow,
    undoSaved,
    cancelAutoSave: clearTimers,
  };
}
