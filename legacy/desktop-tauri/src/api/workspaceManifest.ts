import { invoke, isTauri } from '@tauri-apps/api/core';
import { join } from '@tauri-apps/api/path';
import { ensureDbDirs } from './db/dbDirs';
import { useDesktopLocaleStore } from '@/i18n';
import { useAuthStore } from '@/stores/useAuthStore';
import { getStoredThemePreference } from '@/utils/themeDom';

interface ActiveWorkspaceManifestPayload {
  accountId: string;
  accountName: string;
  workspaceDir: string;
  tasksPath: string;
  theme: string;
  locale: string;
  updatedAt: number;
}

export async function syncActiveWorkspaceManifest(): Promise<void> {
  if (!isTauri()) return;
  try {
    const dirs = await ensureDbDirs();
    if (!dirs.taskDir) return;
    const tasksPath = await join(dirs.taskDir, 'tasks.json');
    const authState = useAuthStore.getState();
    const activeAccount = authState.accounts.find((acc) => acc.id === authState.activeAccountId);

    const manifest: ActiveWorkspaceManifestPayload = {
      accountId: activeAccount?.id ?? authState.activeAccountId ?? 'local',
      accountName: activeAccount?.name ?? 'Local Workspace',
      workspaceDir: dirs.workspaceDir,
      tasksPath,
      theme: getStoredThemePreference(),
      locale: useDesktopLocaleStore.getState().locale,
      updatedAt: Date.now(),
    };

    await invoke('write_active_workspace_manifest', { manifest });
  } catch (err) {
    console.warn('[workspaceManifest] Failed syncing active workspace manifest:', err);
  }
}
