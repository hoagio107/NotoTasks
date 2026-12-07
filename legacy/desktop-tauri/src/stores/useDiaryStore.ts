import { create } from 'zustand';
import { db, type DiaryMetadata } from '../api/db';

interface DiaryState {
  diaries: DiaryMetadata[];
  isUnlocked: boolean;
  
  // Modal state
  isModalOpen: boolean;
  editingDiaryId: string | null;
  pendingAction: 'new' | 'open' | null;
  
  // Actions
  setPendingAction: (action: 'new' | 'open' | null) => void;
  loadDiaries: () => Promise<void>;
  createDiary: (diary: Omit<DiaryMetadata, 'id' | 'createdAt' | 'updatedAt'> & { createdAt?: number }, content?: unknown) => Promise<string>;
  updateDiary: (id: string, updates: Partial<DiaryMetadata>, content?: unknown) => Promise<void>;
  deleteDiary: (id: string) => Promise<void>;
  
  openModal: (diaryId?: string) => void;
  closeModal: () => void;
  
  unlock: () => void;
  lock: () => void;
}

export const useDiaryStore = create<DiaryState>((set) => ({
  diaries: [],
  isUnlocked: false,
  isModalOpen: false,
  editingDiaryId: null,
  pendingAction: null,

  setPendingAction: (action) => set({ pendingAction: action }),

  loadDiaries: async () => {
    const index = await db.getDiaryIndex();
    set({ diaries: index.diaries.sort((a, b) => b.createdAt - a.createdAt) });
  },

  createDiary: async (diaryData, content) => {
    const id = crypto.randomUUID();
    const now = Date.now();
    const newDiary: DiaryMetadata = {
      ...diaryData,
      id,
      createdAt: diaryData.createdAt ?? now,
      updatedAt: now,
    };

    await db.saveDiaryContent(id, content);

    const index = await db.getDiaryIndex();
    index.diaries.push(newDiary);
    await db.saveDiaryIndex(index);

    set({ diaries: index.diaries.sort((a, b) => b.createdAt - a.createdAt) });
    return id;
  },

  updateDiary: async (id, updates, content) => {
    if (content) {
      await db.saveDiaryContent(id, content);
    }

    const index = await db.getDiaryIndex();
    const diaryIndex = index.diaries.findIndex(d => d.id === id);
    if (diaryIndex > -1) {
      index.diaries[diaryIndex] = {
        ...index.diaries[diaryIndex],
        ...updates,
        updatedAt: Date.now()
      };
      await db.saveDiaryIndex(index);
      set({ diaries: index.diaries.sort((a, b) => b.createdAt - a.createdAt) });
    }
  },

  deleteDiary: async (id) => {
    await db.deleteDiaryContent(id);
    const index = await db.getDiaryIndex();
    index.diaries = index.diaries.filter(d => d.id !== id);
    await db.saveDiaryIndex(index);
    set({ diaries: index.diaries.sort((a, b) => b.createdAt - a.createdAt) });
  },

  openModal: (diaryId) => set({ isModalOpen: true, editingDiaryId: diaryId || null }),
  closeModal: () => set({ isModalOpen: false, editingDiaryId: null }),

  unlock: () => set({ isUnlocked: true }),
  lock: () => set({ isUnlocked: false }),
}));
