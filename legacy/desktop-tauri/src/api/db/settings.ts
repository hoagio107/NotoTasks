/**
 * db/settings.ts
 *
 * Database operations for Settings and Custom Assets.
 */
import { join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { readTextFile } from '@tauri-apps/plugin-fs';
import { ensureDbDirs, atomicWriteTextFile, exists, idb, getDbKey } from './helpers';
import type { notesSlice } from './notes';

type SettingsContext = Pick<typeof notesSlice, 'getIndex'>;

export const settingsSlice = {
  async getCustomAssets(type: 'symbols' | 'emojis' | 'icons'): Promise<string[]> {
    if (!isTauri()) {
      const content = await idb.get(getDbKey(`localnote-custom-${type}`));
      return (content as string[]) || [];
    }
    try {
      const { systemDir } = await ensureDbDirs();
      const filePath = await join(systemDir, `custom-${type}.json`);
      if (await exists(filePath)) {
        const contentStr = await readTextFile(filePath);
        return JSON.parse(contentStr) as string[];
      }
    } catch (err) {
      console.warn(`[db/settings] Failed to read custom-${type}:`, err);
    }
    return [];
  },

  async saveCustomAssets(type: 'symbols' | 'emojis' | 'icons', assets: string[]): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey(`localnote-custom-${type}`), JSON.parse(JSON.stringify(assets)));
      return;
    }
    try {
      const { systemDir } = await ensureDbDirs();
      const filePath = await join(systemDir, `custom-${type}.json`);
      await atomicWriteTextFile(filePath, JSON.stringify(assets, null, 2));
    } catch (err) {
      console.warn(`[db/settings] Failed to save custom-${type}:`, err);
    }
  },

  async searchNotesAndNotebooks(
    this: SettingsContext,
    keyword: string,
  ): Promise<Array<{ id: string; name: string; type: 'note' | 'notebook'; notebookId?: string }>> {
    const index = await this.getIndex();
    const query = keyword.toLowerCase();

    const notebooks = index.notebooks
      .filter((nb) => nb.name.toLowerCase().includes(query))
      .map((nb) => ({ id: nb.id, name: nb.name, type: 'notebook' as const }));

    const notes = index.notes
      .filter((n) => !n.isTrashed && n.title.toLowerCase().includes(query))
      .map((n) => ({
        id: n.id,
        name: n.title || 'Untitled',
        type: 'note' as const,
        notebookId: n.notebookId,
      }));

    return [...notebooks, ...notes].slice(0, 15);
  },

  async getSettings(): Promise<unknown> {
    if (!isTauri()) {
      const content = await idb.get(getDbKey('localnote-settings'));
      return content || {};
    }
    try {
      const { systemDir } = await ensureDbDirs();
      const filePath = await join(systemDir, 'settings.json');
      if (await exists(filePath)) {
        const contentStr = await readTextFile(filePath);
        return JSON.parse(contentStr);
      }
    } catch (err) {
      console.warn('[db/settings] Failed to read settings.json:', err);
    }
    return {};
  },

  async saveSettings(settings: unknown): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey('localnote-settings'), JSON.parse(JSON.stringify(settings)));
      return;
    }
    try {
      const { systemDir } = await ensureDbDirs();
      const filePath = await join(systemDir, 'settings.json');
      await atomicWriteTextFile(filePath, JSON.stringify(settings, null, 2));
    } catch (err) {
      console.warn('[db/settings] Failed to save settings.json:', err);
    }
  },
};
