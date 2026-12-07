export interface NoteMetadata {
  id: string;
  notebookId: string;
  title: string;
  createdAt: number;
  updatedAt: number;
  isLocked?: boolean;
  coverImage?: string;
  coverPosition?: number;
  coverHeight?: 'small' | 'medium' | 'large';
  isTrashed?: boolean;
  isFavorite?: boolean;
  isTemplate?: boolean;
  fontStyle?: 'default' | 'serif' | 'mono';
  tags?: string[];
  bulletLevelStyles?: string[];
  icon?: string;
}

export interface MediaFile {
  url: string;
  id: string; // relative path from mediaDir, e.g., 'images/file.png' or just 'file.png'
  name: string;
  isDir: boolean;
  size: number;
  createdAt: number;
  type: string;
}

export interface Notebook {
  id: string;
  name: string;
}

export interface IndexData {
  notebooks: Notebook[];
  notes: NoteMetadata[];
  templates?: NoteMetadata[];
  lastSync: number;
}

export interface AppTab {
  id: string;
  type: 'all-docs' | 'editor';
  noteId?: string;
}

export interface Toast {
  id: string;
  message: string;
  type?: 'success' | 'error' | 'info';
  duration?: number;
}

export interface CustomFont {
  label: string;
  value: string;
  fileName?: string;
  data?: ArrayBuffer;
}

export interface CommentMessage {
  id: string;
  text: string;
  author: string;
  createdAt: number;
  resolved?: boolean;
  attachments?: unknown[];
}

export interface CommentThread {
  id: string;
  noteId: string;
  resolved: boolean;
  messages: CommentMessage[];
}
