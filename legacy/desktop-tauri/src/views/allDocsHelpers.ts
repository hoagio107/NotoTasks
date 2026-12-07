import { db, type FileNode, type NoteMetadata } from '@/api/db';
import { useNotesStore } from '@/stores/useNotesStore';

export async function executeAllDocsBulkMove(params: {
  selectedIds: Set<string>;
  folderPathSet: Set<string>;
  targetPath: string;
  updateNotebookId: (oldId: string, newId: string) => Promise<void>;
  moveNoteToFolder: (noteId: string, targetFolder: string) => Promise<void>;
  loadFolderTree: () => Promise<void>;
}): Promise<void> {
  const targetParentPath = params.targetPath === 'default' ? '' : params.targetPath;
  for (const id of Array.from(params.selectedIds)) {
    if (params.folderPathSet.has(id)) {
      if (id === targetParentPath || targetParentPath.startsWith(`${id}/`)) continue;
      await db.moveItem(id, targetParentPath);
      const name = id.split(/[\\/]/).pop() || id;
      const newPath = targetParentPath ? `${targetParentPath}/${name}` : name;
      await params.updateNotebookId(id, newPath);
    } else {
      await params.moveNoteToFolder(id, params.targetPath);
    }
  }
  await params.loadFolderTree();
}

export async function executeAllDocsBulkDelete(params: {
  selectedIds: Set<string>;
  folderPathSet: Set<string>;
  confirm: (message: string) => Promise<boolean>;
  deleteFolder: (path: string) => Promise<void>;
  deleteNote: (id: string) => Promise<void>;
  loadFolderTree: () => Promise<void>;
}): Promise<boolean> {
  const selectedArray = Array.from(params.selectedIds);
  const noteIds = selectedArray.filter((id) => !params.folderPathSet.has(id));
  let hasLinks = false;
  for (const id of noteIds) {
    if (await useNotesStore.getState().checkIfNoteHasLinks(id)) {
      hasLinks = true;
      break;
    }
  }
  const msg = hasLinks
    ? 'Trong số các mục được chọn, có tài liệu đang được liên kết hoặc nhúng trong một tài liệu khác. Bạn có chắc chắn muốn xoá không? (Các mục sẽ được chuyển vào thùng rác và tự động xoá sau 30 ngày)'
    : `Are you sure you want to delete ${params.selectedIds.size} items? They will be moved to Trash and automatically deleted after 30 days.`;

  if (!(await params.confirm(msg))) return false;
  for (const id of selectedArray) {
    if (params.folderPathSet.has(id)) await params.deleteFolder(id);
    else await params.deleteNote(id);
  }
  await params.loadFolderTree();
  return true;
}

export function buildFolderPathSet(nodes: FileNode[]): Set<string> {
  const paths = new Set<string>();
  const walk = (items: FileNode[]) => {
    for (const node of items) {
      if (node.isDir) {
        paths.add(node.path);
        if (node.children) walk(node.children);
      }
    }
  };
  walk(nodes);
  return paths;
}

export function findFolderNodeByPath(
  filterMode: string,
  selectedFolderPath: string | null,
  folderTree: FileNode[],
): FileNode | null {
  if (filterMode !== 'folder' || !selectedFolderPath || !folderTree) return null;
  const parts = selectedFolderPath.split(/[/\\]/);
  let currentNodes = folderTree;
  for (let i = 0; i < parts.length; i += 1) {
    const match = currentNodes.find((n) => n.name === parts[i] && n.isDir);
    if (!match) return null;
    if (i === parts.length - 1) return match;
    currentNodes = match.children ?? [];
  }
  return null;
}

export function filterAllDocsNotes(params: {
  allNotes: NoteMetadata[];
  filterMode: string;
  selectedFolderPath: string | null;
  currentFolderNode: FileNode | null;
  selectedTag: string | null;
}): NoteMetadata[] {
  const { allNotes, filterMode, selectedFolderPath, currentFolderNode, selectedTag } = params;
  if (filterMode === 'trash') return allNotes.filter((n) => n.isTrashed);
  if (filterMode === 'templates') return allNotes.filter((n) => !n.isTrashed && n.isTemplate);

  const active = allNotes.filter((n) => !n.isTrashed && !n.isTemplate);
  if (filterMode === 'starred') return active.filter((n) => n.isFavorite);
  if (filterMode === 'folder' && selectedFolderPath) {
    if (!currentFolderNode?.children) return [];
    const directIds = new Set(
      currentFolderNode.children.filter((c) => !c.isDir && c.noteId).map((c) => c.noteId),
    );
    return active.filter((n) => directIds.has(n.id));
  }
  if (filterMode === 'tag' && selectedTag) {
    return active.filter((n) =>
      n.tags?.some((t) => t === selectedTag || t.startsWith(`${selectedTag}/`)),
    );
  }
  return active;
}

type NoteComparator = (a: NoteMetadata, b: NoteMetadata) => number;

const NOTE_SORT_COMPARATORS: Record<string, NoteComparator> = {
  sort_name_asc: (a, b) => (a.title || 'Untitled').localeCompare(b.title || 'Untitled'),
  sort_name_desc: (a, b) => (b.title || 'Untitled').localeCompare(a.title || 'Untitled'),
  updated_asc: (a, b) => a.updatedAt - b.updatedAt,
  updated_desc: (a, b) => b.updatedAt - a.updatedAt,
  created_asc: (a, b) => a.createdAt - b.createdAt,
  created_desc: (a, b) => b.createdAt - a.createdAt,
};

export function sortAllDocsNotes(notes: NoteMetadata[], sortOrder: string): NoteMetadata[] {
  const cmp = NOTE_SORT_COMPARATORS[sortOrder] ?? NOTE_SORT_COMPARATORS.updated_desc;
  return [...notes].sort(cmp);
}

export function resolveAllDocsTitle(
  filterMode: string,
  selectedFolderPath: string | null,
  selectedTag: string | null,
): string {
  if (filterMode === 'tag' && selectedTag) {
    const parts = selectedTag.split('/');
    return parts.length === 1 ? `Tag: ${selectedTag}` : `Tag: ${parts.join(' / ')}`;
  }
  if (filterMode === 'trash') return 'Trash';
  if (filterMode === 'templates') return 'Templates';
  if (filterMode === 'folder') {
    return selectedFolderPath?.split(/[/\\]/).pop() || 'Folder';
  }
  if (filterMode === 'starred') return 'Starred';
  return 'All Documents';
}
