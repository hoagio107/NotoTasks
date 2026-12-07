import { type StateCreator } from 'zustand';
import { type NotesState, type SavedStyle } from './types';
import { db } from '@/api/db';
import { toast } from 'sonner';
import {
  applyThemeToDom,
  getInitialDarkMode,
  getStoredThemePreference,
  persistThemePreference,
  resolveIsDarkForPreference,
  type ThemePreference,
} from '@/utils/themeDom';

let hasBoundThemeListeners = false;

export const createUiSlice: StateCreator<NotesState, [], [], Partial<NotesState>> = (set, get) => ({
  editorSidebarView: 'editor',
  isLeftSidebarOpen: true,
  isRightSidebarOpen: true,
  isPresentMode: false,
  isDarkMode: getInitialDarkMode(),
  isReadOnly: false,
  isMarkdownEnabled: true,
  showComments: true,
  customStyles: [],
  syncPreferences: {
    images: true,
    videos: false,
    files: true,
    audios: true
  },

  isSwitchingTheme: false,

  toggleSidebar: () => {
    set({ isLeftSidebarOpen: !get().isLeftSidebarOpen });
  },

  toggleRightSidebar: () => {
    set({ isRightSidebarOpen: !get().isRightSidebarOpen });
  },

  setPresentMode: (val: boolean) => {
    set({ isPresentMode: val });
    if (val) {
      toast.info('Press Esc to exit Present mode', {
        duration: 3000
      });
    }
  },

  setThemeMode: (mode: ThemePreference) => {
    const nextDark = resolveIsDarkForPreference(mode);
    persistThemePreference(mode);
    applyThemeToDom(nextDark, { shouldSuppressTransitions: true });
    set({ isDarkMode: nextDark, isSwitchingTheme: false });
  },

  toggleDarkMode: async () => {
    const isDarkMode = !get().isDarkMode;
    const theme: ThemePreference = isDarkMode ? 'dark' : 'light';
    get().setThemeMode(theme);
  },

  initTheme: async () => {
    const shouldBeDark = resolveIsDarkForPreference(getStoredThemePreference());
    applyThemeToDom(shouldBeDark, { shouldSuppressTransitions: false });
    if (get().isDarkMode !== shouldBeDark) {
      set({ isDarkMode: shouldBeDark });
    }

    if (!hasBoundThemeListeners && typeof window !== 'undefined') {
      hasBoundThemeListeners = true;
      const mediaQuery = window.matchMedia?.('(prefers-color-scheme: dark)');
      mediaQuery?.addEventListener?.('change', () => {
        if (getStoredThemePreference() === 'system') {
          const nextDark = resolveIsDarkForPreference('system');
          applyThemeToDom(nextDark, { shouldSuppressTransitions: true });
          set({ isDarkMode: nextDark });
        }
      });

      window.addEventListener('storage', (event) => {
        if (event.key === 'localnote-theme') {
          const nextDark = resolveIsDarkForPreference(getStoredThemePreference());
          applyThemeToDom(nextDark, { shouldSuppressTransitions: true });
          set({ isDarkMode: nextDark });
        }
      });
    }

    const settings = (await db.getSettings()) as unknown as Record<string, unknown>;
    set({
      customStyles: (settings.customStyles as NotesState['customStyles']) || [],
      syncPreferences: (settings.syncPreferences as typeof get.prototype.syncPreferences) || {
        images: true,
        videos: false,
        files: true,
        audios: true
      }
    });
  },

  updateSyncPreferences: async (prefs) => {
    const newPrefs = { ...get().syncPreferences, ...prefs };
    set({ syncPreferences: newPrefs });
    const settings = (await db.getSettings()) as unknown as Record<string, unknown>;
    settings.syncPreferences = newPrefs;
    await db.saveSettings(settings);
  },

  addCustomStyle: async (style: Omit<SavedStyle, 'id'>) => {
    const { customStyles } = get();
    const newStyle: SavedStyle = {
      ...style,
      id: crypto.randomUUID()
    };
    const newStyles = [...customStyles, newStyle];
    set({ customStyles: newStyles });
    const settings = (await db.getSettings()) as Record<string, unknown>;
    settings.customStyles = newStyles;
    await db.saveSettings(settings);
  },

  updateCustomStyle: async (id: string, updates: Partial<SavedStyle>) => {
    const { customStyles } = get();
    const newStyles = customStyles.map(s => {
      return s.id === id ? { ...s, ...updates } : s;
    });
    set({ customStyles: newStyles });
    const settings = (await db.getSettings()) as Record<string, unknown>;
    settings.customStyles = newStyles;
    await db.saveSettings(settings);
  },

  removeCustomStyle: async (id: string) => {
    const { customStyles } = get();
    const newStyles = customStyles.filter(s => s.id !== id);
    set({ customStyles: newStyles });
    const settings = (await db.getSettings()) as Record<string, unknown>;
    settings.customStyles = newStyles;
    await db.saveSettings(settings);
  },

  applyCustomStyle: async (style: SavedStyle) => {
    const { activeNoteId, updateNoteMetadata } = get();
    if (!activeNoteId) return;

    const { name: _name, id: _id, ...styleProps } = style;
    await updateNoteMetadata(activeNoteId, styleProps);
  },
});
