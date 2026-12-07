import type {
  FileNode,
  IndexData,
  LinksIndex,
  NoteMetadata,
  VaultEntryStat,
} from '../types';

export const VAULT_PATHS = {
  SYSTEM_DIR: '.localnote',
  INDEX_JSON: '.localnote/index.json',
  LINKS_JSON: '.localnote/links.json',
  DIARY_INDEX_JSON: '.localnote/diary-index.json',
  TAGS_JSON: '.localnote/tags.json',
  WORKSPACE_DIR: 'Workspace',
  DIARY_DIR: 'diary',
  ATTACHMENTS_DIR: 'attachments',
  TEMPLATES_DIR: 'templates',
} as const;

const NOTE_PREFIX = 'note-';
const JSON_SUFFIX = '.json';

export function normalizeVaultPath(relPath: string): string {
  return relPath.replace(/\\/g, '/').replace(/^\/+|\/+$/g, '');
}

export function getNoteRelativePath(noteId: string, notebookId?: string): string {
  const cleanFolder = notebookId && notebookId !== 'default' ? normalizeVaultPath(notebookId) : '';
  return cleanFolder
    ? `${VAULT_PATHS.WORKSPACE_DIR}/${cleanFolder}/${NOTE_PREFIX}${noteId}${JSON_SUFFIX}`
    : `${VAULT_PATHS.WORKSPACE_DIR}/${NOTE_PREFIX}${noteId}${JSON_SUFFIX}`;
}

export function getDiaryRelativePath(diaryId: string): string {
  return `${VAULT_PATHS.DIARY_DIR}/${diaryId}${JSON_SUFFIX}`;
}

export function extractNoteIdFromFileName(name: string): string | null {
  if (!name.startsWith(NOTE_PREFIX) || !name.endsWith(JSON_SUFFIX)) return null;
  const id = name.slice(NOTE_PREFIX.length, -JSON_SUFFIX.length).trim();
  return id || null;
}

function compareFileNodes(a: FileNode, b: FileNode): number {
  if (a.isDir && !b.isDir) return -1;
  if (!a.isDir && b.isDir) return 1;
  return a.name.localeCompare(b.name);
}

function sortTreeRecursive(nodes: FileNode[]): FileNode[] {
  nodes.sort(compareFileNodes);
  for (const node of nodes) {
    if (node.children) sortTreeRecursive(node.children);
  }
  return nodes;
}

function ensureFolderNode(
  rootNodes: FileNode[],
  dirMap: Map<string, FileNode>,
  dirRelPath: string,
): FileNode {
  const existing = dirMap.get(dirRelPath);
  if (existing) return existing;

  const parts = dirRelPath.split('/').filter(Boolean);
  let currentPath = '';
  let parentChildren = rootNodes;
  let lastNode: FileNode | null = null;

  for (const part of parts) {
    currentPath = currentPath ? `${currentPath}/${part}` : part;
    let node = dirMap.get(currentPath);
    if (!node) {
      node = { name: part, path: currentPath, isDir: true, children: [] };
      dirMap.set(currentPath, node);
      parentChildren.push(node);
    }
    parentChildren = node.children ?? [];
    node.children = parentChildren;
    lastNode = node;
  }

  return lastNode as FileNode;
}

/**
 * Build a nested `FileNode[]` tree from flat relative entries inside `Workspace/`.
 */
export function buildFolderTreeFromWorkspaceEntries(entries: VaultEntryStat[]): FileNode[] {
  const roots: FileNode[] = [];
  const dirMap = new Map<string, FileNode>();

  for (const entry of entries) {
    const clean = normalizeVaultPath(entry.relPath);
    if (!clean) continue;

    if (entry.isDir) {
      ensureFolderNode(roots, dirMap, clean);
      continue;
    }

    const noteId = extractNoteIdFromFileName(entry.name);
    if (!noteId) continue;

    const lastSlash = clean.lastIndexOf('/');
    const parentDir = lastSlash >= 0 ? clean.slice(0, lastSlash) : '';
    const fileNode: FileNode = {
      name: entry.name,
      path: clean,
      isDir: false,
      noteId,
    };

    if (parentDir) {
      const parent = ensureFolderNode(roots, dirMap, parentDir);
      parent.children = [...(parent.children ?? []), fileNode];
    } else {
      roots.push(fileNode);
    }
  }

  return sortTreeRecursive(roots);
}

export interface ReconcileResult {
  index: IndexData;
  hasChanged: boolean;
}

function buildDiskNoteLocationMap(
  entries: VaultEntryStat[],
): Map<string, { notebookId: string; mtimeMs: number; relPath: string }> {
  const map = new Map<string, { notebookId: string; mtimeMs: number; relPath: string }>();
  for (const entry of entries) {
    if (entry.isDir) continue;
    const noteId = extractNoteIdFromFileName(entry.name);
    if (!noteId) continue;
    const clean = normalizeVaultPath(entry.relPath);
    const lastSlash = clean.lastIndexOf('/');
    const notebookId = lastSlash >= 0 ? clean.slice(0, lastSlash) : 'default';
    map.set(noteId, { notebookId, mtimeMs: entry.mtimeMs, relPath: clean });
  }
  return map;
}

/**
 * Reconcile `.localnote/index.json` with physical `Workspace/**\/note-*.json` files
 * after external FolderSync updates:
 * - Updates `notebookId` if a note was moved into another folder on PC.
 * - Drops notes whose files were deleted on PC (outside Trash).
 * - Auto-discovers orphan notes created on PC missing from `index.json`.
 */
export async function reconcileIndexWithWorkspace(
  currentIndex: IndexData,
  workspaceEntries: VaultEntryStat[],
  inferOrphanTitle: (noteId: string, notebookId: string) => Promise<string>,
): Promise<ReconcileResult> {
  const diskMap = buildDiskNoteLocationMap(workspaceEntries);
  let hasChanged = false;
  const seenIds = new Set<string>();
  const nextNotes: NoteMetadata[] = [];

  for (const note of currentIndex.notes) {
    const diskEntry = diskMap.get(note.id);
    if (!diskEntry) {
      hasChanged = true;
      continue;
    }
    seenIds.add(note.id);
    const updatedNotebook = diskEntry.notebookId !== note.notebookId;
    const updatedMtime = diskEntry.mtimeMs > note.updatedAt;
    if (updatedNotebook || updatedMtime) {
      hasChanged = true;
      nextNotes.push({
        ...note,
        notebookId: diskEntry.notebookId,
        updatedAt: Math.max(note.updatedAt, diskEntry.mtimeMs),
      });
    } else {
      nextNotes.push(note);
    }
  }

  for (const [noteId, info] of diskMap.entries()) {
    if (seenIds.has(noteId)) continue;
    hasChanged = true;
    const inferredTitle = await inferOrphanTitle(noteId, info.notebookId);
    const ts = info.mtimeMs > 0 ? info.mtimeMs : Date.now();
    nextNotes.push({
      id: noteId,
      notebookId: info.notebookId,
      title: inferredTitle,
      createdAt: ts,
      updatedAt: ts,
      isArchived: false,
      isTrashed: false,
      isFavorite: false,
      tags: [],
      inlineTags: [],
    });
  }

  return {
    index: {
      notebooks:
        currentIndex.notebooks.length > 0
          ? currentIndex.notebooks
          : [{ id: 'default', name: 'Getting Started' }],
      notes: nextNotes,
      templates: currentIndex.templates ?? [],
      lastSync: hasChanged ? Date.now() : currentIndex.lastSync,
    },
    hasChanged,
  };
}

export function updateLinksIndexForNote(
  current: LinksIndex,
  noteId: string,
  outgoingIds: string[],
): LinksIndex {
  const next: LinksIndex = {};
  for (const [k, v] of Object.entries(current)) {
    next[k] = { outgoing: [...v.outgoing], incoming: [...v.incoming] };
  }

  const cleanOutgoing = Array.from(new Set(outgoingIds)).filter((id) => id && id !== noteId);
  const oldOutgoing = next[noteId]?.outgoing ?? [];

  for (const removedId of oldOutgoing) {
    if (!cleanOutgoing.includes(removedId) && next[removedId]) {
      next[removedId].incoming = next[removedId].incoming.filter((id) => id !== noteId);
    }
  }

  for (const addedId of cleanOutgoing) {
    if (!next[addedId]) next[addedId] = { outgoing: [], incoming: [] };
    if (!next[addedId].incoming.includes(noteId)) {
      next[addedId].incoming.push(noteId);
    }
  }

  next[noteId] = {
    outgoing: cleanOutgoing,
    incoming: next[noteId]?.incoming ?? [],
  };

  return next;
}

export function removeNoteFromLinksIndex(current: LinksIndex, noteId: string): LinksIndex {
  const next: LinksIndex = {};
  for (const [k, v] of Object.entries(current)) {
    if (k === noteId) continue;
    next[k] = {
      outgoing: v.outgoing.filter((id) => id !== noteId),
      incoming: v.incoming.filter((id) => id !== noteId),
    };
  }
  return next;
}
