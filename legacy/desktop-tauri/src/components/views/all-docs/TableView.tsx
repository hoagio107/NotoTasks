import React from 'react';
import { IconFolder, IconFile } from '@tabler/icons-react';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { cn } from '@/lib/utils';
import { FolderTreeContextMenu } from '@/components/sidebar/FolderTreeContextMenu';
import type { FileNode } from '@/api/db';
import type { AllDocsViewProps } from './types';

export function AllDocsTableView({
  subfolders,
  sortedNotes,
  selectedIds,
  handleOpenEditModal,
  handleOpenCreateModal,
  handleSimpleRename,
  handleOpenMoveModal,
  openFolder,
  openNote,
}: AllDocsViewProps) {
  return (
    <Box className="flex flex-col w-full gap-2">
      {/* Table Header */}
      <Box className="grid grid-cols-8 gap-4 px-4 py-2 text-xs font-medium text-muted-foreground border-b border-border">
        <Box className="col-span-3">Name</Box>
        <Box className="col-span-2">Location</Box>
        <Box className="col-span-1">Last Viewed</Box>
        <Box className="col-span-1">Updated</Box>
        <Box className="col-span-1">Created</Box>
      </Box>

      {/* Subfolders in Table */}
      {subfolders.map((folder, index) => (
        <React.Fragment key={folder.path}>
          <FolderTreeContextMenu
            node={folder}
            onOpenEditModal={() => handleOpenEditModal(folder)}
            onOpenCreateModal={() => handleOpenCreateModal(folder)}
            onStartRename={() => handleSimpleRename(folder)}
            onOpenMoveModal={() => handleOpenMoveModal(folder)}
          >
            <Box 
              onClick={() => openFolder(folder.path)}
              data-selection-id={folder.path}
              className={cn("selectable-item grid grid-cols-8 gap-4 px-4 py-3 items-center hover:bg-muted/50 active:bg-muted/80 data-[state=open]:bg-muted/80 cursor-pointer rounded-md transition-colors",
                selectedIds.has(folder.path) && "bg-muted border-ring ring-2 ring-inset ring-ring/50"
              )}
            >
            <Flex align="center" className="gap-3 overflow-hidden col-span-3">
              <Flex className="h-8 w-8 shrink-0 items-center justify-center rounded bg-muted">
                <IconFolder className="h-4 w-4" strokeWidth={1.5} />
              </Flex>
              <Text className="font-medium truncate">{folder.name}</Text>
            </Flex>
            <Text variant="muted" className="text-sm truncate col-span-2">-</Text>
            <Text variant="muted" className="text-sm truncate col-span-1">-</Text>
            <Text variant="muted" className="text-sm truncate col-span-1">-</Text>
            <Text variant="muted" className="text-sm truncate col-span-1">-</Text>
          </Box>
        </FolderTreeContextMenu>
        {(index < subfolders.length - 1 || sortedNotes.length > 0) && (
          <div className="h-px bg-border w-full" />
        )}
        </React.Fragment>
      ))}
      
      {/* Notes in Table */}
      {sortedNotes.map((note, index) => {
        const noteNode: FileNode = { name: note.title || 'Untitled Note', path: '', isDir: false, noteId: note.id };
        return (
          <React.Fragment key={note.id}>
            <FolderTreeContextMenu
              node={noteNode}
            onStartRename={() => handleSimpleRename(noteNode)}
            onOpenMoveModal={() => handleOpenMoveModal(noteNode)}
          >
            <Box 
              onClick={() => openNote(note.id)}
              data-selection-id={note.id}
              className={cn("selectable-item grid grid-cols-8 gap-4 px-4 py-3 items-center hover:bg-muted/50 active:bg-muted/80 data-[state=open]:bg-muted/80 cursor-pointer rounded-md transition-colors",
                selectedIds.has(note.id) && "bg-muted border-ring ring-2 ring-inset ring-ring/50"
              )}
            >
            <Flex align="center" className="gap-3 overflow-hidden col-span-3">
              {note.icon ? (
                note.icon.startsWith('http') || note.icon.startsWith('data:') ? (
                  <Box as="img" src={note.icon} className="h-8 w-8 shrink-0 rounded object-cover border border-border" alt="Avatar" />
                ) : (
                  <Flex className="h-8 w-8 shrink-0 items-center justify-center rounded bg-muted/50 border border-border/50 text-lg">
                    {note.icon}
                  </Flex>
                )
              ) : (
                <Flex className="h-8 w-8 shrink-0 items-center justify-center rounded bg-muted/50 border border-border/50 text-muted-foreground">
                  <IconFile className="h-4 w-4" strokeWidth={1.5} />
                </Flex>
              )}
              <Box className="flex-1 overflow-hidden">
                <Text className="font-medium truncate block">{note.title || 'Untitled Note'}</Text>
                <Text variant="muted" className="text-xs truncate block mt-0.5">
                  {note.tags && note.tags.length > 0 ? note.tags.join(', ') : 'No content'}
                </Text>
              </Box>
            </Flex>
              
              <Text variant="muted" className="text-sm truncate col-span-2">
                {note.notebookId === 'default' ? 'Default Notebook' : note.notebookId.split('/').join(' > ')}
              </Text>
              
              <Text variant="muted" className="text-sm truncate col-span-1">-</Text>
              
              <Text variant="muted" className="text-sm truncate col-span-1">
                {new Date(note.updatedAt).toLocaleDateString()}
              </Text>
              
              <Text variant="muted" className="text-sm truncate col-span-1">
                {new Date(note.createdAt).toLocaleDateString()}
              </Text>
            </Box>
          </FolderTreeContextMenu>
          {index < sortedNotes.length - 1 && (
            <div className="h-px bg-border w-full" />
          )}
        </React.Fragment>
        );
      })}
    </Box>
  );
}
