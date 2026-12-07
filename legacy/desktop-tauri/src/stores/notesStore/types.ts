import { type IndexData, type NoteMetadata, type FileNode, type SavedTabGroup, type AppTab } from '@/api/db';

export type { AppTab };

export interface SavedStyle {
  id: string;
  name: string;
  documentColor?: string;
  textColor?: string;
  fontStyle?: 'default' | 'serif' | 'mono';
  coverImage?: string;
  coverHeight?: 'small' | 'medium' | 'large';
  isWidePage?: boolean;
  separatorStyle?: 'line' | 'dots' | 'wave';
}

export interface TabGroup {
  id: string;
  name: string;
  color: string;
  isCollapsed?: boolean;
}

export interface SyncPreferences {
  images: boolean;
  videos: boolean;
  files: boolean;
  audios: boolean;
}

export interface TabViewportSession {
  scrollTop: number;
  activeHeadingId: string | null;
  updatedAt: number;
}

export interface NotesState {
  tabs: AppTab[];
  activeTabId: string;
  index: IndexData | null;
  activeNoteId: string | null;
  activeNoteContent: unknown;
  currentView: 'all-docs' | 'editor' | 'tasks' | 'graph' | 'diary' | 'design-system' | 'user-guide';
  filterMode: 'all' | 'starred' | 'trash' | 'folder' | 'tag' | 'templates';
  selectedFolderPath: string | null;
  selectedItemId: string | null;
  editorSidebarView: 'app' | 'editor';
  isLeftSidebarOpen: boolean;
  isRightSidebarOpen: boolean;
  isPresentMode: boolean;
  isSwitchingTheme?: boolean;
  isDarkMode: boolean;
  isReadOnly: boolean;
  isMarkdownEnabled: boolean;
  searchQuery: string;
  saveStatus: 'idle' | 'saving' | 'saved' | 'error';
  lastSaved: number | null;
  showComments: boolean;
  customStyles: SavedStyle[];
  syncPreferences: SyncPreferences;
  selectedTag: string | null;
  folderTree: FileNode[];
  sortOrder: string;
  viewLayout: 'grid' | 'table' | 'card';
  previewMode: 'cover' | 'content';
  groups: TabGroup[];
  recentlyClosedTabs: AppTab[];
  savedGroups: SavedTabGroup[];
  backlinks: NoteMetadata[];
  tabSessions: Record<string, TabViewportSession>;
  contentRevision: number;
  noteReloadNonce: number;

  // Getters exposed as functions
  activeNote: () => NoteMetadata | null;
  allTags: () => string[];

  // Actions
  loadBacklinks: (noteId: string) => Promise<void>;
  selectItem: (id: string | null) => void;
  setCurrentView: (view: NotesState['currentView']) => void;
  filterByTag: (tag: string | null) => void;
  setSearchQuery: (query: string) => void;
  setSortOrder: (order: string) => void;
  setViewLayout: (layout: 'grid' | 'table' | 'card') => void;
  setPreviewMode: (mode: 'cover' | 'content') => void;
  loadIndex: () => Promise<void>;
  loadSavedGroups: () => Promise<void>;
  syncGroupsToDb: () => Promise<void>;
  loadFolderTree: () => Promise<void>;
  createNote: (notebookId: string, title?: string) => Promise<string>;
  createDailyNote: () => Promise<string>;
  openNote: (noteId: string, preferredTabId?: string) => Promise<void>;
  switchTab: (tabId: string) => Promise<void>;
  closeTab: (tabId: string) => void;
  closeOtherTabs: (keepTabId: string) => void;
  closeAllTabs: () => void;
  openNewHomeTab: () => void;
  goHome: () => void;
  goTemplates: () => void;
  goStarred: () => void;
  goTrash: () => void;
  openFolder: (path: string) => void;
  deleteFolder: (path: string) => Promise<void>;
  goTasks: () => void;
  toggleSidebar: () => void;
  toggleRightSidebar: () => void;
  setPresentMode: (val: boolean) => void;
  toggleDarkMode: () => Promise<void>;
  setThemeMode: (mode: 'light' | 'dark' | 'system') => void;
  initTheme: () => Promise<void>;
  markActiveNoteSaving: () => void;
  saveActiveNoteContent: (content: unknown) => void;
  flushPendingNoteSaves: () => Promise<void>;
  reloadNoteFromDisk: (noteId: string) => Promise<void>;
  getTabScrollTop: (tabId: string) => number;
  setTabScrollTop: (tabId: string, scrollTop: number) => void;
  commitTabSession: (tabId: string, patch: Partial<TabViewportSession>) => void;
  clearTabSession: (tabId: string) => void;
  updateNoteTitle: (noteId: string, title: string) => Promise<void>;
  updateNoteCoverImage: (noteId: string, imageId?: string | null) => Promise<void>;
  toggleLockActiveNote: () => Promise<void>;
  checkIfNoteHasLinks: (noteId: string) => Promise<boolean>;
  duplicateActiveNote: (destinationPath?: string) => Promise<void>;
  trashActiveNote: () => Promise<void>;
  deleteNote: (noteId: string) => Promise<void>;
  restoreNote: (noteId: string) => Promise<void>;
  toggleStarActiveNote: () => Promise<void>;
  toggleTemplateActiveNote: () => Promise<void>;
  toggleNoteFavorite: (noteId: string, isFav: boolean) => Promise<void>;
  moveActiveNote: (newNotebookId: string) => Promise<void>;
  updateNoteTags: (noteId: string, tags: string[]) => Promise<void>;
  moveNoteToFolder: (noteId: string, newNotebookId: string) => Promise<void>;
  updateNotebookId: (oldPath: string, newPath: string) => Promise<void>;
  updateNoteBulletStyles: (styles: string[]) => Promise<void>;
  updateSyncPreferences: (prefs: Partial<SyncPreferences>) => Promise<void>;
  createTemplate: (title?: string) => Promise<string>;
  saveAsTemplate: () => Promise<string | undefined>;
  createNoteFromTemplate: (notebookId: string, templateId: string, title?: string) => Promise<string>;
  deleteTemplate: (templateId: string) => Promise<void>;
  updateTemplateTitle: (templateId: string, title: string) => Promise<void>;
  updateNoteMetadata: (noteId: string, metadata: Partial<NoteMetadata>) => Promise<void>;
  addCustomStyle: (style: Omit<SavedStyle, 'id'>) => Promise<void>;
  updateCustomStyle: (id: string, updates: Partial<SavedStyle>) => Promise<void>;
  removeCustomStyle: (id: string) => Promise<void>;
  applyCustomStyle: (style: SavedStyle) => Promise<void>;
  pinTab: (tabId: string) => void;
  unpinTab: (tabId: string) => void;
  createGroup: (name: string, color: string) => string;
  addTabToGroup: (tabId: string, groupId: string) => void;
  removeTabFromGroup: (tabId: string) => void;
  updateGroup: (groupId: string, updates: Partial<TabGroup>) => void;
  deleteGroup: (groupId: string) => void;
  closeGroup: (groupId: string) => void;
  destroyGroup: (groupId: string) => void;
  openSavedGroup: (groupId: string) => void;
  toggleGroupCollapse: (groupId: string) => void;
  restoreTab: (tab: AppTab) => void;
  moveTab: (activeId: string, overId: string, newGroupId?: string) => void;
  moveGroup: (groupId: string, overId: string) => void;
}
