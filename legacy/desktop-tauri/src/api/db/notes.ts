/**
 * db/notes.ts
 *
 * Database operations for Notes, Index, Links, Folders, and Tab Groups.
 */
import { appLocalDataDir, join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { mkdir, readTextFile, remove } from '@tauri-apps/plugin-fs';
import {
  atomicWriteTextFile,
  ensureDbDirs,
  exists,
  getAccountPrefix,
  getActiveAccountSyncDir,
  getDbKey,
  idb,
  invalidateDbDirsCache,
} from './helpers';
import { noteFoldersSlice } from './noteFolders';
import type { IndexData, LinksIndex, SavedTabGroup } from './types';

async function resolveNoteRelativeFolder(
  noteId: string,
  indexPath: string,
  knownNotebookId?: string,
): Promise<string> {
  if (knownNotebookId !== undefined) {
    return knownNotebookId && knownNotebookId !== 'default' ? knownNotebookId : '';
  }
  try {
    const idxStr = await readTextFile(indexPath);
    const idx = JSON.parse(idxStr) as IndexData;
    const note =
      idx.notes.find((n) => n.id === noteId) ??
      idx.templates?.find((t) => t.id === noteId);
    if (note?.notebookId && note.notebookId !== 'default') {
      return note.notebookId;
    }
  } catch (err) {
    console.warn(`[db/notes] Failed to resolve folder for note ${noteId} from index:`, err);
  }
  return '';
}

export const notesSlice = {
  ...noteFoldersSlice,

  async resetDatabase(): Promise<void> {
    invalidateDbDirsCache();
    if (!isTauri()) {
      await idb.clear();
      return;
    }
    const syncDir = getActiveAccountSyncDir();
    let workspaceDir: string;
    if (syncDir) {
      workspaceDir = syncDir;
    } else {
      const storedDir = localStorage.getItem(getDbKey('localnote-data-dir'));
      const baseDir = storedDir && storedDir !== 'Default' ? storedDir : await appLocalDataDir();
      const prefix = getAccountPrefix();
      const workspaceName = prefix === 'local' ? 'MyNotes' : `MyNotes_${prefix}`;
      workspaceDir = await join(baseDir, workspaceName);
    }

    if (await exists(workspaceDir)) {
      await remove(workspaceDir, { recursive: true });
    }
    invalidateDbDirsCache();
  },

  async getIndex(): Promise<IndexData> {
    if (!isTauri()) {
      await ensureDbDirs();
      const content = await idb.get(getDbKey('localnote-index'));
      return content as IndexData;
    }
    const { indexPath } = await ensureDbDirs();
    const content = await readTextFile(indexPath);
    const data = JSON.parse(content) as IndexData;
    data.templates ??= [];
    return data;
  },

  async getLinksIndex(): Promise<LinksIndex> {
    if (!isTauri()) {
      const content = await idb.get(getDbKey('localnote-links'));
      return (content as LinksIndex) || {};
    }
    const { linksPath } = await ensureDbDirs();
    if (await exists(linksPath)) {
      try {
        const content = await readTextFile(linksPath);
        return JSON.parse(content) as LinksIndex;
      } catch (err) {
        console.warn('[db/notes] Failed to read links index:', err);
      }
    }
    return {};
  },

  async saveLinksIndex(data: LinksIndex): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey('localnote-links'), JSON.parse(JSON.stringify(data)));
      return;
    }
    const { linksPath } = await ensureDbDirs();
    await atomicWriteTextFile(linksPath, JSON.stringify(data, null, 2));
  },

  async getSavedTabGroups(): Promise<SavedTabGroup[]> {
    if (!isTauri()) {
      const content = await idb.get(getDbKey('localnote-tab-groups'));
      return (content as SavedTabGroup[]) || [];
    }
    const { systemDir } = await ensureDbDirs();
    const wsPath = await join(systemDir, 'tab-groups.json');
    if (await exists(wsPath)) {
      try {
        const content = await readTextFile(wsPath);
        return JSON.parse(content) as SavedTabGroup[];
      } catch (err) {
        console.warn('[db/notes] Failed to read saved tab groups:', err);
      }
    }
    return [];
  },

  async saveSavedTabGroups(groups: SavedTabGroup[]): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey('localnote-tab-groups'), JSON.parse(JSON.stringify(groups)));
      return;
    }
    const { systemDir } = await ensureDbDirs();
    const wsPath = await join(systemDir, 'tab-groups.json');
    await atomicWriteTextFile(wsPath, JSON.stringify(groups, null, 2));
  },

  async getComments(): Promise<unknown[]> {
    if (!isTauri()) {
      const content = await idb.get(getDbKey('localnote-comments'));
      return (content as unknown[]) || [];
    }
    const { commentsPath } = await ensureDbDirs();
    if (await exists(commentsPath)) {
      try {
        const content = await readTextFile(commentsPath);
        return JSON.parse(content) as unknown[];
      } catch (err) {
        console.warn('[db/notes] Failed to read comments:', err);
      }
    }
    return [];
  },

  async saveComments(comments: unknown[]): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey('localnote-comments'), JSON.parse(JSON.stringify(comments)));
      return;
    }
    const { commentsPath } = await ensureDbDirs();
    await atomicWriteTextFile(commentsPath, JSON.stringify(comments, null, 2));
  },

  async saveIndex(data: IndexData): Promise<void> {
    if (!isTauri()) {
      await idb.set(getDbKey('localnote-index'), JSON.parse(JSON.stringify(data)));
      return;
    }
    const { indexPath } = await ensureDbDirs();
    await atomicWriteTextFile(indexPath, JSON.stringify(data, null, 2));
  },

  async getNoteContent(noteId: string, knownNotebookId?: string): Promise<unknown> {
    if (!isTauri()) {
      const content = await idb.get(`note-${noteId}`);
      if (content !== undefined) return content;
      const legacyTemplate = await idb.get(`template-${noteId}`);
      return legacyTemplate ?? null;
    }
    const { notebooksDir, templatesDir, indexPath } = await ensureDbDirs();
    const relativePath = await resolveNoteRelativeFolder(noteId, indexPath, knownNotebookId);
    const targetDir = relativePath ? await join(notebooksDir, relativePath) : notebooksDir;
    const notePath = await join(targetDir, `note-${noteId}.json`);

    if (await exists(notePath)) {
      const content = await readTextFile(notePath);
      return JSON.parse(content);
    }

    const legacyTemplatePath = await join(templatesDir, `template-${noteId}.json`);
    if (await exists(legacyTemplatePath)) {
      const content = await readTextFile(legacyTemplatePath);
      return JSON.parse(content);
    }
    return null;
  },

  async saveNoteContent(
    noteId: string,
    content: unknown,
    knownNotebookId?: string,
  ): Promise<void> {
    if (!isTauri()) {
      await idb.set(`note-${noteId}`, JSON.parse(JSON.stringify(content)));
      return;
    }
    const { notebooksDir, indexPath } = await ensureDbDirs();
    const relativePath = await resolveNoteRelativeFolder(noteId, indexPath, knownNotebookId);
    const targetDir = relativePath ? await join(notebooksDir, relativePath) : notebooksDir;
    if (!(await exists(targetDir))) {
      await mkdir(targetDir, { recursive: true });
    }

    const notePath = await join(targetDir, `note-${noteId}.json`);
    await atomicWriteTextFile(notePath, JSON.stringify(content));
  },

  async deleteNoteContent(noteId: string, knownNotebookId?: string): Promise<void> {
    if (!isTauri()) {
      await idb.del(`note-${noteId}`);
      await idb.del(`template-${noteId}`);
      return;
    }
    const { notebooksDir, templatesDir, indexPath } = await ensureDbDirs();
    const relativePath = await resolveNoteRelativeFolder(noteId, indexPath, knownNotebookId);
    const targetDir = relativePath ? await join(notebooksDir, relativePath) : notebooksDir;
    const notePath = await join(targetDir, `note-${noteId}.json`);

    if (await exists(notePath)) {
      await remove(notePath);
    }
    const legacyTemplatePath = await join(templatesDir, `template-${noteId}.json`);
    if (await exists(legacyTemplatePath)) {
      await remove(legacyTemplatePath);
    }
  },
};
