import type {
  BlockNoteBlock,
  FileNode,
  LinksIndex,
  MobileBlockItem,
  Notebook,
  NoteMetadata,
  VaultLocationInfo,
} from '../types';
import type { NoteSearchHit } from '../utils/notesSearch';

export interface NotesStoreState {
  isInitialized: boolean;
  isScanning: boolean;
  vaultError: string | null;
  vaultInfo: VaultLocationInfo | null;
  lastScannedAt: number;
  notebooks: Notebook[];
  notes: NoteMetadata[];
  templates: NoteMetadata[];
  folderTree: FileNode[];
  linksIndex: LinksIndex;
  activeNoteId: string | null;
  activeBlocks: MobileBlockItem[];
  isActiveNoteLoading: boolean;
  recentNoteIds: string[];
  plainTextById: Record<string, string>;

  initVault: () => Promise<void>;
  rescanVault: () => Promise<void>;
  pickExternalVault: () => Promise<boolean>;
  resetToInternalVault: () => Promise<void>;
  openNote: (noteId: string) => Promise<void>;
  closeActiveNote: () => void;
  saveActiveNoteBlocks: (items: MobileBlockItem[]) => Promise<void>;
  createNote: (notebookId?: string, title?: string, initialBlocks?: BlockNoteBlock[]) => Promise<NoteMetadata>;
  updateNoteMetadata: (noteId: string, patch: Partial<NoteMetadata>) => Promise<void>;
  toggleFavorite: (noteId: string) => Promise<void>;
  toggleLock: (noteId: string) => Promise<void>;
  moveNoteToFolder: (noteId: string, targetNotebookId: string) => Promise<void>;
  duplicateNote: (noteId: string) => Promise<NoteMetadata | null>;
  trashNote: (noteId: string) => Promise<void>;
  restoreNote: (noteId: string) => Promise<void>;
  permanentlyDeleteNote: (noteId: string) => Promise<void>;
  emptyTrash: () => Promise<void>;
  createFolder: (parentPath: string, name: string) => Promise<string>;
  renameFolder: (relPath: string, newName: string) => Promise<void>;
  deleteFolder: (relPath: string) => Promise<void>;
  searchNotes: (query: string) => NoteSearchHit[];
  ensureSearchPlainTextLoaded: () => Promise<void>;
  importAttachment: (sourceUri: string, suggestedName: string) => Promise<string | null>;
  resolveAttachmentUri: (relPath: string) => Promise<string | null>;
}
