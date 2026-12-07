import { useEffect, useRef } from 'react';
import { AppState, type AppStateStatus } from 'react-native';
import {
  registerVaultStorageAdapter,
  useDiaryStore,
  useNotesStore,
} from '@notoplus/notes';
import { mobileVaultStorageAdapter } from '@/api/vaultStorageAdapter';

const FOREGROUND_RESCAN_MIN_GAP_MS = 4000;

/**
 * Mounts ONCE at app root (`App.tsx`).
 * Registers the Android FolderSync/local vault adapter, initializes the Knowledge Base
 * + Diary indexes, and auto-rescans when returning from background (e.g. after FolderSync runs).
 */
export function useVaultLifecycle(): void {
  const initVault = useNotesStore((s) => s.initVault);
  const rescanVault = useNotesStore((s) => s.rescanVault);
  const loadDiaries = useDiaryStore((s) => s.loadDiaries);
  const lastRescanRef = useRef(0);
  const prevStateRef = useRef<AppStateStatus>(AppState.currentState);

  useEffect(() => {
    registerVaultStorageAdapter(mobileVaultStorageAdapter);
    void initVault().then(() => loadDiaries());
    lastRescanRef.current = Date.now();
  }, [initVault, loadDiaries]);

  useEffect(() => {
    const sub = AppState.addEventListener('change', (nextState) => {
      const wasBackground = prevStateRef.current !== 'active';
      prevStateRef.current = nextState;
      if (wasBackground && nextState === 'active') {
        const now = Date.now();
        if (now - lastRescanRef.current >= FOREGROUND_RESCAN_MIN_GAP_MS) {
          lastRescanRef.current = now;
          void rescanVault().then(() => loadDiaries());
        }
      }
    });
    return () => sub.remove();
  }, [rescanVault, loadDiaries]);
}
