/**
 * db/types.ts
 *
 * All shared TypeScript types and interfaces for the database layer.
 * Extracted from db.ts to allow domain slice files to import without circular deps.
 */

export interface NoteMetadata {
  id: string;
  notebookId: string;
  title: string;
  createdAt: number;
  updatedAt: number;
  isLocked?: boolean;
  coverImage?: string;
  coverHeight?: 'small' | 'medium' | 'large';
  coverPosition?: number;
  isArchived?: boolean;
  isTrashed?: boolean;
  isFavorite?: boolean;
  isTemplate?: boolean;
  tags?: string[];
  inlineTags?: string[];
  bulletLevelStyles?: string[];
  icon?: string;
  separatorStyle?: 'line' | 'dots' | 'wave';
  isWidePage?: boolean;
  documentColor?: string;
  textColor?: string;
  fontFamily?: string;
  fontStyle?: 'default' | 'serif' | 'mono';
}

export interface DiaryLocation {
  lat: number;
  lng: number;
  address: string;
}

export interface DiaryMetadata {
  id: string;
  title: string;
  emotion: string;
  weather?: string;
  location?: string | DiaryLocation;
  tags?: string[];
  createdAt: number;
  updatedAt: number;
}

export interface DiaryIndexData {
  diaries: DiaryMetadata[];
  lastSync: number;
}

export interface MediaFile {
  url: string;
  /** Relative path from mediaDir, e.g., 'images/file.png' or just 'file.png' */
  id: string;
  name: string;
  isDir: boolean;
  size: number;
  createdAt: number;
  type: string;
}

export interface FileNode {
  name: string;
  path: string;
  isDir: boolean;
  children?: FileNode[];
  noteId?: string;
  meta?: {
    description?: string;
    isFavorite?: boolean;
  };
}

export interface Notebook {
  id: string;
  name: string;
}

export interface AppTab {
  id: string;
  type: 'all-docs' | 'editor' | 'tasks' | 'diary';
  noteId?: string;
  groupId?: string;
  isPinned?: boolean;
  closedAt?: number;
}

export interface SavedTabGroup {
  id: string;
  name: string;
  color: string;
  tabs: AppTab[];
  updatedAt: number;
}

export interface IndexData {
  notebooks: Notebook[];
  notes: NoteMetadata[];
  templates?: NoteMetadata[];
  lastSync: number;
}

/** Per-note entry in the links index */
export interface LinksEntry {
  /** Note IDs this note links TO */
  outgoing: string[];
  /** Note IDs that link TO this note */
  incoming: string[];
}

/** Map of noteId → links entry */
export type LinksIndex = Record<string, LinksEntry>;
