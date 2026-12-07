/**
 * db/diary.ts
 *
 * Database operations for Diary entries.
 */
import { join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { readTextFile, remove } from '@tauri-apps/plugin-fs';
import { ensureDbDirs, atomicWriteTextFile, exists, idb, getDbKey } from './helpers';
import type { DiaryIndexData } from './types';

export const diarySlice = {
  async getDiaryIndex(): Promise<DiaryIndexData> {
    if (!isTauri()) {
      const content = await idb.get(getDbKey('localnote-diary-index'));
      if (content) return JSON.parse(JSON.stringify(content)) as DiaryIndexData;
      return { diaries: [], lastSync: 0 };
    }
    try {
      const { diaryIndexPath } = await ensureDbDirs();
      if (await exists(diaryIndexPath)) {
        const contentStr = await readTextFile(diaryIndexPath);
        return JSON.parse(contentStr) as DiaryIndexData;
      }
    } catch (err) {
      console.warn('[db/diary] Failed to read diary index:', err);
    }
    return { diaries: [], lastSync: 0 };
  },

  async saveDiaryIndex(index: DiaryIndexData): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey('localnote-diary-index'), JSON.parse(JSON.stringify(index)));
      return;
    }
    try {
      const { diaryIndexPath } = await ensureDbDirs();
      await atomicWriteTextFile(diaryIndexPath, JSON.stringify(index, null, 2));
    } catch (err) {
      console.warn('[db/diary] Failed to save diary index:', err);
    }
  },

  async getDiaryContent(id: string): Promise<unknown[]> {
    if (!isTauri()) {
      const content = await idb.get(getDbKey(`localnote-diary-${id}`));
      if (content) return JSON.parse(JSON.stringify(content)) as unknown[];
      return [];
    }
    try {
      const { diaryDir } = await ensureDbDirs();
      const filePath = await join(diaryDir, `${id}.json`);
      if (await exists(filePath)) {
        const contentStr = await readTextFile(filePath);
        return JSON.parse(contentStr) as unknown[];
      }
    } catch (err) {
      console.warn(`[db/diary] Failed to read diary content for ${id}:`, err);
    }
    return [];
  },

  async saveDiaryContent(id: string, content: unknown = []): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey(`localnote-diary-${id}`), JSON.parse(JSON.stringify(content)));
      return;
    }
    try {
      const { diaryDir } = await ensureDbDirs();
      const filePath = await join(diaryDir, `${id}.json`);
      await atomicWriteTextFile(filePath, JSON.stringify(content));
    } catch (err) {
      console.warn(`[db/diary] Failed to save diary content for ${id}:`, err);
    }
  },

  async deleteDiaryContent(id: string): Promise<void> {
    if (!isTauri()) {
      await idb.del(getDbKey(`localnote-diary-${id}`));
      return;
    }
    try {
      const { diaryDir } = await ensureDbDirs();
      const filePath = await join(diaryDir, `${id}.json`);
      if (await exists(filePath)) {
        await remove(filePath);
      }
    } catch (err) {
      console.warn(`[db/diary] Failed to delete diary content for ${id}:`, err);
    }
  },
};
