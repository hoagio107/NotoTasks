import React from 'react';
import { Box } from '@/components/ui/Box';
import { FolderTreeContextMenu } from '@/components/sidebar/FolderTreeContextMenu';
import { FolderCard } from '@/components/home/FolderCard';
import { DocumentPreviewCard } from '@/components/home/DocumentPreviewCard';
import type { FileNode } from '@/api/db';
import type { AllDocsViewProps } from './types';

export function AllDocsGridView({
  subfolders,
  sortedNotes,
  selectedIds,
  isSelectingMode,
  handleOpenEditModal,
  handleOpenCreateModal,
  handleSimpleRename,
  handleOpenMoveModal,
  openFolder,
  openNote,
  handleToggleSelect,
}: AllDocsViewProps) {
  return (
    <Box className="grid grid-document-cards gap-6">
      {/* Subfolders */}
      {subfolders.map(folder => (
        <FolderTreeContextMenu
          key={folder.path}
          node={folder}
          onOpenEditModal={() => handleOpenEditModal(folder)}
          onOpenCreateModal={() => handleOpenCreateModal(folder)}
          onStartRename={() => handleSimpleRename(folder)}
          onOpenMoveModal={() => handleOpenMoveModal(folder)}
        >
          <FolderCard 
            node={{ id: folder.path, name: folder.name, meta: folder.meta }}
            onClick={(e) => {
              if (selectedIds.size > 0 || isSelectingMode) {
                e.preventDefault();
                e.stopPropagation();
                handleToggleSelect(folder.path);
              } else {
                openFolder(folder.path);
              }
            }}
            data-selection-id={folder.path}
            className="selectable-item"
            selected={selectedIds.has(folder.path)}
          />
        </FolderTreeContextMenu>
      ))}
      
      {/* Notes */}
      {sortedNotes.map(note => {
        const noteNode: FileNode = { name: note.title || 'Untitled Note', path: '', isDir: false, noteId: note.id };
        return (
          <FolderTreeContextMenu
            key={note.id}
            node={noteNode}
            onStartRename={() => handleSimpleRename(noteNode)}
            onOpenMoveModal={() => handleOpenMoveModal(noteNode)}
          >
            <DocumentPreviewCard 
              note={note}
              onClick={(e) => {
                if (selectedIds.size > 0 || isSelectingMode) {
                  e.preventDefault();
                  e.stopPropagation();
                  handleToggleSelect(note.id);
                } else {
                  openNote(note.id);
                }
              }}
              data-selection-id={note.id}
              className="selectable-item"
              selected={selectedIds.has(note.id)}
            />
          </FolderTreeContextMenu>
        );
      })}
    </Box>
  );
}
