/**
 * db/templates.ts
 *
 * Database operations for Note Templates.
 */
import { join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { readTextFile, mkdir, remove } from '@tauri-apps/plugin-fs';
import { ensureDbDirs, atomicWriteTextFile, exists, idb } from './helpers';

export const templatesSlice = {
  async getTemplateContent(templateId: string): Promise<unknown> {
    if (!isTauri()) {
      const content = await idb.get(`template-${templateId}`);
      if (content !== undefined) return content;
      const noteContent = await idb.get(`note-${templateId}`);
      return noteContent ?? null;
    }
    try {
      const { templatesDir, notebooksDir } = await ensureDbDirs();
      const templatePath = await join(templatesDir, `template-${templateId}.json`);
      if (await exists(templatePath)) {
        const content = await readTextFile(templatePath);
        return JSON.parse(content);
      }
      const notePath = await join(notebooksDir, `note-${templateId}.json`);
      if (await exists(notePath)) {
        const content = await readTextFile(notePath);
        return JSON.parse(content);
      }
    } catch (err) {
      console.warn(`[db/templates] Failed to load template ${templateId}:`, err);
    }
    return null;
  },

  async saveTemplateContent(templateId: string, content: unknown): Promise<void> {
    if (!isTauri()) {
      await idb.set(`template-${templateId}`, JSON.parse(JSON.stringify(content)));
      return;
    }
    try {
      const { templatesDir } = await ensureDbDirs();
      if (!(await exists(templatesDir))) {
        await mkdir(templatesDir, { recursive: true });
      }
      const templatePath = await join(templatesDir, `template-${templateId}.json`);
      await atomicWriteTextFile(templatePath, JSON.stringify(content));
    } catch (err) {
      console.warn(`[db/templates] Failed to save template ${templateId}:`, err);
    }
  },

  async deleteTemplateContent(templateId: string): Promise<void> {
    if (!isTauri()) {
      await idb.del(`template-${templateId}`);
      return;
    }
    try {
      const { templatesDir } = await ensureDbDirs();
      const templatePath = await join(templatesDir, `template-${templateId}.json`);
      if (await exists(templatePath)) {
        await remove(templatePath);
      }
    } catch (err) {
      console.warn(`[db/templates] Failed to delete template ${templateId}:`, err);
    }
  },
};
