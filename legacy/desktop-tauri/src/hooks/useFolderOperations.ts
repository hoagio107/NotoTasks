import { useState, useCallback, useRef } from 'react';
import { useNotesStore } from '../stores/useNotesStore';
import { db, type FileNode } from '../api/db';

export interface FolderUpdateData {
  mode: 'create' | 'edit';
  title?: string;
  meta?: Record<string, unknown>;
}

async function createFolderEntry(
  node: FileNode | null,
  defaultParentPath: string,
  data: FolderUpdateData,
): Promise<void> {
  if (!data.title) return;
  const parentPath = node?.isDir ? node.path : defaultParentPath;
  await db.createFolder(parentPath, data.title, data.meta);
  await useNotesStore.getState().loadFolderTree();
}

async function editFolderEntry(node: FileNode, data: FolderUpdateData): Promise<void> {
  const notesStore = useNotesStore.getState();
  if (data.title && data.title !== node.name) {
    await db.renameItem(node.path, data.title);
    const newPath = node.path.substring(0, node.path.lastIndexOf(node.name)) + data.title;
    await db.updateFolderMeta(newPath, data.meta);
    await notesStore.updateNotebookId(node.path, newPath);
  } else {
    await db.updateFolderMeta(node.path, data.meta);
  }
  await notesStore.loadFolderTree();
}

export function useFolderOperations(defaultParentPath: string = '') {
  const [activeContextNode, setActiveContextNode] = useState<FileNode | null>(null);
  const activeContextNodeRef = useRef<FileNode | null>(null);
  activeContextNodeRef.current = activeContextNode;

  const [isFolderEditModalOpen, setIsFolderEditModalOpen] = useState(false);
  const [isMoveModalOpen, setIsMoveModalOpen] = useState(false);
  const [modalMode, setModalMode] = useState<'create' | 'edit'>('create');
  const [editingNodePath, setEditingNodePath] = useState<string>();

  const handleOpenEditModal = useCallback((node: FileNode) => {
    setActiveContextNode(node);
    setModalMode('edit');
    setIsFolderEditModalOpen(true);
  }, []);

  const handleOpenCreateModal = useCallback((node?: FileNode | null) => {
    setActiveContextNode(node ?? null);
    setModalMode('create');
    setIsFolderEditModalOpen(true);
  }, []);

  const handleOpenMoveModal = useCallback((node: FileNode) => {
    setActiveContextNode(node);
    setIsMoveModalOpen(true);
  }, []);

  const handleFolderUpdate = useCallback(async (data: FolderUpdateData) => {
    const node = activeContextNodeRef.current;
    try {
      if (data.mode === 'create') {
        await createFolderEntry(node, defaultParentPath, data);
      } else if (data.mode === 'edit' && node) {
        await editFolderEntry(node, data);
      }
    } catch (e: unknown) {
      const actionLabel = data.mode === 'create' ? 'creating' : 'updating';
      console.error(`error ${actionLabel} folder:`, e);
      window.alert(`Error ${actionLabel} folder: ` + (e as Error).message);
    }
  }, [defaultParentPath]);

  const handleInlineRename = useCallback(async (payload: { node: FileNode; newName: string }) => {
    const { node, newName } = payload;
    setEditingNodePath(undefined);

    if (!newName.trim() || newName === node.name) return;

    const notesStore = useNotesStore.getState();
    if (node.noteId) {
      await notesStore.updateNoteTitle(node.noteId, newName);
      await notesStore.loadFolderTree();
    } else if (node.isDir) {
      await db.renameItem(node.path, newName);
      const newPath = node.path.substring(0, node.path.lastIndexOf(node.name)) + newName;
      await notesStore.updateNotebookId(node.path, newPath);
      await notesStore.loadFolderTree();
    }
  }, []);

  const handleMoveToFolder = useCallback(async (targetPath: string) => {
    const node = activeContextNodeRef.current;
    if (!node) return;

    const targetParentPath = targetPath === 'default' ? '' : targetPath;
    const notesStore = useNotesStore.getState();

    try {
      if (node.isDir) {
        await db.moveItem(node.path, targetParentPath);
        const newPath = targetParentPath ? `${targetParentPath}/${node.name}` : node.name;
        await notesStore.updateNotebookId(node.path, newPath);
        await notesStore.loadFolderTree();
      } else if (node.noteId) {
        await notesStore.moveNoteToFolder(node.noteId, targetPath);
        await notesStore.loadFolderTree();
      }
    } catch (error: unknown) {
      console.error('Failed to move item:', error);
      window.alert('Cannot move: ' + (error as Error).message);
    }
  }, []);

  const handleSimpleRename = useCallback(async (node: FileNode) => {
    const notesStore = useNotesStore.getState();
    if (node.noteId) {
      const newName = window.prompt('Enter new name:', node.name);
      if (newName && newName !== node.name) {
        await notesStore.updateNoteTitle(node.noteId, newName);
        await notesStore.loadFolderTree();
      }
    } else if (node.isDir) {
      const newName = window.prompt('Enter new folder name:', node.name);
      if (newName && newName !== node.name) {
        await db.renameItem(node.path, newName);
        const newPath = node.path.substring(0, node.path.lastIndexOf(node.name)) + newName;
        await notesStore.updateNotebookId(node.path, newPath);
        await notesStore.loadFolderTree();
      }
    }
  }, []);

  return {
    activeContextNode,
    setActiveContextNode,
    isFolderEditModalOpen,
    setIsFolderEditModalOpen,
    isMoveModalOpen,
    setIsMoveModalOpen,
    modalMode,
    setModalMode,
    editingNodePath,
    setEditingNodePath,
    handleOpenEditModal,
    handleOpenCreateModal,
    handleOpenMoveModal,
    handleFolderUpdate,
    handleInlineRename,
    handleMoveToFolder,
    handleSimpleRename
  };
}
