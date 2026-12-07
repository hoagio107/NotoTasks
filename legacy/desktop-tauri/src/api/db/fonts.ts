/**
 * db/fonts.ts
 *
 * Database operations for Custom Fonts.
 */
import { join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { writeFile, readDir, readFile, remove } from '@tauri-apps/plugin-fs';
import { ensureDbDirs, exists, idb, getDbKey } from './helpers';

const FONTS_DB_KEY = 'localnote-fonts';

export const fontsSlice = {
  async getCustomFonts(): Promise<{ name: string; data: Uint8Array }[]> {
    if (!isTauri()) {
      const fonts = (await idb.get<{ name: string; data: Uint8Array }[]>(getDbKey(FONTS_DB_KEY))) ?? [];
      return fonts;
    }
    const { fontsDir } = await ensureDbDirs();
    const entries = await readDir(fontsDir);
    const fonts = [];

    for (const entry of entries) {
      if (entry.isFile && entry.name) {
        const filePath = await join(fontsDir, entry.name);
        const data = await readFile(filePath);
        fonts.push({
          name: entry.name,
          data,
        });
      }
    }

    return fonts;
  },

  async saveFont(fileName: string, data: Uint8Array): Promise<void> {
    if (!isTauri()) {
      const fonts = (await idb.get<{ name: string; data: Uint8Array }[]>(getDbKey(FONTS_DB_KEY))) ?? [];
      const existingIdx = fonts.findIndex((f) => f.name === fileName);
      if (existingIdx !== -1) {
        fonts[existingIdx].data = data;
      } else {
        fonts.push({ name: fileName, data });
      }
      await idb.set(getDbKey(FONTS_DB_KEY), fonts);
      return;
    }
    const { fontsDir } = await ensureDbDirs();
    const filePath = await join(fontsDir, fileName);
    await writeFile(filePath, data);
  },

  async deleteFont(fileName: string): Promise<void> {
    if (!isTauri()) {
      let fonts = (await idb.get<{ name: string; data: Uint8Array }[]>(getDbKey(FONTS_DB_KEY))) ?? [];
      fonts = fonts.filter((f) => f.name !== fileName);
      await idb.set(getDbKey(FONTS_DB_KEY), fonts);
      return;
    }
    const { fontsDir } = await ensureDbDirs();
    const filePath = await join(fontsDir, fileName);
    if (await exists(filePath)) {
      await remove(filePath);
    }
  },

  // Media Management Methods
};

