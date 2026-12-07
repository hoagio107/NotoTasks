import type { TasksData } from '@notoplus/tasks';

export interface GasLoadResponse {
  ok: boolean;
  fileId?: string | null;
  modifiedTimeMs?: number;
  userEmail?: string;
  data?: TasksData;
  error?: string;
}

export interface GasSaveResponse {
  ok: boolean;
  conflict?: boolean;
  fileId?: string | null;
  modifiedTimeMs?: number;
  userEmail?: string;
  remoteData?: TasksData;
  error?: string;
}

export interface GasSyncMetaResponse {
  ok: boolean;
  fileId?: string | null;
  modifiedTimeMs?: number;
  userEmail?: string;
  error?: string;
}

export type GasSyncStatus = 'idle' | 'loading' | 'syncing' | 'synced' | 'error';

export interface GasServerRunner {
  withSuccessHandler: <T>(cb: (res: T) => void) => GasServerRunner;
  withFailureHandler: (cb: (err: unknown) => void) => GasServerRunner;
  loadTasksData: () => void;
  saveTasksData: (payloadJson: string, expectedModifiedTimeMs: number) => void;
  getDriveSyncMeta: () => void;
}

declare global {
  interface Window {
    google?: {
      script?: {
        run?: GasServerRunner;
      };
    };
  }
}
