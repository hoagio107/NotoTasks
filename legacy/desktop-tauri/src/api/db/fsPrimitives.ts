import {
  writeTextFile,
  exists as tauriExists,
  rename,
  remove,
} from '@tauri-apps/plugin-fs';
import { generateId } from '@notoplus/core';
import * as idb from 'idb-keyval';

export { idb };

export function getAccountPrefix(): string {
  try {
    const authDataStr = localStorage.getItem('notoplus-auth-storage');
    if (authDataStr) {
      const authData = JSON.parse(authDataStr) as { state?: { activeAccountId?: string } };
      if (authData?.state?.activeAccountId) {
        return authData.state.activeAccountId;
      }
    }
  } catch (err) {
    console.warn('[db/helpers] Failed to parse active account prefix:', err);
  }
  return 'local';
}

export function getActiveAccountSyncDir(): string | null {
  try {
    const raw = localStorage.getItem('notoplus-auth-storage');
    if (!raw) return null;
    const data = JSON.parse(raw) as {
      state?: {
        activeAccountId?: string;
        accounts?: Array<{ id: string; syncDir?: string }>;
      };
    };
    const state = data.state;
    if (state?.activeAccountId && state?.accounts) {
      const activeAccount = state.accounts.find((a) => a.id === state.activeAccountId);
      return activeAccount?.syncDir || null;
    }
  } catch (err) {
    console.warn('[db/helpers] Failed to resolve active account syncDir:', err);
  }
  return null;
}

export function getDbKey(baseKey: string): string {
  const prefix = getAccountPrefix();
  return prefix === 'local' ? baseKey : `${baseKey}-${prefix}`;
}

const RENAME_RETRY_DELAYS_MS = [40, 100, 250] as const;
const writeQueuesByPath = new Map<string, Promise<void>>();

function delayMs(durationMs: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, durationMs));
}

async function performAtomicWrite(filePath: string, contents: string): Promise<void> {
  const tmpPath = `${filePath}.${generateId()}.tmp`;
  await writeTextFile(tmpPath, contents);

  let lastError: unknown;
  for (let attempt = 0; attempt <= RENAME_RETRY_DELAYS_MS.length; attempt += 1) {
    try {
      await rename(tmpPath, filePath);
      return;
    } catch (err) {
      lastError = err;
      if (attempt < RENAME_RETRY_DELAYS_MS.length) {
        await delayMs(RENAME_RETRY_DELAYS_MS[attempt]);
      }
    }
  }

  try {
    await remove(tmpPath);
  } catch (cleanupErr) {
    console.warn(`[db/helpers] Failed to clean up temp file ${tmpPath}:`, cleanupErr);
  }
  throw lastError;
}

export async function atomicWriteTextFile(filePath: string, contents: string): Promise<void> {
  const previous = writeQueuesByPath.get(filePath) ?? Promise.resolve();
  const current = previous
    .catch(() => undefined)
    .then(() => performAtomicWrite(filePath, contents));
  writeQueuesByPath.set(filePath, current);

  try {
    await current;
  } finally {
    if (writeQueuesByPath.get(filePath) === current) {
      writeQueuesByPath.delete(filePath);
    }
  }
}

export async function exists(path: string): Promise<boolean> {
  try {
    return await tauriExists(path);
  } catch (err) {
    console.warn(`[db/helpers] exists(${path}) check failed:`, err);
    return false;
  }
}

export const generateThumbnail = async (file: File): Promise<Blob | null> => {
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.onload = (e) => {
      const img = new Image();
      img.onload = () => {
        const canvas = document.createElement('canvas');
        const maxDim = 400;
        let width = img.width;
        let height = img.height;
        if (width > height && width > maxDim) {
          height *= maxDim / width;
          width = maxDim;
        } else if (height >= width && height > maxDim) {
          width *= maxDim / height;
          height = maxDim;
        }
        canvas.width = width;
        canvas.height = height;
        const ctx = canvas.getContext('2d');
        if (ctx) {
          ctx.drawImage(img, 0, 0, width, height);
          canvas.toBlob((blob) => resolve(blob), 'image/webp', 0.8);
        } else {
          resolve(null);
        }
      };
      img.onerror = () => resolve(null);
      img.src = e.target?.result as string;
    };
    reader.onerror = () => resolve(null);
    reader.readAsDataURL(file);
  });
};
