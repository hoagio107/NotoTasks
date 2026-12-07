import { join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { mkdir, readDir, readTextFile, remove, rename } from '@tauri-apps/plugin-fs';
import { atomicWriteTextFile, ensureDbDirs, exists } from './helpers';
import type { FileNode } from './types';

const ROOT_SYSTEM_ITEMS = new Set([
  '.localnote',
  'attachments',
  'templates',
  'task',
  'diary',
  '.DS_Store',
  'images',
  'videos',
  'audios',
  'files',
]);

async function readFolderMetaIfPresent(
  entryPath: string,
  relPath: string,
): Promise<FileNode['meta']> {
  try {
    const metaPath = await join(entryPath, 'meta.json');
    if (!(await exists(metaPath))) return undefined;
    const metaContent = await readTextFile(metaPath);
    return JSON.parse(metaContent) as FileNode['meta'];
  } catch (err) {
    console.warn(`[db/notes] Failed to read folder meta for ${relPath}:`, err);
    return undefined;
  }
}

function compareFileNodes(a: FileNode, b: FileNode): number {
  if (a.isDir && !b.isDir) return -1;
  if (!a.isDir && b.isDir) return 1;
  return a.name.localeCompare(b.name);
}

export const noteFoldersSlice = {
  async getFolderTree(subPath: string = ''): Promise<FileNode[]> {
    if (!isTauri()) return [];

    const { notesDir } = await ensureDbDirs();
    const targetDir = subPath ? await join(notesDir, subPath) : notesDir;
    if (!(await exists(targetDir))) return [];

    const buildTree = async (
      dirPath: string,
      relativePath: string,
      isRoot: boolean,
    ): Promise<FileNode[]> => {
      const nodes: FileNode[] = [];
      const entries = await readDir(dirPath);
      for (const entry of entries) {
        if (!entry.name || (isRoot && ROOT_SYSTEM_ITEMS.has(entry.name))) continue;
        const entryPath = await join(dirPath, entry.name);
        const relPath = relativePath ? `${relativePath}/${entry.name}` : entry.name;

        if (entry.isDirectory) {
          const children = await buildTree(entryPath, relPath, false);
          const meta = await readFolderMetaIfPresent(entryPath, relPath);
          nodes.push({ name: entry.name, path: relPath, isDir: true, children, meta });
        } else if (entry.name.startsWith('note-') && entry.name.endsWith('.json')) {
          const noteId = entry.name.slice('note-'.length, -'.json'.length);
          nodes.push({ name: entry.name, path: relPath, isDir: false, noteId });
        }
      }

      nodes.sort(compareFileNodes);
      return nodes;
    };

    return buildTree(targetDir, subPath, !subPath);
  },

  async deleteItem(relativePath: string, isDir: boolean): Promise<void> {
    if (!isTauri()) return;
    const { notesDir } = await ensureDbDirs();
    const target = await join(notesDir, relativePath);
    if (await exists(target)) {
      await remove(target, { recursive: isDir });
    }
  },

  async renameItem(relativePath: string, newName: string): Promise<void> {
    if (!isTauri()) return;
    const { notesDir } = await ensureDbDirs();
    const oldTarget = await join(notesDir, relativePath);
    const parts = relativePath.split(/[\\/]/);
    parts.pop();
    parts.push(newName);
    const newTarget = await join(notesDir, parts.join('/'));
    if (await exists(oldTarget)) {
      await rename(oldTarget, newTarget);
    }
  },

  async moveItem(relativePath: string, targetParentPath: string): Promise<void> {
    if (!isTauri()) return;
    const { notesDir } = await ensureDbDirs();
    const oldTarget = await join(notesDir, relativePath);
    const fileName = relativePath.split(/[\\/]/).pop();
    if (!fileName) return;
    const newTarget = targetParentPath
      ? await join(notesDir, targetParentPath, fileName)
      : await join(notesDir, fileName);
    if (await exists(oldTarget)) {
      await rename(oldTarget, newTarget);
    }
  },

  async moveNoteFile(noteId: string, oldNotebookId: string, newNotebookId: string): Promise<void> {
    if (!isTauri()) return;
    const { notebooksDir } = await ensureDbDirs();

    const oldTargetDir =
      oldNotebookId && oldNotebookId !== 'default'
        ? await join(notebooksDir, oldNotebookId)
        : notebooksDir;
    const oldNotePath = await join(oldTargetDir, `note-${noteId}.json`);

    const newTargetDir =
      newNotebookId && newNotebookId !== 'default'
        ? await join(notebooksDir, newNotebookId)
        : notebooksDir;
    if (!(await exists(newTargetDir))) {
      await mkdir(newTargetDir, { recursive: true });
    }
    const newNotePath = await join(newTargetDir, `note-${noteId}.json`);

    if (oldNotePath !== newNotePath && (await exists(oldNotePath))) {
      await rename(oldNotePath, newNotePath);
    }
  },

  async createFolder(parentPath: string, name: string, meta?: unknown): Promise<void> {
    if (!isTauri()) return;
    const { notesDir } = await ensureDbDirs();
    const target = parentPath ? await join(notesDir, parentPath, name) : await join(notesDir, name);
    if (!(await exists(target))) {
      await mkdir(target, { recursive: true });
    }
    if (meta && typeof meta === 'object' && Object.keys(meta).length > 0) {
      const metaPath = await join(target, 'meta.json');
      await atomicWriteTextFile(metaPath, JSON.stringify(meta, null, 2));
    }
  },

  async updateFolderMeta(relativePath: string, meta: unknown): Promise<void> {
    if (!isTauri()) return;
    const { notesDir } = await ensureDbDirs();
    const target = await join(notesDir, relativePath);
    if (await exists(target)) {
      const metaPath = await join(target, 'meta.json');
      await atomicWriteTextFile(metaPath, JSON.stringify(meta, null, 2));
    }
  },
};
