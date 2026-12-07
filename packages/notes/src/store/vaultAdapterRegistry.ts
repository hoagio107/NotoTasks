import type { IVaultStorageAdapter } from '../types';

let activeVaultAdapter: IVaultStorageAdapter | null = null;

export function registerVaultStorageAdapter(adapter: IVaultStorageAdapter): void {
  activeVaultAdapter = adapter;
}

export function getVaultStorageAdapter(): IVaultStorageAdapter {
  if (!activeVaultAdapter) {
    throw new Error(
      '[NotoNotes] Vault storage adapter not registered. Call registerVaultStorageAdapter() at app startup.',
    );
  }
  return activeVaultAdapter;
}

export function hasVaultStorageAdapter(): boolean {
  return activeVaultAdapter !== null;
}

export function safeParseJson<T>(raw: string | null, fallback: T): T {
  if (!raw) return fallback;
  try {
    return JSON.parse(raw) as T;
  } catch (err) {
    console.warn('[NotoNotes] Failed to parse vault JSON, using fallback:', err);
    return fallback;
  }
}
