/**
 * db/backups.ts
 *
 * Database operations for Backups.
 */
import { join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { readTextFile, readDir, remove } from '@tauri-apps/plugin-fs';
import { ensureDbDirs, atomicWriteTextFile, exists } from './helpers';
import type { notesSlice } from './notes';

type BackupsContext = Pick<typeof notesSlice, 'getNoteContent' | 'saveNoteContent'>;

export const backupsSlice = {
  async createBackup(
    this: BackupsContext,
    noteId: string,
    knownNotebookId?: string,
  ): Promise<string | null> {
    if (!isTauri()) return null;
    try {
      const content = await this.getNoteContent(noteId, knownNotebookId);
      if (!content) return null;

      const { backupsDir } = await ensureDbDirs();
      const timestamp = Date.now();
      const backupFileName = `note-${noteId}-${timestamp}.json`;
      const backupPath = await join(backupsDir, backupFileName);

      await atomicWriteTextFile(backupPath, JSON.stringify(content));
      return backupFileName;
    } catch (err) {
      console.warn(`[db/backups] Failed to create backup for ${noteId}:`, err);
      return null;
    }
  },

  async getBackups(noteId: string): Promise<{ fileName: string; timestamp: number }[]> {
    if (!isTauri()) return [];
    try {
      const { backupsDir } = await ensureDbDirs();
      const entries = await readDir(backupsDir);
      const prefix = `note-${noteId}-`;

      return entries
        .filter(
          (entry) =>
            entry.isFile &&
            Boolean(entry.name) &&
            entry.name.startsWith(prefix) &&
            entry.name.endsWith('.json'),
        )
        .map((entry) => {
          const fileName = entry.name as string;
          const timestampStr = fileName.slice(prefix.length, -'.json'.length);
          const parsed = Number.parseInt(timestampStr, 10);
          return {
            fileName,
            timestamp: Number.isFinite(parsed) ? parsed : 0,
          };
        })
        .sort((a, b) => b.timestamp - a.timestamp);
    } catch (err) {
      console.warn(`[db/backups] Failed to list backups for ${noteId}:`, err);
      return [];
    }
  },

  async restoreBackup(
    this: BackupsContext,
    noteId: string,
    backupFileName: string,
    knownNotebookId?: string,
  ): Promise<boolean> {
    if (!isTauri()) return false;
    try {
      const { backupsDir } = await ensureDbDirs();
      const backupPath = await join(backupsDir, backupFileName);

      if (await exists(backupPath)) {
        const contentStr = await readTextFile(backupPath);
        const content: unknown = JSON.parse(contentStr);
        await this.saveNoteContent(noteId, content, knownNotebookId);
        return true;
      }
      return false;
    } catch (err) {
      console.warn(`[db/backups] Failed to restore backup ${backupFileName}:`, err);
      return false;
    }
  },

  async deleteBackup(backupFileName: string): Promise<void> {
    if (!isTauri()) return;
    try {
      const { backupsDir } = await ensureDbDirs();
      const backupPath = await join(backupsDir, backupFileName);
      if (await exists(backupPath)) {
        await remove(backupPath);
      }
    } catch (err) {
      console.warn(`[db/backups] Failed to delete backup ${backupFileName}:`, err);
    }
  },

  async getBackupContent(backupFileName: string): Promise<unknown | null> {
    if (!isTauri()) return null;
    try {
      const { backupsDir } = await ensureDbDirs();
      const backupPath = await join(backupsDir, backupFileName);
      if (await exists(backupPath)) {
        const contentStr = await readTextFile(backupPath);
        return JSON.parse(contentStr);
      }
      return null;
    } catch (err) {
      console.warn(`[db/backups] Failed to read backup ${backupFileName}:`, err);
      return null;
    }
  },
};
