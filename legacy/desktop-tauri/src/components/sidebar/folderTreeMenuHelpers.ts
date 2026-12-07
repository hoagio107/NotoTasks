import type React from 'react';
import {
  IconEdit,
  IconFile,
  IconFolder,
  IconArrowsVertical,
  IconArrowRight,
  IconTrash,
  IconExternalLink,
  IconStarFilled,
  IconStarHalfFilled,
  IconCopy,
  IconHeading,
} from '@tabler/icons-react';
import { generateId } from '@notoplus/core';
import { db, type FileNode } from '@/api/db';
import type { useNotesStore } from '@/stores/useNotesStore';

type StoreIndex = NonNullable<ReturnType<typeof useNotesStore.getState>['index']>;

export type MenuOption = {
  id?: string;
  label?: string;
  value?: string;
  icon?: React.ElementType;
  divider?: boolean;
  hasSubmenu?: boolean;
  options?: MenuOption[];
};

const SORT_SUBMENU_OPTIONS: MenuOption[] = [
  { label: 'Name (A to Z)', value: 'sort_name_asc' },
  { label: 'Name (Z to A)', value: 'sort_name_desc' },
  { label: 'Date created (Newest)', value: 'sort_created_desc' },
  { label: 'Date created (Oldest)', value: 'sort_created_asc' },
  { label: 'Date modified (Newest)', value: 'sort_modified_desc' },
  { label: 'Date modified (Oldest)', value: 'sort_modified_asc' },
];

const SORT_OPTION_VALUES = new Set(SORT_SUBMENU_OPTIONS.map((opt) => opt.value));

function buildFolderMenuOptions(isFav: boolean): MenuOption[] {
  return [
    { label: 'Open in Main View', value: 'open_in_main_view', icon: IconExternalLink },
    { id: 'div-folder-1', divider: true },
    { label: 'Edit...', value: 'edit', icon: IconEdit },
    { label: 'Rename', value: 'rename', icon: IconHeading },
    { label: isFav ? 'Unstar' : 'Star', value: 'star_folder', icon: isFav ? IconStarHalfFilled : IconStarFilled },
    { id: 'div-folder-2', divider: true },
    { label: 'New Doc', value: 'new_doc', icon: IconFile },
    { label: 'New Folder', value: 'new_folder', icon: IconFolder },
    { id: 'div-folder-3', divider: true },
    {
      label: 'Sort by',
      value: 'sort_by',
      hasSubmenu: true,
      icon: IconArrowsVertical,
      options: SORT_SUBMENU_OPTIONS,
    },
    { id: 'div-folder-4', divider: true },
    { label: 'Move to...', value: 'move_to', icon: IconArrowRight },
    { id: 'div-folder-5', divider: true },
    { label: 'Delete', value: 'delete', icon: IconTrash },
  ];
}

function buildNoteMenuOptions(isFav: boolean): MenuOption[] {
  return [
    { label: 'Open in Main View', value: 'open_in_main_view', icon: IconExternalLink },
    { id: 'div-note-1', divider: true },
    { label: isFav ? 'Unstar' : 'Star', value: 'star', icon: isFav ? IconStarHalfFilled : IconStarFilled },
    { id: 'div-note-2', divider: true },
    { label: 'Rename', value: 'rename', icon: IconHeading },
    { label: 'Duplicate', value: 'duplicate', icon: IconCopy },
    { label: 'Move to', value: 'move_to', icon: IconArrowRight },
    { id: 'div-note-3', divider: true },
    { label: 'Delete', value: 'delete', icon: IconTrash },
  ];
}

export function buildContextMenuOptions(
  node: FileNode | null,
  isSelectableMode: boolean,
  index: StoreIndex | null,
): MenuOption[] {
  if (!node) return [];
  if (isSelectableMode) {
    return node.isDir ? [{ label: 'New Folder', value: 'new_folder', icon: IconFolder }] : [];
  }
  if (node.isDir) {
    return buildFolderMenuOptions(Boolean(node.meta?.isFavorite));
  }
  const isFav = Boolean(node.noteId && index?.notes.find((n) => n.id === node.noteId)?.isFavorite);
  return buildNoteMenuOptions(isFav);
}

export function isSortOptionValue(
  value?: string,
): value is
  | 'sort_name_asc'
  | 'sort_name_desc'
  | 'sort_created_desc'
  | 'sort_created_asc'
  | 'sort_modified_desc'
  | 'sort_modified_asc' {
  return Boolean(value && SORT_OPTION_VALUES.has(value));
}

export async function duplicateNoteItem(
  noteId: string,
  index: StoreIndex,
  loadFolderTree: () => Promise<void>,
): Promise<void> {
  const note = index.notes.find((nn) => nn.id === noteId);
  if (!note) return;
  const newId = generateId();
  const now = Date.now();
  const newNote = {
    ...note,
    id: newId,
    title: `${note.title || 'Untitled'} (Copy)`,
    createdAt: now,
    updatedAt: now,
  };
  const content = await db.getNoteContent(noteId);
  index.notes.push(newNote);
  await db.saveIndex(index);
  await db.saveNoteContent(newId, content);
  await loadFolderTree();
}

export async function confirmAndDeleteNode(params: {
  node: FileNode;
  checkIfNoteHasLinks: (noteId: string) => Promise<boolean>;
  confirm: (message: string, opts?: { title?: string; confirmText?: string }) => Promise<boolean>;
  deleteNote: (noteId: string) => Promise<void>;
  deleteFolder: (path: string) => Promise<void>;
  loadFolderTree: () => Promise<void>;
}): Promise<void> {
  const { node, checkIfNoteHasLinks, confirm, deleteNote, deleteFolder, loadFolderTree } = params;
  if (node.noteId) {
    const hasLinks = await checkIfNoteHasLinks(node.noteId);
    const msg = hasLinks
      ? 'Tài liệu này đang được liên kết hoặc nhúng trong một tài liệu khác. Bạn có chắc chắn muốn xoá không? (Tài liệu sẽ được chuyển vào thùng rác và tự động xoá sau 30 ngày)'
      : `Are you sure you want to delete ${node.name}? Items in Trash will be automatically deleted after 30 days.`;
    const isConfirmed = await confirm(msg, { title: 'Delete Document', confirmText: 'Delete' });
    if (isConfirmed) {
      await deleteNote(node.noteId);
      await loadFolderTree();
    }
    return;
  }

  if (node.isDir && node.path) {
    const isConfirmed = await confirm(
      `Are you sure you want to delete folder ${node.name}? All contents will be permanently deleted.`,
      { title: 'Delete Folder', confirmText: 'Delete Folder' },
    );
    if (isConfirmed) {
      await deleteFolder(node.path);
    }
  }
}
