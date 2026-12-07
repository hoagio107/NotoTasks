import type { StateCreator } from 'zustand';
import { db, type FileNode, type NoteMetadata } from '@/api/db';
import { cleanupRemovedNotes } from './notePersistenceState';
import type { NotesState } from './types';

type NodeSortComparator = (
  metaA: NoteMetadata | undefined,
  metaB: NoteMetadata | undefined,
  nameA: string,
  nameB: string,
) => number;

function diffWithNameFallback(diff: number, byName: number): number {
  return diff !== 0 ? diff : byName;
}

const SIDEBAR_COMPARATORS: Record<string, NodeSortComparator> = {
  sort_name_asc: (_a, _b, nameA, nameB) => nameA.localeCompare(nameB),
  sort_name_desc: (_a, _b, nameA, nameB) => nameB.localeCompare(nameA),
  sort_created_desc: (a, b, nameA, nameB) =>
    diffWithNameFallback((b?.createdAt ?? 0) - (a?.createdAt ?? 0), nameA.localeCompare(nameB)),
  sort_created_asc: (a, b, nameA, nameB) =>
    diffWithNameFallback((a?.createdAt ?? 0) - (b?.createdAt ?? 0), nameA.localeCompare(nameB)),
  sort_modified_desc: (a, b, nameA, nameB) =>
    diffWithNameFallback((b?.updatedAt ?? 0) - (a?.updatedAt ?? 0), nameA.localeCompare(nameB)),
  sort_modified_asc: (a, b, nameA, nameB) =>
    diffWithNameFallback((a?.updatedAt ?? 0) - (b?.updatedAt ?? 0), nameA.localeCompare(nameB)),
};

function resolveNodeTitle(node: FileNode, notesById: Map<string, NoteMetadata>): string {
  const meta = node.noteId ? notesById.get(node.noteId) : undefined;
  return (meta?.title ?? node.name).toLowerCase();
}

function compareSidebarNodes(
  a: FileNode,
  b: FileNode,
  order: string,
  notesById: Map<string, NoteMetadata>,
): number {
  if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
  const comparator = SIDEBAR_COMPARATORS[order];
  if (!comparator) return 0;
  const metaA = a.noteId ? notesById.get(a.noteId) : undefined;
  const metaB = b.noteId ? notesById.get(b.noteId) : undefined;
  return comparator(metaA, metaB, resolveNodeTitle(a, notesById), resolveNodeTitle(b, notesById));
}

export function noteMatchesTag(noteTags: string[] | undefined, selectedTag: string): boolean {
  if (!noteTags) return false;
  return noteTags.some((t) => t === selectedTag || t.startsWith(`${selectedTag}/`));
}

export const createSidebarSlice: StateCreator<NotesState, [], [], Partial<NotesState>> = (
  set,
  get,
) => ({
  folderTree: [],
  searchQuery: '',
  sortOrder: 'sort_name_asc',
  viewLayout: 'grid',
  previewMode: 'cover',
  selectedTag: null,
  selectedItemId: null,

  allTags: () => {
    const { index } = get();
    if (!index) return [];
    const tags = new Set<string>();
    for (const note of index.notes) {
      if (note.isTrashed || note.isTemplate || !note.tags) continue;
      for (const tag of note.tags) {
        tags.add(tag);
        const parts = tag.split('/');
        for (let i = 1; i < parts.length; i += 1) {
          tags.add(parts.slice(0, i).join('/'));
        }
      }
    }
    return Array.from(tags).sort((a, b) => a.localeCompare(b));
  },

  selectItem: (id) => set({ selectedItemId: id }),

  filterByTag: (tag) => {
    set({ selectedTag: tag });
    if (tag) {
      set({ currentView: 'all-docs', activeNoteId: null, filterMode: 'tag' });
    } else {
      set({ filterMode: 'all' });
    }
    void get().loadFolderTree();
  },

  setSearchQuery: (query) => set({ searchQuery: query }),

  setSortOrder: (order) => {
    set({ sortOrder: order });
    void get().loadFolderTree();
  },

  setViewLayout: (layout) => set({ viewLayout: layout }),
  setPreviewMode: (mode) => set({ previewMode: mode }),

  loadFolderTree: async () => {
    try {
      const tree = await db.getFolderTree();

      const filterTree = (nodes: FileNode[]): FileNode[] => {
        return nodes.filter((node) => {
          if (node.isDir) {
            if (node.path === 'templates' || node.name === 'templates') return false;
            node.children = filterTree(node.children ?? []);
            const { filterMode } = get();
            if (filterMode === 'tag' && node.children.length === 0) return false;
            return true;
          }
          if (node.noteId) {
            const noteMeta = get().index?.notes.find((n) => n.id === node.noteId);
            if (!noteMeta || noteMeta.isTrashed || noteMeta.isTemplate) return false;
            const { filterMode, selectedTag } = get();
            if (filterMode === 'tag' && selectedTag && !noteMatchesTag(noteMeta.tags, selectedTag)) {
              return false;
            }
          }
          return true;
        });
      };

      const sortTree = (nodes: FileNode[]): FileNode[] => {
        const order = get().sortOrder;
        const notes = get().index?.notes ?? [];
        const notesById = new Map(notes.map((n) => [n.id, n]));

        nodes.sort((a, b) => compareSidebarNodes(a, b, order, notesById));

        for (const node of nodes) {
          if (node.isDir && node.children) {
            sortTree(node.children);
          }
        }
        return nodes;
      };

      set({ folderTree: sortTree(filterTree(tree)) });
    } catch (error) {
      console.warn('[sidebarSlice] IPC error during loadFolderTree:', error);
    }
  },

  deleteFolder: async (path: string) => {
    const { index, selectedFolderPath } = get();
    if (!index) return;

    try {
      const removedIds = new Set<string>();
      const remainingNotes = index.notes.filter((note) => {
        if (note.notebookId === path || note.notebookId.startsWith(`${path}/`)) {
          removedIds.add(note.id);
          return false;
        }
        return true;
      });

      cleanupRemovedNotes(get, set, removedIds);
      await db.deleteItem(path, true);

      if (removedIds.size > 0) {
        index.notes = remainingNotes;
        await db.saveIndex(index);
        set({ index: { ...index, notes: [...index.notes] } });
      }

      if (
        selectedFolderPath &&
        (selectedFolderPath === path || selectedFolderPath.startsWith(`${path}/`))
      ) {
        get().goHome();
      }

      await get().loadFolderTree();
    } catch (error) {
      console.error('Failed to delete folder:', error);
    }
  },
});
