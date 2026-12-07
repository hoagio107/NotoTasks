import { IconCheck } from '@tabler/icons-react';
import { useMemo } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { generateId } from '@notoplus/core';
import { Text } from '@/components/ui/Text';
import {
  ContextMenu,
  ContextMenuTrigger,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuSub,
  ContextMenuSubTrigger,
  ContextMenuSubContent,
} from '@/components/ui/context-menu';
import { useNotesStore } from '@/stores/useNotesStore';
import { useDialogStore } from '@/stores/useDialogStore';
import { db, type FileNode } from '@/api/db';
import {
  buildContextMenuOptions,
  confirmAndDeleteNode,
  duplicateNoteItem,
  isSortOptionValue,
  type MenuOption,
} from './folderTreeMenuHelpers';

interface FolderTreeContextMenuProps {
  node: FileNode | null;
  selectableMode?: boolean;
  children: React.ReactNode;
  onOpenEditModal?: () => void;
  onOpenCreateModal?: () => void;
  onStartRename?: (path: string) => void;
  onOpenMoveModal?: () => void;
  onCreatedNewDoc?: (path: string) => void;
}

export function FolderTreeContextMenu({
  node,
  selectableMode: isSelectableMode = false,
  children,
  onOpenEditModal,
  onOpenCreateModal,
  onStartRename,
  onOpenMoveModal,
  onCreatedNewDoc,
}: FolderTreeContextMenuProps) {
  const {
    index,
    sortOrder,
    createNote,
    loadFolderTree,
    openNote,
    openFolder,
    toggleNoteFavorite,
    setSortOrder,
    checkIfNoteHasLinks,
    deleteNote,
    deleteFolder,
  } = useNotesStore(
    useShallow((s) => ({
      index: s.index,
      sortOrder: s.sortOrder,
      createNote: s.createNote,
      loadFolderTree: s.loadFolderTree,
      openNote: s.openNote,
      openFolder: s.openFolder,
      toggleNoteFavorite: s.toggleNoteFavorite,
      setSortOrder: s.setSortOrder,
      checkIfNoteHasLinks: s.checkIfNoteHasLinks,
      deleteNote: s.deleteNote,
      deleteFolder: s.deleteFolder,
    })),
  );
  const confirmDialog = useDialogStore((s) => s.confirm);

  const contextMenuOptions = useMemo(
    () => buildContextMenuOptions(node, isSelectableMode, index),
    [node, isSelectableMode, index],
  );

  const handleOpenInMainView = (targetNode: FileNode) => {
    if (targetNode.noteId) {
      openNote(targetNode.noteId);
    } else if (targetNode.isDir) {
      openFolder(targetNode.path);
    }
  };

  const handleToggleStar = async (targetNode: FileNode, isFolder: boolean) => {
    if (isFolder && targetNode.isDir) {
      await db.updateFolderMeta(targetNode.path, { isFavorite: !targetNode.meta?.isFavorite });
      await loadFolderTree();
      return;
    }
    if (targetNode.noteId && index) {
      const targetNote = index.notes.find((nn) => nn.id === targetNode.noteId);
      if (targetNote) {
        toggleNoteFavorite(targetNode.noteId, !targetNote.isFavorite);
      }
    }
  };

  const handleCreateNewDoc = async (targetNode: FileNode) => {
    const newNoteId = await createNote(targetNode.path, 'Untitled Note');
    await loadFolderTree();
    const newPath = targetNode.path ? `${targetNode.path}/note-${newNoteId}.json` : `note-${newNoteId}.json`;
    onCreatedNewDoc?.(newPath);
  };

  const handleSelect = async (option: MenuOption) => {
    if (!node) return;
    if (isSortOptionValue(option.value)) {
      setSortOrder(option.value);
      return;
    }

    const simpleCallbacks: Record<string, (() => void) | undefined> = {
      edit: onOpenEditModal,
      rename: () => onStartRename?.(node.path),
      new_folder: onOpenCreateModal,
      move_to: onOpenMoveModal,
      open_in_main_view: () => handleOpenInMainView(node),
    };

    const simpleHandler = option.value ? simpleCallbacks[option.value] : undefined;
    if (simpleHandler) {
      simpleHandler();
      return;
    }

    if (option.value === 'new_doc') {
      await handleCreateNewDoc(node);
    } else if (option.value === 'star' || option.value === 'star_folder') {
      await handleToggleStar(node, option.value === 'star_folder');
    } else if (option.value === 'duplicate' && node.noteId && index) {
      await duplicateNoteItem(node.noteId, index, loadFolderTree);
    } else if (option.value === 'delete') {
      await confirmAndDeleteNode({
        node,
        checkIfNoteHasLinks,
        confirm: confirmDialog,
        deleteNote,
        deleteFolder,
        loadFolderTree,
      });
    }
  };

  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>{children}</ContextMenuTrigger>
      <ContextMenuContent className={isSelectableMode ? 'w-32' : 'w-56'}>
        {contextMenuOptions.map((option: MenuOption) => {
          if (option.divider) {
            return <ContextMenuSeparator key={`sep-${option.id || generateId()}`} />;
          }

          if (option.hasSubmenu) {
            const Icon = option.icon;
            return (
              <ContextMenuSub key={option.value}>
                <ContextMenuSubTrigger className="cursor-pointer gap-2 text-sm hover:bg-accent transition-colors rounded-sm px-3 py-1 flex items-center outline-none text-foreground data-open:bg-accent data-popup-open:bg-accent data-open:text-accent-foreground data-popup-open:text-accent-foreground active:scale-95 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
                  {Icon && <Icon size="18" className="flex-shrink-0" />}
                  <Text className="truncate flex-1">{option.label}</Text>
                </ContextMenuSubTrigger>
                <ContextMenuSubContent className="w-56 bg-background border border-border shadow-lg rounded-lg p-1">
                  {option.options?.map((subOption: MenuOption) => (
                    <ContextMenuItem
                      key={subOption.value}
                      className="cursor-pointer gap-2 text-sm hover:bg-accent transition-colors rounded-sm px-3 py-1 flex items-center outline-none text-foreground active:scale-95"
                      onSelect={() => handleSelect(subOption)}
                    >
                      {subOption.icon && <subOption.icon size="18" className="flex-shrink-0 text-foreground" />}
                      <Text className="truncate flex-1">{subOption.label}</Text>
                      {sortOrder === subOption.value && <IconCheck size="16" className="ml-auto" />}
                    </ContextMenuItem>
                  ))}
                </ContextMenuSubContent>
              </ContextMenuSub>
            );
          }

          const Icon = option.icon;
          return (
            <ContextMenuItem
              key={option.value}
              className="cursor-pointer gap-2 text-sm hover:bg-accent transition-colors active:scale-95 text-foreground"
              onSelect={() => handleSelect(option)}
              onClick={() => handleSelect(option)}
            >
              {Icon && <Icon size="18" className="flex-shrink-0" />}
              <Text className="truncate flex-1" style={{ color: 'inherit' }}>
                {option.label}
              </Text>
            </ContextMenuItem>
          );
        })}
      </ContextMenuContent>
    </ContextMenu>
  );
}
