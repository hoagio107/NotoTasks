import { type FileNode } from '@/api/db';
import { IconPlus, IconFolderPlus, IconFileDescription } from '@tabler/icons-react';

import { useState, useEffect, useCallback } from 'react';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';
import { useNotesStore } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';
import { useTranslation } from '@/i18n';

import { FileTreeItem } from './FileTreeItem';
import { FolderEditModal } from './FolderEditModal';
import { MoveToFolderModal } from './MoveToFolderModal';
import { StarredList } from './StarredList';
import { useFolderOperations } from '@/hooks/useFolderOperations';
import { SidebarGroup, SidebarGroupLabel, SidebarGroupAction, SidebarGroupContent, SidebarMenu } from '../ui/sidebar';

import { Collapsible, CollapsibleTrigger, CollapsibleContent } from '../ui/collapsible';
import { DropdownMenu, DropdownMenuTrigger, DropdownMenuContent, DropdownMenuItem } from '../ui/dropdown-menu';



export function FolderTree() {
  const { folderTree, loadFolderTree, createNote } = useNotesStore(
    useShallow(s => ({
      folderTree: s.folderTree,
      loadFolderTree: s.loadFolderTree,
      createNote: s.createNote,
    }))
  );
  const { t } = useTranslation();
  const [isExpanded, setIsExpanded] = useState(true);
  const [isNewDocFolderOpen, setIsNewDocFolderOpen] = useState(false);

  const {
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
    handleMoveToFolder
  } = useFolderOperations('');

  const [isReady, setIsReady] = useState(false);

  useEffect(() => {
    loadFolderTree();
  }, [loadFolderTree]);

  useEffect(() => {
    if (folderTree.length > 0 && !isReady) {
      setIsReady(true);
    }
  }, [folderTree, isReady]);

  // const findFolderPathsForItem = (nodes: FileNode[], targetId: string, currentPath: string[] = []): string[] => {
  //   for (const node of nodes) {
  //     if (node.noteId === targetId) {
  //        return currentPath;
  //     }
  //     if (node.path === targetId) {
  //        return currentPath;
  //     }
  //     if (node.isDir && node.children) {
  //        const foundPaths = findFolderPathsForItem(node.children, targetId, [...currentPath, node.path]);
  //        if (foundPaths.length > 0) return foundPaths;
  //     }
  //   }
  //   return [];
  // };

  const createNewRootFolder = () => {
    setActiveContextNode(null);
    setModalMode('create');
    setIsFolderEditModalOpen(true);
  };

  const createNewRootDoc = async () => {
    const newNoteId = await createNote('', t.sidebar.untitledNote);
    await loadFolderTree();
    setEditingNodePath(`note-${newNoteId}.json`);
  };

  const handleTreeContextMenu = useCallback(({ node }: { event: unknown; node: FileNode }) => {
    setActiveContextNode(node);
  }, [setActiveContextNode]);

  return (
    <>
      <StarredList 
        onOpenEditModal={handleOpenEditModal}
        onOpenMoveModal={handleOpenMoveModal}
        onStartRename={setEditingNodePath}
      />
      
      <Collapsible open={isExpanded} onOpenChange={setIsExpanded} className="group/collapsible">
        <SidebarGroup>
            <CollapsibleTrigger asChild>
              <SidebarGroupLabel className="cursor-pointer hover:text-sidebar-foreground w-full transition-colors">
                <span className="flex-1 text-left">{t.sidebar.folders}</span>
              </SidebarGroupLabel>
            </CollapsibleTrigger>

            <DropdownMenu open={isNewDocFolderOpen} onOpenChange={setIsNewDocFolderOpen}>
              <DropdownMenuTrigger render={
                <SidebarGroupAction title={t.common.create}>
                  <IconPlus />
                </SidebarGroupAction>
              } />
              <DropdownMenuContent className="w-40" align="start">
                <DropdownMenuItem 
                  className="cursor-pointer gap-2 text-sm" 
                  onClick={() => { setIsNewDocFolderOpen(false); createNewRootDoc(); }}
                >
                  <IconFileDescription size="18" className="flex-shrink-0" />
                  {t.sidebar.newDoc}
                </DropdownMenuItem>
                <DropdownMenuItem 
                  className="cursor-pointer gap-2 text-sm" 
                  onClick={() => { setIsNewDocFolderOpen(false); createNewRootFolder(); }}
                >
                  <IconFolderPlus size="18" className="flex-shrink-0" />
                  {t.sidebar.newFolder}
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
            
            <CollapsibleContent className="overflow-hidden data-closed:animate-collapsible-up data-open:animate-collapsible-down data-popup-open:animate-collapsible-down">
              <SidebarGroupContent>
                <SidebarMenu className="gap-0">
                  {!folderTree?.length ? (
                    <Box className="px-3 py-1">
                      <Text className="text-xs text-muted-foreground italic">{t.sidebar.noFoldersYet}</Text>
                    </Box>
                  ) : (
                    folderTree
                      .map((node: FileNode) => (
                      <FileTreeItem 
                        key={node.path}
                        node={node} 
                        editingPath={editingNodePath}
                        onContextMenu={handleTreeContextMenu}
                        onInlineRename={handleInlineRename}
                        onOpenEditModal={handleOpenEditModal}
                        onOpenCreateModal={handleOpenCreateModal}
                        onStartRename={setEditingNodePath}
                        onOpenMoveModal={handleOpenMoveModal}
                        onCreatedNewDoc={setEditingNodePath}
                      />
                    ))
                  )}
                </SidebarMenu>
              </SidebarGroupContent>
            </CollapsibleContent>
          </SidebarGroup>
        </Collapsible>

      <FolderEditModal 
        isOpen={isFolderEditModalOpen}
        onOpenChange={setIsFolderEditModalOpen}
        node={activeContextNode} 
        mode={modalMode}
        onUpdate={handleFolderUpdate} 
      />
      
      {isMoveModalOpen && (
        <MoveToFolderModal
          isOpen={isMoveModalOpen}
          onOpenChange={setIsMoveModalOpen}
          activeNode={activeContextNode}
          onMove={handleMoveToFolder}
        />
      )}
    </>
  );
}
