import { appLocalDataDir, join } from '@tauri-apps/api/path';
import { isTauri } from '@tauri-apps/api/core';
import { mkdir, readDir, rename } from '@tauri-apps/plugin-fs';
import { generateId } from '@notoplus/core';
import {
  atomicWriteTextFile,
  exists,
  getAccountPrefix,
  getActiveAccountSyncDir,
  getDbKey,
  idb,
} from './fsPrimitives';
import type { DiaryIndexData, IndexData } from './types';
import { WELCOME_NOTE_BLOCKS } from './welcomeNoteData';

export interface DbDirs {
  workspaceDir: string;
  notesDir: string;
  notebooksDir: string;
  fontsDir: string;
  mediaDir: string;
  attachmentsDir: string;
  backupsDir: string;
  templatesDir: string;
  taskDir: string;
  diaryDir: string;
  tagsPath: string;
  linksPath: string;
  indexPath: string;
  diaryIndexPath: string;
  systemDir: string;
  ringDir: string;
  iconsDir: string;
  commentsPath: string;
}

let cachedDirsKey: string | null = null;
let cachedDirsPromise: Promise<DbDirs> | null = null;

export function invalidateDbDirsCache(): void {
  cachedDirsKey = null;
  cachedDirsPromise = null;
}

function computeDbDirsCacheKey(): string {
  const prefix = getAccountPrefix();
  if (!isTauri()) {
    return `web::${prefix}`;
  }
  const storedDir = localStorage.getItem(getDbKey('localnote-data-dir')) ?? 'Default';
  const syncDir = getActiveAccountSyncDir() ?? '';
  return `tauri::${prefix}::${storedDir}::${syncDir}`;
}

async function tryMigratePath(oldPath: string, newPath: string): Promise<void> {
  if (oldPath === newPath) return;
  if (!(await exists(oldPath))) return;
  try {
    await rename(oldPath, newPath);
  } catch (err) {
    console.warn(`[db/helpers] Legacy migration skipped (${oldPath} -> ${newPath}):`, err);
  }
}

async function migrateWorkspaceRootEntries(workspaceDir: string, notesDir: string): Promise<void> {
  try {
    const entries = await readDir(workspaceDir);
    const systemItems = new Set([
      '.localnote',
      'attachments',
      'templates',
      'task',
      'diary',
      'Workspace',
      '.DS_Store',
    ]);
    const uuidRegex = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
    for (const entry of entries) {
      if (!entry.name || systemItems.has(entry.name)) continue;
      const isLegacyFolder = entry.isDirectory && !uuidRegex.test(entry.name);
      const isLegacyNote =
        !entry.isDirectory && entry.name.startsWith('note-') && entry.name.endsWith('.json');
      if (isLegacyFolder || isLegacyNote) {
        const oldPath = await join(workspaceDir, entry.name);
        const newPath = await join(notesDir, entry.name);
        await rename(oldPath, newPath);
      }
    }
  } catch (err) {
    console.warn('[db/helpers] Migration to Workspace failed:', err);
  }
}

async function initDbDirsInternal(): Promise<DbDirs> {
  if (!isTauri()) {
    const initialData: IndexData = {
      notebooks: [{ id: 'default', name: 'Default Notebook' }],
      notes: [],
      lastSync: 0,
    };
    const indexKey = getDbKey('localnote-index');
    const idx = await idb.get(indexKey);
    if (!idx) {
      await idb.set(indexKey, initialData);
    }
    return {
      workspaceDir: '',
      notesDir: '',
      notebooksDir: '',
      fontsDir: '',
      mediaDir: '',
      attachmentsDir: '',
      backupsDir: '',
      templatesDir: '',
      taskDir: '',
      diaryDir: '',
      tagsPath: '',
      linksPath: '',
      indexPath: '',
      diaryIndexPath: '',
      systemDir: '',
      ringDir: '',
      iconsDir: '',
      commentsPath: '',
    };
  }

  const storedDir = localStorage.getItem(getDbKey('localnote-data-dir'));
  const baseDir = storedDir && storedDir !== 'Default' ? storedDir : await appLocalDataDir();
  const prefix = getAccountPrefix();
  const workspaceName = prefix === 'local' ? 'MyNotes' : `MyNotes_${prefix}`;
  const syncDir = getActiveAccountSyncDir();
  const workspaceDir = syncDir ? syncDir : await join(baseDir, workspaceName);
  const notesDir = await join(workspaceDir, 'Workspace');
  const notebooksDir = notesDir;

  const systemDir = await join(workspaceDir, '.localnote');
  const fontsDir = await join(systemDir, 'fonts');
  const backupsDir = await join(systemDir, 'backups');
  const ringDir = await join(systemDir, 'ring');
  const iconsDir = await join(systemDir, 'icons');
  const indexPath = await join(systemDir, 'index.json');
  const commentsPath = await join(systemDir, 'comments.json');

  const mediaDir = workspaceDir;
  const attachmentsDir = await join(workspaceDir, 'attachments');
  const templatesDir = await join(workspaceDir, 'templates');
  const taskDir = await join(workspaceDir, 'task');
  const diaryDir = await join(workspaceDir, 'diary');

  const requiredDirs = [
    workspaceDir,
    notesDir,
    systemDir,
    fontsDir,
    backupsDir,
    ringDir,
    iconsDir,
    attachmentsDir,
    templatesDir,
    taskDir,
    diaryDir,
  ];
  for (const dir of requiredDirs) {
    if (!(await exists(dir))) {
      await mkdir(dir, { recursive: true });
    }
  }

  await migrateWorkspaceRootEntries(workspaceDir, notesDir);

  await tryMigratePath(await join(workspaceDir, 'index.json'), indexPath);
  await tryMigratePath(await join(workspaceDir, 'comments.json'), commentsPath);
  await tryMigratePath(await join(workspaceDir, 'fonts'), fontsDir);
  await tryMigratePath(await join(workspaceDir, 'backups'), backupsDir);
  await tryMigratePath(await join(workspaceDir, 'ring'), ringDir);
  await tryMigratePath(await join(workspaceDir, 'icons'), iconsDir);
  await tryMigratePath(
    await join(workspaceDir, 'settings.json'),
    await join(systemDir, 'settings.json'),
  );
  for (const assetType of ['symbols', 'emojis', 'icons']) {
    await tryMigratePath(
      await join(workspaceDir, `custom-${assetType}.json`),
      await join(systemDir, `custom-${assetType}.json`),
    );
  }

  if (!(await exists(indexPath))) {
    const welcomeId = `welcome-${generateId()}`;
    const now = Date.now();
    const initialData: IndexData = {
      notebooks: [{ id: 'default', name: 'Getting Started' }],
      notes: [
        {
          id: welcomeId,
          notebookId: 'default',
          title: '👋 Welcome to NotoPlus!',
          createdAt: now,
          updatedAt: now,
          isArchived: false,
          isTrashed: false,
          isFavorite: true,
        },
      ],
      templates: [],
      lastSync: 0,
    };
    await atomicWriteTextFile(indexPath, JSON.stringify(initialData, null, 2));
    await atomicWriteTextFile(
      await join(notesDir, `note-${welcomeId}.json`),
      JSON.stringify(WELCOME_NOTE_BLOCKS),
    );
  }

  const tagsPath = await join(systemDir, 'tags.json');
  const linksPath = await join(systemDir, 'links.json');
  const diaryIndexPath = await join(systemDir, 'diary-index.json');

  if (!(await exists(diaryIndexPath))) {
    const initialDiaryData: DiaryIndexData = { diaries: [], lastSync: 0 };
    await atomicWriteTextFile(diaryIndexPath, JSON.stringify(initialDiaryData, null, 2));
  }

  return {
    workspaceDir,
    notesDir,
    notebooksDir,
    fontsDir,
    mediaDir,
    attachmentsDir,
    backupsDir,
    templatesDir,
    taskDir,
    diaryDir,
    indexPath,
    diaryIndexPath,
    systemDir,
    ringDir,
    iconsDir,
    commentsPath,
    tagsPath,
    linksPath,
  };
}

export function ensureDbDirs(): Promise<DbDirs> {
  const nextKey = computeDbDirsCacheKey();
  if (cachedDirsKey === nextKey && cachedDirsPromise) {
    return cachedDirsPromise;
  }
  cachedDirsKey = nextKey;
  const promise = initDbDirsInternal().catch((err) => {
    if (cachedDirsPromise === promise) {
      invalidateDbDirsCache();
    }
    throw err;
  });
  cachedDirsPromise = promise;
  return promise;
}
