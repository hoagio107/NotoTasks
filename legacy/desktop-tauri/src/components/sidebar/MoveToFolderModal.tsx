import { IconFolder } from '@tabler/icons-react';
import { useState, useMemo, useEffect } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Box } from '@/components/ui/Box';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from '@/components/ui/dialog';
import {
  ContextMenu,
  ContextMenuTrigger,
  ContextMenuContent,
  ContextMenuItem,
} from '@/components/ui/context-menu';
import { Button } from '@/components/ui/button';
import { SidebarMenu, SidebarMenuItem, SidebarMenuButton } from '@/components/ui/sidebar';
import { FileTreeItem } from './FileTreeItem';
import { useNotesStore } from '@/stores/useNotesStore';
import { db, type FileNode, type NoteMetadata } from '@/api/db';

interface MoveToFolderModalProps {
  isOpen: boolean;
  onOpenChange: (open: boolean) => void;
  activeNode?: FileNode | null;
  onMove: (path: string) => void;
  mode?: 'move' | 'duplicate';
}

function isValidRootSelection(activeNode: FileNode, notes?: NoteMetadata[]): boolean {
  if (!activeNode.path?.includes('/')) return false;
  if (activeNode.noteId) {
    const noteMeta = notes?.find((n) => n.id === activeNode.noteId);
    if (!noteMeta?.notebookId || noteMeta.notebookId === 'default') return false;
  }
  return true;
}

function isValidSubfolderSelection(
  selectedPath: string,
  activeNode: FileNode,
  notes: NoteMetadata[] | undefined,
  mode: 'move' | 'duplicate',
): boolean {
  if (activeNode.isDir) {
    if (selectedPath === activeNode.path || selectedPath.startsWith(`${activeNode.path}/`)) {
      return false;
    }
    const activeNodeParent = activeNode.path.includes('/')
      ? activeNode.path.substring(0, activeNode.path.lastIndexOf('/'))
      : 'default';
    return mode === 'duplicate' || selectedPath !== activeNodeParent;
  }

  if (activeNode.noteId) {
    const noteMeta = notes?.find((n) => n.id === activeNode.noteId);
    const noteParent = noteMeta?.notebookId || 'default';
    return mode === 'duplicate' || selectedPath !== noteParent;
  }

  return true;
}

function checkIsValidSelection(
  selectedPath: string,
  activeNode: FileNode | null | undefined,
  notes: NoteMetadata[] | undefined,
  mode: 'move' | 'duplicate',
): boolean {
  if (!selectedPath) return false;
  if (!activeNode) return true;
  if (selectedPath === 'default') {
    return isValidRootSelection(activeNode, notes);
  }
  return isValidSubfolderSelection(selectedPath, activeNode, notes, mode);
}

export function MoveToFolderModal({
  isOpen,
  onOpenChange,
  activeNode,
  onMove,
  mode = 'move',
}: MoveToFolderModalProps) {
  const notesStore = useNotesStore(
    useShallow((s) => ({
      index: s.index,
      folderTree: s.folderTree,
      loadFolderTree: s.loadFolderTree,
      updateNotebookId: s.updateNotebookId,
    })),
  );
  const [selectedPath, setSelectedPath] = useState<string>('');
  const [editingPath, setEditingPath] = useState<string | null>(null);

  useEffect(() => {
    if (isOpen) {
      setSelectedPath('');
      setEditingPath(null);
    }
  }, [isOpen]);

  const isValidSelection = useMemo(
    () => checkIsValidSelection(selectedPath, activeNode, notesStore.index?.notes, mode),
    [selectedPath, activeNode, notesStore.index, mode],
  );

  const handleCreateFolder = async (node: FileNode | null) => {
    const parentPath = node ? node.path : '';
    let newName = 'New Folder';
    let counter = 1;

    const existingNames = notesStore.folderTree
      .filter((n: FileNode) => (parentPath ? n.path.startsWith(`${parentPath}/`) : !n.path.includes('/')))
      .map((n: FileNode) => n.name);

    while (existingNames.includes(newName)) {
      newName = `New IconFolder (${counter})`;
      counter++;
    }

    try {
      await db.createFolder(parentPath, newName, {});
      await notesStore.loadFolderTree();
      const newPath = parentPath ? `${parentPath}/${newName}` : newName;
      setSelectedPath(newPath);
      setEditingPath(newPath);
    } catch (e: unknown) {
      console.error('Failed to create folder', e);
    }
  };

  const handleInlineRename = async (payload: { node: FileNode; newName: string }) => {
    const { node, newName } = payload;
    setEditingPath(null);

    const trimmedName = newName.trim();
    if (!trimmedName || trimmedName === node.name) return;

    try {
      await db.renameItem(node.path, trimmedName);
      const parentPath = node.path.includes('/') ? node.path.substring(0, node.path.lastIndexOf('/')) : '';
      const newPath = parentPath ? `${parentPath}/${trimmedName}` : trimmedName;
      await notesStore.updateNotebookId(node.path, newPath);
      await notesStore.loadFolderTree();
      if (selectedPath === node.path) {
        setSelectedPath(newPath);
      }
    } catch (e: unknown) {
      console.error('Failed to rename folder', e);
    }
  };

  const confirmMove = () => {
    if (!isValidSelection) return;
    onMove(selectedPath);
    onOpenChange(false);
  };

  return (
    <Dialog open={isOpen} onOpenChange={onOpenChange}>
      <DialogContent className="overflow-hidden">
        <DialogHeader>
          <DialogTitle>{mode === 'duplicate' ? 'Duplicate to folder' : 'Move to folder'}</DialogTitle>
          <DialogDescription>
            {mode === 'duplicate'
              ? 'Select destination folder to duplicate the document'
              : 'Select destination folder to move the document'}
          </DialogDescription>
        </DialogHeader>

        <Flex className="overflow-x-hidden overflow-y-auto max-h-96" direction="col" gap="xs">
          <SidebarMenu>
            <ContextMenu>
              <ContextMenuTrigger asChild>
                <SidebarMenuItem className="group/menu-item">
                  <Box className="w-full relative group/row">
                    <SidebarMenuButton
                      isActive={selectedPath === 'default'}
                      onClick={() => setSelectedPath('default')}
                      className="group/menu-button w-full justify-between"
                    >
                      <div className="relative w-4 h-4 flex-shrink-0">
                        <div className="absolute inset-0 flex items-center justify-center">
                          <IconFolder size="16" className="flex-shrink-0" />
                        </div>
                      </div>
                      <span className="truncate flex-1 min-w-0 text-left">Home</span>
                    </SidebarMenuButton>
                  </Box>
                </SidebarMenuItem>
              </ContextMenuTrigger>
              <ContextMenuContent className="w-32">
                <ContextMenuItem
                  className="cursor-pointer gap-2 text-sm hover:bg-accent text-foreground"
                  onSelect={() => handleCreateFolder(null)}
                >
                  <IconFolder size="18" className="flex-shrink-0" />
                  <Text as="span">New Folder</Text>
                </ContextMenuItem>
              </ContextMenuContent>
            </ContextMenu>

            {notesStore.folderTree
              .filter((node: FileNode) => node.path !== 'diary' && !node.path.startsWith('diary/'))
              .map((node: FileNode) => (
                <FileTreeItem
                  key={node.path}
                  node={node}
                  level={0}
                  selectableMode
                  selectedPath={selectedPath}
                  editingPath={editingPath}
                  onSelect={setSelectedPath}
                  onOpenCreateModal={handleCreateFolder}
                  onInlineRename={handleInlineRename}
                />
              ))}
          </SidebarMenu>
        </Flex>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={confirmMove} disabled={!isValidSelection}>
            {mode === 'duplicate' ? 'Duplicate Here' : 'Move Here'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
