import { type FileNode, type NoteMetadata } from '@/api/db';
import { IconFolder, IconFileDescription, IconDots } from '@tabler/icons-react';

import { useState, useMemo } from 'react';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';
import { useNotesStore } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';
import { Collapsible, CollapsibleTrigger, CollapsibleContent } from '../ui/collapsible';
import { FolderTreeContextMenu } from './FolderTreeContextMenu';

import { SidebarGroup, SidebarGroupLabel, SidebarGroupContent, SidebarMenu, SidebarMenuItem, SidebarMenuButton, SidebarMenuAction } from '../ui/sidebar';


interface StarredListProps {
  onOpenEditModal: (folder: FileNode) => void;
  onOpenMoveModal: (node: FileNode) => void;
  onStartRename: (path: string) => void;
}

export function StarredList({ onOpenEditModal, onOpenMoveModal, onStartRename }: StarredListProps) {
  const { index, folderTree, filterMode, selectedFolderPath, selectedItemId, activeNoteId, openFolder, selectItem, openNote } = useNotesStore(
    useShallow(s => ({
      index: s.index,
      folderTree: s.folderTree,
      filterMode: s.filterMode,
      selectedFolderPath: s.selectedFolderPath,
      selectedItemId: s.selectedItemId,
      activeNoteId: s.activeNoteId,
      openFolder: s.openFolder,
      selectItem: s.selectItem,
      openNote: s.openNote,
    }))
  );
  const [isExpanded, setIsExpanded] = useState(true);

  const starredNoteNodes = useMemo(() => {
    const nodes: FileNode[] = [];
    for (const note of index?.notes ?? []) {
      if (note.isFavorite && !note.isTrashed && !note.isTemplate) {
        nodes.push({ noteId: note.id, name: note.title, isDir: false, path: '' });
      }
    }
    return nodes;
  }, [index]);

  const starredFolders = useMemo(() => {
    const folders: FileNode[] = [];
    const traverse = (nodes: FileNode[]) => {
      for (const node of nodes) {
        if (node.isDir) {
          if (node.meta?.isFavorite) folders.push(node);
          if (node.children) traverse(node.children as FileNode[]);
        }
      }
    };
    traverse(folderTree);
    return folders;
  }, [folderTree]);

  const hasStarredItems = starredFolders.length > 0 || starredNoteNodes.length > 0;

  const handleMoreClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    // Action is handled by ContextMenu trigger implicitly via standard Radix UI behavior
    // when clicked or right-clicked.
  };

  return (
    <SidebarGroup>
      <Collapsible open={isExpanded} onOpenChange={setIsExpanded} className="group/collapsible">
        <CollapsibleTrigger asChild>
          <SidebarGroupLabel className="cursor-pointer hover:text-sidebar-foreground w-full transition-colors">
            <span className="flex-1 text-left">Starred</span>
          </SidebarGroupLabel>
        </CollapsibleTrigger>
        
        <CollapsibleContent className="overflow-hidden data-closed:animate-collapsible-up data-open:animate-collapsible-down data-popup-open:animate-collapsible-down">
          <SidebarGroupContent>
            {hasStarredItems ? (
              <SidebarMenu className="gap-0">
                {starredFolders.map(folder => (
                  <SidebarMenuItem key={`folder-${folder.path}`}>
                    <FolderTreeContextMenu 
                      node={folder}
                      onOpenEditModal={() => onOpenEditModal(folder)}
                      onOpenMoveModal={() => onOpenMoveModal(folder)}
                      onStartRename={onStartRename}
                    >
                      <Box className="w-full relative">
                        <SidebarMenuButton
                          isActive={filterMode === 'folder' && selectedFolderPath === folder.path}
                          onClick={() => openFolder(folder.path)}
                        >
                          <IconFolder size="16" className="flex-shrink-0" />
                          <span className="truncate flex-1 min-w-0 text-left">{folder.name}</span>
                        </SidebarMenuButton>
                        <SidebarMenuAction showOnHover onClick={handleMoreClick}>
                          <IconDots />
                        </SidebarMenuAction>
                      </Box>
                    </FolderTreeContextMenu>
                  </SidebarMenuItem>
                ))}
                
                {starredNoteNodes.map(note => (
                  <SidebarMenuItem key={`note-${note.noteId}`}>
                    <FolderTreeContextMenu 
                      node={note}
                      onOpenMoveModal={() => onOpenMoveModal(note)}
                      onStartRename={onStartRename}
                    >
                      <Box className="w-full relative">
                        <SidebarMenuButton
                          isActive={selectedItemId === note.noteId || activeNoteId === note.noteId}
                          onClick={() => selectItem(note.noteId as string)}
                          onDoubleClick={() => openNote(note.noteId as string)}
                        >
                          <IconFileDescription size="16" className="flex-shrink-0" />
                          <span className="truncate flex-1 min-w-0 text-left">
                            {(() => {
                              const foundNote = index?.notes.find((n: NoteMetadata) => n.id === note.noteId);
                              return foundNote ? (foundNote.title || 'Untitled Note') : (note.name || 'Untitled Note');
                            })()}
                          </span>
                        </SidebarMenuButton>
                        <SidebarMenuAction showOnHover onClick={handleMoreClick}>
                          <IconDots />
                        </SidebarMenuAction>
                      </Box>
                    </FolderTreeContextMenu>
                  </SidebarMenuItem>
                ))}
              </SidebarMenu>
            ) : (
              <Text as="p" className="px-3 text-xs text-muted-foreground italic mb-2">Star Docs to keep them close</Text>
            )}
          </SidebarGroupContent>
        </CollapsibleContent>
      </Collapsible>
    </SidebarGroup>
  );
}
