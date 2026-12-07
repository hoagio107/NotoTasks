import type { FileNode, NoteMetadata } from '@/api/db';

export interface AllDocsViewProps {
  subfolders: FileNode[];
  sortedNotes: NoteMetadata[];
  selectedIds: Set<string>;
  isSelectingMode: boolean;
  handleOpenEditModal: (node: FileNode) => void;
  handleOpenCreateModal: (node: FileNode) => void;
  handleSimpleRename: (node: FileNode) => void;
  handleOpenMoveModal: (node: FileNode) => void;
  openFolder: (path: string) => void;
  openNote: (id: string) => void;
  handleToggleSelect: (id: string) => void;
}
