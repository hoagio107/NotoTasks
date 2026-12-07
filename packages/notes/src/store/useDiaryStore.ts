import { create } from 'zustand';
import { generateId } from '@notoplus/core';
import type {
  BlockNoteBlock,
  DiaryIndexData,
  DiaryMetadata,
  MobileBlockItem,
} from '../types';
import {
  blockNoteToMobileBlocks,
  createEmptyBlockNoteParagraph,
  mobileBlocksToBlockNote,
} from '../utils/blockNoteCodec';
import { VAULT_PATHS, getDiaryRelativePath } from '../utils/vaultReconciler';
import { getVaultStorageAdapter, safeParseJson } from './vaultAdapterRegistry';

const EMPTY_DIARY_INDEX: DiaryIndexData = { diaries: [], lastSync: 0 };

export interface DiaryStoreState {
  diaries: DiaryMetadata[];
  isLoaded: boolean;
  activeDiaryId: string | null;
  activeDiaryBlocks: MobileBlockItem[];

  loadDiaries: () => Promise<void>;
  openDiary: (id: string) => Promise<void>;
  closeActiveDiary: () => void;
  createDiary: (meta: {
    title: string;
    emotion: string;
    weather?: string;
    tags?: string[];
  }) => Promise<DiaryMetadata>;
  updateDiaryMeta: (id: string, patch: Partial<DiaryMetadata>) => Promise<void>;
  saveActiveDiaryBlocks: (items: MobileBlockItem[]) => Promise<void>;
  deleteDiary: (id: string) => Promise<void>;
}

async function persistDiaryIndex(diaries: DiaryMetadata[]): Promise<void> {
  const adapter = getVaultStorageAdapter();
  const payload: DiaryIndexData = { diaries, lastSync: Date.now() };
  await adapter.writeText(VAULT_PATHS.DIARY_INDEX_JSON, JSON.stringify(payload, null, 2));
}

export const useDiaryStore = create<DiaryStoreState>((set, get) => ({
  diaries: [],
  isLoaded: false,
  activeDiaryId: null,
  activeDiaryBlocks: [],

  loadDiaries: async () => {
    const adapter = getVaultStorageAdapter();
    const raw = await adapter.readText(VAULT_PATHS.DIARY_INDEX_JSON);
    const parsed = safeParseJson<DiaryIndexData>(raw, EMPTY_DIARY_INDEX);
    const sorted = [...parsed.diaries].sort((a, b) => b.createdAt - a.createdAt);
    set({ diaries: sorted, isLoaded: true });
  },

  openDiary: async (id) => {
    const adapter = getVaultStorageAdapter();
    const raw = await adapter.readText(getDiaryRelativePath(id));
    const blocks = safeParseJson<BlockNoteBlock[]>(raw, [createEmptyBlockNoteParagraph()]);
    set({ activeDiaryId: id, activeDiaryBlocks: blockNoteToMobileBlocks(blocks) });
  },

  closeActiveDiary: () => {
    set({ activeDiaryId: null, activeDiaryBlocks: [] });
  },

  createDiary: async ({ title, emotion, weather, tags }) => {
    const adapter = getVaultStorageAdapter();
    const now = Date.now();
    const entry: DiaryMetadata = {
      id: generateId(),
      title: title.trim() || 'Untitled Diary',
      emotion: emotion || 'neutral',
      weather,
      tags: tags ?? [],
      createdAt: now,
      updatedAt: now,
    };
    const blocks = [createEmptyBlockNoteParagraph()];
    await adapter.writeText(getDiaryRelativePath(entry.id), JSON.stringify(blocks));
    const nextDiaries = [entry, ...get().diaries];
    await persistDiaryIndex(nextDiaries);
    set({
      diaries: nextDiaries,
      activeDiaryId: entry.id,
      activeDiaryBlocks: blockNoteToMobileBlocks(blocks),
    });
    return entry;
  },

  updateDiaryMeta: async (id, patch) => {
    const nextDiaries = get().diaries.map((d) =>
      d.id === id ? { ...d, ...patch, updatedAt: Date.now() } : d,
    );
    await persistDiaryIndex(nextDiaries);
    set({ diaries: nextDiaries });
  },

  saveActiveDiaryBlocks: async (items) => {
    const { activeDiaryId, diaries } = get();
    if (!activeDiaryId) return;
    const adapter = getVaultStorageAdapter();
    const blocks = mobileBlocksToBlockNote(items);
    await adapter.writeText(getDiaryRelativePath(activeDiaryId), JSON.stringify(blocks));
    const nextDiaries = diaries.map((d) =>
      d.id === activeDiaryId ? { ...d, updatedAt: Date.now() } : d,
    );
    await persistDiaryIndex(nextDiaries);
    set({ activeDiaryBlocks: items, diaries: nextDiaries });
  },

  deleteDiary: async (id) => {
    const adapter = getVaultStorageAdapter();
    await adapter.deleteEntry(getDiaryRelativePath(id), false);
    const nextDiaries = get().diaries.filter((d) => d.id !== id);
    await persistDiaryIndex(nextDiaries);
    set((state) => ({
      diaries: nextDiaries,
      activeDiaryId: state.activeDiaryId === id ? null : state.activeDiaryId,
      activeDiaryBlocks: state.activeDiaryId === id ? [] : state.activeDiaryBlocks,
    }));
  },
}));
