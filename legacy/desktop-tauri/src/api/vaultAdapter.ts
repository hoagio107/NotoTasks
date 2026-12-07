import { invoke, isTauri } from '@tauri-apps/api/core';
import { appLocalDataDir, join } from '@tauri-apps/api/path';
import { open } from '@tauri-apps/plugin-dialog';
import { getAccountPrefix, getActiveAccountSyncDir, getDbKey } from './db/helpers';

export async function registerVaultDirectoryScope(path: string): Promise<void> {
  if (!isTauri() || !path) return;
  try {
    await invoke('register_vault_directory', { path });
  } catch (err) {
    console.warn('[vaultAdapter] Failed to register vault directory scope:', err);
  }
}

export async function pickVaultDirectory(title: string): Promise<string | null> {
  if (!isTauri()) return null;
  const selected = await open({
    directory: true,
    multiple: false,
    title,
  });
  return typeof selected === 'string' && selected.trim() ? selected : null;
}

export async function migrateWorkspaceToVaultDirectory(targetDir: string): Promise<void> {
  if (!isTauri()) return;
  const activeSyncDir = getActiveAccountSyncDir();
  let sourceDir: string;

  if (activeSyncDir) {
    sourceDir = activeSyncDir;
  } else {
    const storedDir = window.localStorage.getItem(getDbKey('localnote-data-dir'));
    const baseDir = storedDir && storedDir !== 'Default' ? storedDir : await appLocalDataDir();
    const prefix = getAccountPrefix();
    const workspaceName = prefix === 'local' ? 'MyNotes' : `MyNotes_${prefix}`;
    sourceDir = await join(baseDir, workspaceName);
  }

  await invoke('migrate_vault_directory', {
    sourceDir,
    targetDir,
  });
}

