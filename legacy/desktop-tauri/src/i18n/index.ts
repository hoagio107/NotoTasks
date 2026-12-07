import { create } from 'zustand';
import { normalizeAppLocale, resolveIntlLocale } from '@notoplus/core';
import type { AppLocale } from '@notoplus/core';
import { en } from './en';
import type { DesktopTranslations } from './en';
import { vi } from './vi';

const LANGUAGE_STORAGE_KEY = 'localnote-language';

const DICTIONARIES: Record<AppLocale, DesktopTranslations> = {
  en,
  vi,
};

function readInitialLocale(): AppLocale {
  if (typeof window === 'undefined') return 'vi';
  const stored = window.localStorage.getItem(LANGUAGE_STORAGE_KEY);
  if (stored) return normalizeAppLocale(stored);
  const browserLang = window.navigator?.language?.toLowerCase() ?? '';
  return browserLang.startsWith('vi') ? 'vi' : 'en';
}

interface DesktopLocaleState {
  locale: AppLocale;
  setLocale: (next: AppLocale | string) => void;
}

export const useDesktopLocaleStore = create<DesktopLocaleState>((set) => ({
  locale: readInitialLocale(),
  setLocale: (raw) => {
    const normalized = normalizeAppLocale(raw);
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(LANGUAGE_STORAGE_KEY, normalized);
    }
    set({ locale: normalized });
  },
}));

export function getDesktopLocale(): AppLocale {
  return useDesktopLocaleStore.getState().locale;
}

export function useTranslation() {
  const locale = useDesktopLocaleStore((s) => s.locale);
  const setLocale = useDesktopLocaleStore((s) => s.setLocale);
  return {
    locale,
    intlLocale: resolveIntlLocale(locale),
    setLocale,
    t: DICTIONARIES[locale],
  };
}

export type { AppLocale, DesktopTranslations };

