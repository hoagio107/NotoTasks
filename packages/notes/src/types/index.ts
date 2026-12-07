/**
 * Pure Knowledge Base domain types — 100% file-compatible with NotoPlus Desktop Vault
 * (`.localnote/index.json`, `.localnote/links.json`, `.localnote/diary-index.json`,
 * `Workspace/.../note-*.json`, `diary/*.json`, `attachments/*`).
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

export interface LinksEntry {
  outgoing: string[];
  incoming: string[];
}

export type LinksIndex = Record<string, LinksEntry>;

export interface FolderMeta {
  description?: string;
  isFavorite?: boolean;
}

export interface FileNode {
  name: string;
  path: string;
  isDir: boolean;
  children?: FileNode[];
  noteId?: string;
  meta?: FolderMeta;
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

export interface BlockNoteStyles {
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
  strike?: boolean;
  code?: boolean;
  textColor?: string;
  backgroundColor?: string;
}

export interface BlockNoteInlineText {
  type: 'text';
  text: string;
  styles: BlockNoteStyles;
}

export interface BlockNoteInlineLink {
  type: 'link';
  href: string;
  content: BlockNoteInlineText[];
}

export interface BlockNoteInlineCustom {
  type: string;
  props?: Record<string, unknown>;
  content?: unknown;
}

export type BlockNoteInlineNode =
  | BlockNoteInlineText
  | BlockNoteInlineLink
  | BlockNoteInlineCustom;

export interface BlockNoteBlock {
  id: string;
  type: string;
  props?: Record<string, unknown>;
  content?: BlockNoteInlineNode[] | Record<string, unknown>;
  children?: BlockNoteBlock[];
}

export type MobileBlockKind =
  | 'paragraph'
  | 'heading'
  | 'bulletListItem'
  | 'numberedListItem'
  | 'checkListItem'
  | 'quote'
  | 'codeBlock'
  | 'image'
  | 'divider'
  | 'preserved';

export interface MobileBlockItem {
  id: string;
  kind: MobileBlockKind;
  /** Editable markdown-like inline text (bold/italic/code/[[Title|id]]/#tag). */
  text: string;
  /** Original structured inline nodes for rich Reading View rendering. */
  inlineNodes: BlockNoteInlineNode[];
  headingLevel?: 1 | 2 | 3;
  isChecked?: boolean;
  language?: string;
  imageUrl?: string;
  caption?: string;
  indentLevel: number;
  /** Exact BlockNote type for Desktop-only preserved blocks (e.g. 'whiteboard', 'table', 'math'). */
  preservedType?: string;
  /** Human-readable preview text for preserved blocks. */
  preservedSummary?: string;
  /** Original raw BlockNote block preserved verbatim for lossless round-trip. */
  rawBlock?: BlockNoteBlock;
  /** Marks whether user edited this block on mobile (untouched blocks emit original inline nodes). */
  isDirty?: boolean;
}

export interface NoteHeadingOutline {
  id: string;
  level: 1 | 2 | 3;
  text: string;
  blockIndex: number;
}

export interface VaultEntryStat {
  name: string;
  relPath: string;
  isDir: boolean;
  mtimeMs: number;
  size: number;
}

export interface VaultLocationInfo {
  uri: string;
  displayName: string;
  isExternalSaf: boolean;
}

export interface IVaultStorageAdapter {
  getVaultInfo(): Promise<VaultLocationInfo>;
  pickExternalVault(): Promise<VaultLocationInfo | null>;
  resetToInternalVault(): Promise<VaultLocationInfo>;
  ensureStructure(): Promise<void>;
  readText(relPath: string): Promise<string | null>;
  writeText(relPath: string, content: string): Promise<void>;
  deleteEntry(relPath: string, isDir: boolean): Promise<void>;
  createDir(relPath: string): Promise<void>;
  moveEntry(fromRelPath: string, toRelPath: string): Promise<void>;
  listWorkspaceEntries(): Promise<VaultEntryStat[]>;
  importAttachment(sourceUri: string, suggestedName: string): Promise<string | null>;
  resolveAttachmentUri(relPath: string): Promise<string | null>;
}
