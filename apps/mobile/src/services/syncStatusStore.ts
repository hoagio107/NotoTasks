import { create } from 'zustand';

interface SyncStatusState {
  isSyncing: boolean;
  lastSyncedAt: number | null;
  syncError: string | null;
  setSyncing: (isSyncing: boolean) => void;
  setSyncSuccess: (timestamp: number) => void;
  setSyncError: (message: string | null) => void;
}

export const useSyncStatusStore = create<SyncStatusState>((set) => ({
  isSyncing: false,
  lastSyncedAt: null,
  syncError: null,
  setSyncing: (isSyncing) => set({ isSyncing }),
  setSyncSuccess: (timestamp) => set({ isSyncing: false, lastSyncedAt: timestamp, syncError: null }),
  setSyncError: (message) => set({ isSyncing: false, syncError: message }),
}));

