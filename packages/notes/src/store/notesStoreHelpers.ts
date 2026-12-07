import type {
  BlockNoteBlock,
  FileNode,
  IndexData,
  LinksIndex,
  Notebook,
  NoteMetadata,
  VaultLocationInfo,
} from '../types';
import { extractPlainTextFromBlocks } from '../utils/blockNoteCodec';
import {
  VAULT_PATHS,
  buildFolderTreeFromWorkspaceEntries,
  getNoteRelativePath,
  normalizeVaultPath,
  reconcileIndexWithWorkspace,
  removeNoteFromLinksIndex,
} from '../utils/vaultReconciler';
import { getVaultStorageAdapter, safeParseJson } from './vaultAdapterRegistry';

export const DEFAULT_VAULT_INDEX: IndexData = {
  notebooks: [{ id: 'default', name: 'Getting Started' }],
  notes: [],
  templates: [],
  lastSync: 0,
};

export async function persistVaultIndex(
  notebooks: Notebook[],
  notes: NoteMetadata[],
  templates: NoteMetadata[],
): Promise<void> {
  const adapter = getVaultStorageAdapter();
  const payload: IndexData = { notebooks, notes, templates, lastSync: Date.now() };
  await adapter.writeText(VAULT_PATHS.INDEX_JSON, JSON.stringify(payload, null, 2));
}

export async function persistLinksIndex(linksIndex: LinksIndex): Promise<void> {
  const adapter = getVaultStorageAdapter();
  await adapter.writeText(VAULT_PATHS.LINKS_JSON, JSON.stringify(linksIndex, null, 2));
}

export async function refreshFolderTreeFromDisk(): Promise<FileNode[]> {
  const adapter = getVaultStorageAdapter();
  const entries = await adapter.listWorkspaceEntries();
  return buildFolderTreeFromWorkspaceEntries(entries);
}

export function remapNotebookPathsOnRename(
  notes: NoteMetadata[],
  cleanOld: string,
  cleanNew: string,
): NoteMetadata[] {
  return notes.map((n) => {
    if (n.notebookId === cleanOld) return { ...n, notebookId: cleanNew };
    if (n.notebookId.startsWith(`${cleanOld}/`)) {
      return { ...n, notebookId: `${cleanNew}${n.notebookId.slice(cleanOld.length)}` };
    }
    return n;
  });
}

export async function loadMissingPlainTextMap(
  notes: NoteMetadata[],
  existing: Record<string, string>,
): Promise<Record<string, string>> {
  const adapter = getVaultStorageAdapter();
  const missing = notes.filter((n) => !n.isTrashed && !n.isTemplate && existing[n.id] === undefined);
  const updates: Record<string, string> = {};
  for (const note of missing) {
    const raw = await adapter.readText(getNoteRelativePath(note.id, note.notebookId));
    updates[note.id] = extractPlainTextFromBlocks(safeParseJson<BlockNoteBlock[]>(raw, []));
  }
  return updates;
}

export async function executeRenameFolder(params: {
  relPath: string;
  newName: string;
  notebooks: Notebook[];
  notes: NoteMetadata[];
  templates: NoteMetadata[];
}): Promise<{ notes: NoteMetadata[]; folderTree: FileNode[] } | null> {
  const cleanOld = normalizeVaultPath(params.relPath);
  const cleanName = params.newName.trim().replace(/[\\/]/g, '-');
  if (!cleanOld || !cleanName) return null;
  const parts = cleanOld.split('/');
  parts.pop();
  const cleanNew = parts.length > 0 ? `${parts.join('/')}/${cleanName}` : cleanName;
  if (cleanNew === cleanOld) return null;

  await getVaultStorageAdapter().moveEntry(
    `${VAULT_PATHS.WORKSPACE_DIR}/${cleanOld}`,
    `${VAULT_PATHS.WORKSPACE_DIR}/${cleanNew}`,
  );
  const nextNotes = remapNotebookPathsOnRename(params.notes, cleanOld, cleanNew);
  await persistVaultIndex(params.notebooks, nextNotes, params.templates);
  return { notes: nextNotes, folderTree: await refreshFolderTreeFromDisk() };
}

export async function executeDeleteFolder(params: {
  relPath: string;
  notebooks: Notebook[];
  notes: NoteMetadata[];
  templates: NoteMetadata[];
  linksIndex: LinksIndex;
}): Promise<{ notes: NoteMetadata[]; linksIndex: LinksIndex; folderTree: FileNode[]; removedIds: Set<string> } | null> {
  const clean = normalizeVaultPath(params.relPath);
  if (!clean) return null;
  await getVaultStorageAdapter().deleteEntry(`${VAULT_PATHS.WORKSPACE_DIR}/${clean}`, true);

  const removedIds = new Set(
    params.notes.filter((n) => n.notebookId === clean || n.notebookId.startsWith(`${clean}/`)).map((n) => n.id),
  );
  const nextNotes = params.notes.filter((n) => !removedIds.has(n.id));
  let nextLinks = params.linksIndex;
  for (const id of removedIds) nextLinks = removeNoteFromLinksIndex(nextLinks, id);

  await persistVaultIndex(params.notebooks, nextNotes, params.templates);
  await persistLinksIndex(nextLinks);
  return {
    notes: nextNotes,
    linksIndex: nextLinks,
    folderTree: await refreshFolderTreeFromDisk(),
    removedIds,
  };
}

export async function loadAndReconcileVault(): Promise<{
  vaultInfo: VaultLocationInfo;
  index: IndexData;
  folderTree: FileNode[];
  linksIndex: LinksIndex;
}> {
  const adapter = getVaultStorageAdapter();
  await adapter.ensureStructure();
  const vaultInfo = await adapter.getVaultInfo();
  const rawIndex = await adapter.readText(VAULT_PATHS.INDEX_JSON);
  const rawLinks = await adapter.readText(VAULT_PATHS.LINKS_JSON);
  const parsedIndex = safeParseJson<IndexData>(rawIndex, DEFAULT_VAULT_INDEX);
  const parsedLinks = safeParseJson<LinksIndex>(rawLinks, {});
  const workspaceEntries = await adapter.listWorkspaceEntries();
  const folderTree = buildFolderTreeFromWorkspaceEntries(workspaceEntries);

  const reconciled = await reconcileIndexWithWorkspace(
    parsedIndex,
    workspaceEntries,
    async (noteId, notebookId) => {
      const contentRaw = await adapter.readText(getNoteRelativePath(noteId, notebookId));
      const blocks = safeParseJson<BlockNoteBlock[]>(contentRaw, []);
      const plain = extractPlainTextFromBlocks(blocks);
      return plain ? plain.slice(0, 60) : 'Untitled';
    },
  );

  if (reconciled.hasChanged || !rawIndex) {
    await adapter.writeText(VAULT_PATHS.INDEX_JSON, JSON.stringify(reconciled.index, null, 2));
  }

  return { vaultInfo, index: reconciled.index, folderTree, linksIndex: parsedLinks };
}
