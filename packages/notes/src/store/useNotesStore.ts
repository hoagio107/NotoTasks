import { create } from 'zustand';
import { generateId } from '@notoplus/core';
import type { BlockNoteBlock, NoteMetadata } from '../types';
import {
  blockNoteToMobileBlocks,
  createEmptyBlockNoteParagraph,
  extractInlineTagsFromBlocks,
  extractOutgoingLinksFromBlocks,
  extractPlainTextFromBlocks,
  mobileBlocksToBlockNote,
} from '../utils/blockNoteCodec';
import { searchVaultNotes } from '../utils/notesSearch';
import {
  VAULT_PATHS,
  getNoteRelativePath,
  normalizeVaultPath,
  removeNoteFromLinksIndex,
  updateLinksIndexForNote,
} from '../utils/vaultReconciler';
import {
  DEFAULT_VAULT_INDEX,
  executeDeleteFolder,
  executeRenameFolder,
  loadAndReconcileVault,
  loadMissingPlainTextMap,
  persistLinksIndex,
  persistVaultIndex,
  refreshFolderTreeFromDisk,
} from './notesStoreHelpers';
import type { NotesStoreState } from './notesStoreTypes';
import { getVaultStorageAdapter, safeParseJson } from './vaultAdapterRegistry';

export type { NotesStoreState } from './notesStoreTypes';

const MAX_RECENT_NOTES = 12;

export const useNotesStore = create<NotesStoreState>((set, get) => ({
  isInitialized: false,
  isScanning: false,
  vaultError: null,
  vaultInfo: null,
  lastScannedAt: 0,
  notebooks: DEFAULT_VAULT_INDEX.notebooks,
  notes: [],
  templates: [],
  folderTree: [],
  linksIndex: {},
  activeNoteId: null,
  activeBlocks: [],
  isActiveNoteLoading: false,
  recentNoteIds: [],
  plainTextById: {},

  initVault: async () => {
    if (get().isScanning) return;
    set({ isScanning: true, vaultError: null });
    try {
      const loaded = await loadAndReconcileVault();
      set({
        isInitialized: true,
        isScanning: false,
        vaultInfo: loaded.vaultInfo,
        lastScannedAt: Date.now(),
        notebooks: loaded.index.notebooks,
        notes: loaded.index.notes,
        templates: loaded.index.templates ?? [],
        folderTree: loaded.folderTree,
        linksIndex: loaded.linksIndex,
      });
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to load vault';
      set({ isInitialized: true, isScanning: false, vaultError: message });
    }
  },

  rescanVault: async () => {
    await get().initVault();
    const { activeNoteId, notes } = get();
    if (activeNoteId && notes.some((n) => n.id === activeNoteId && !n.isTrashed)) {
      await get().openNote(activeNoteId);
    }
  },

  pickExternalVault: async () => {
    const picked = await getVaultStorageAdapter().pickExternalVault();
    if (!picked) return false;
    set({ activeNoteId: null, activeBlocks: [], plainTextById: {} });
    await get().initVault();
    return true;
  },

  resetToInternalVault: async () => {
    await getVaultStorageAdapter().resetToInternalVault();
    set({ activeNoteId: null, activeBlocks: [], plainTextById: {} });
    await get().initVault();
  },

  openNote: async (noteId) => {
    const note = get().notes.find((n) => n.id === noteId);
    if (!note) return;
    set({ activeNoteId: noteId, isActiveNoteLoading: true });
    try {
      const raw = await getVaultStorageAdapter().readText(getNoteRelativePath(note.id, note.notebookId));
      const parsed = safeParseJson<BlockNoteBlock[]>(raw, [createEmptyBlockNoteParagraph()]);
      const nextRecent = [noteId, ...get().recentNoteIds.filter((id) => id !== noteId)].slice(0, MAX_RECENT_NOTES);
      set((state) => ({
        activeNoteId: noteId,
        activeBlocks: blockNoteToMobileBlocks(parsed),
        isActiveNoteLoading: false,
        recentNoteIds: nextRecent,
        plainTextById: { ...state.plainTextById, [noteId]: extractPlainTextFromBlocks(parsed) },
      }));
    } catch (err) {
      console.warn(`[NotoNotes] Failed to open note ${noteId}:`, err);
      set({ isActiveNoteLoading: false, activeBlocks: blockNoteToMobileBlocks([]) });
    }
  },

  closeActiveNote: () => set({ activeNoteId: null, activeBlocks: [], isActiveNoteLoading: false }),

  saveActiveNoteBlocks: async (items) => {
    const { activeNoteId, notes, notebooks, templates, linksIndex } = get();
    const target = activeNoteId ? notes.find((n) => n.id === activeNoteId) : undefined;
    if (!target) return;

    const blocks = mobileBlocksToBlockNote(items);
    await getVaultStorageAdapter().writeText(getNoteRelativePath(target.id, target.notebookId), JSON.stringify(blocks));
    const nextLinks = updateLinksIndexForNote(linksIndex, target.id, extractOutgoingLinksFromBlocks(blocks));
    await persistLinksIndex(nextLinks);

    const inlineTags = extractInlineTagsFromBlocks(blocks);
    const nextNotes = notes.map((n) => (n.id === target.id ? { ...n, updatedAt: Date.now(), inlineTags } : n));
    await persistVaultIndex(notebooks, nextNotes, templates);

    set((state) => ({
      activeBlocks: items,
      notes: nextNotes,
      linksIndex: nextLinks,
      plainTextById: { ...state.plainTextById, [target.id]: extractPlainTextFromBlocks(blocks) },
    }));
  },

  createNote: async (notebookId = 'default', title = '', initialBlocks) => {
    const cleanNotebook = notebookId && notebookId !== 'default' ? normalizeVaultPath(notebookId) : 'default';
    const now = Date.now();
    const newNote: NoteMetadata = {
      id: generateId(),
      notebookId: cleanNotebook,
      title: title.trim() || 'Untitled',
      createdAt: now,
      updatedAt: now,
      isArchived: false,
      isTrashed: false,
      isFavorite: false,
      tags: [],
      inlineTags: [],
    };
    const blocks = initialBlocks && initialBlocks.length > 0 ? initialBlocks : [createEmptyBlockNoteParagraph()];
    await getVaultStorageAdapter().writeText(getNoteRelativePath(newNote.id, newNote.notebookId), JSON.stringify(blocks));

    const { notebooks, notes, templates } = get();
    const nextNotes = [newNote, ...notes];
    await persistVaultIndex(notebooks, nextNotes, templates);
    const folderTree = await refreshFolderTreeFromDisk();

    set((state) => ({
      notes: nextNotes,
      folderTree,
      activeNoteId: newNote.id,
      activeBlocks: blockNoteToMobileBlocks(blocks),
      recentNoteIds: [newNote.id, ...state.recentNoteIds.filter((id) => id !== newNote.id)].slice(0, MAX_RECENT_NOTES),
      plainTextById: { ...state.plainTextById, [newNote.id]: extractPlainTextFromBlocks(blocks) },
    }));
    return newNote;
  },

  updateNoteMetadata: async (noteId, patch) => {
    const { notebooks, notes, templates } = get();
    const nextNotes = notes.map((n) => (n.id === noteId ? { ...n, ...patch, updatedAt: Date.now() } : n));
    await persistVaultIndex(notebooks, nextNotes, templates);
    set({ notes: nextNotes });
  },

  toggleFavorite: async (noteId) => {
    const target = get().notes.find((n) => n.id === noteId);
    if (target) await get().updateNoteMetadata(noteId, { isFavorite: !target.isFavorite });
  },

  toggleLock: async (noteId) => {
    const target = get().notes.find((n) => n.id === noteId);
    if (target) await get().updateNoteMetadata(noteId, { isLocked: !target.isLocked });
  },

  moveNoteToFolder: async (noteId, targetNotebookId) => {
    const adapter = getVaultStorageAdapter();
    const { notebooks, notes, templates } = get();
    const target = notes.find((n) => n.id === noteId);
    const cleanTarget = targetNotebookId && targetNotebookId !== 'default' ? normalizeVaultPath(targetNotebookId) : 'default';
    if (!target || cleanTarget === target.notebookId) return;

    if (cleanTarget !== 'default') await adapter.createDir(`${VAULT_PATHS.WORKSPACE_DIR}/${cleanTarget}`);
    await adapter.moveEntry(getNoteRelativePath(target.id, target.notebookId), getNoteRelativePath(target.id, cleanTarget));

    const nextNotes = notes.map((n) => (n.id === noteId ? { ...n, notebookId: cleanTarget, updatedAt: Date.now() } : n));
    await persistVaultIndex(notebooks, nextNotes, templates);
    set({ notes: nextNotes, folderTree: await refreshFolderTreeFromDisk() });
  },

  duplicateNote: async (noteId) => {
    const target = get().notes.find((n) => n.id === noteId);
    if (!target) return null;
    const raw = await getVaultStorageAdapter().readText(getNoteRelativePath(target.id, target.notebookId));
    const blocks = safeParseJson<BlockNoteBlock[]>(raw, [createEmptyBlockNoteParagraph()]);
    return get().createNote(target.notebookId, `${target.title} (Copy)`, blocks);
  },

  trashNote: async (noteId) => {
    await get().updateNoteMetadata(noteId, { isTrashed: true, isFavorite: false });
    if (get().activeNoteId === noteId) set({ activeNoteId: null, activeBlocks: [] });
  },

  restoreNote: async (noteId) => get().updateNoteMetadata(noteId, { isTrashed: false }),

  permanentlyDeleteNote: async (noteId) => {
    const { notebooks, notes, templates, linksIndex, activeNoteId } = get();
    const target = notes.find((n) => n.id === noteId);
    if (!target) return;

    await getVaultStorageAdapter().deleteEntry(getNoteRelativePath(target.id, target.notebookId), false);
    const nextNotes = notes.filter((n) => n.id !== noteId);
    const nextLinks = removeNoteFromLinksIndex(linksIndex, noteId);
    await persistVaultIndex(notebooks, nextNotes, templates);
    await persistLinksIndex(nextLinks);
    const folderTree = await refreshFolderTreeFromDisk();

    set((state) => {
      const nextPlain = { ...state.plainTextById };
      delete nextPlain[noteId];
      return {
        notes: nextNotes,
        linksIndex: nextLinks,
        folderTree,
        activeNoteId: activeNoteId === noteId ? null : activeNoteId,
        activeBlocks: activeNoteId === noteId ? [] : state.activeBlocks,
        recentNoteIds: state.recentNoteIds.filter((id) => id !== noteId),
        plainTextById: nextPlain,
      };
    });
  },

  emptyTrash: async () => {
    for (const id of get().notes.filter((n) => n.isTrashed).map((n) => n.id)) {
      await get().permanentlyDeleteNote(id);
    }
  },

  createFolder: async (parentPath, name) => {
    const cleanName = name.trim().replace(/[\\/]/g, '-');
    const cleanParent = normalizeVaultPath(parentPath);
    const relFolder = cleanParent ? `${cleanParent}/${cleanName}` : cleanName;
    await getVaultStorageAdapter().createDir(`${VAULT_PATHS.WORKSPACE_DIR}/${relFolder}`);
    set({ folderTree: await refreshFolderTreeFromDisk() });
    return relFolder;
  },

  renameFolder: async (relPath, newName) => {
    const { notebooks, notes, templates } = get();
    const res = await executeRenameFolder({ relPath, newName, notebooks, notes, templates });
    if (res) set(res);
  },

  deleteFolder: async (relPath) => {
    const { notebooks, notes, templates, linksIndex, activeNoteId } = get();
    const res = await executeDeleteFolder({ relPath, notebooks, notes, templates, linksIndex });
    if (!res) return;
    const isActiveRemoved = Boolean(activeNoteId && res.removedIds.has(activeNoteId));
    set((state) => ({
      notes: res.notes,
      linksIndex: res.linksIndex,
      folderTree: res.folderTree,
      activeNoteId: isActiveRemoved ? null : activeNoteId,
      activeBlocks: isActiveRemoved ? [] : state.activeBlocks,
    }));
  },

  searchNotes: (query) => searchVaultNotes(get().notes, get().plainTextById, query),

  ensureSearchPlainTextLoaded: async () => {
    const updates = await loadMissingPlainTextMap(get().notes, get().plainTextById);
    if (Object.keys(updates).length > 0) {
      set((state) => ({ plainTextById: { ...state.plainTextById, ...updates } }));
    }
  },

  importAttachment: (sourceUri, suggestedName) =>
    getVaultStorageAdapter().importAttachment(sourceUri, suggestedName),

  resolveAttachmentUri: (relPath) => getVaultStorageAdapter().resolveAttachmentUri(relPath),
}));
