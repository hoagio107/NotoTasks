import { create } from 'zustand';
import type { AppLocale } from '@notoplus/core';
import { DEFAULT_APP_LOCALE, normalizeAppLocale, resolveIntlLocale } from '@notoplus/core';
import type { AppStrings, ILocaleStorageAdapter } from './types';
import { VI_STRINGS } from './vi';
import { EN_STRINGS } from './en';

export type { AppStrings, ILocaleStorageAdapter } from './types';

export const MOBILE_LOCALE_STORAGE_KEY = 'notoplus_mobile_locale';

const DICTIONARIES: Record<AppLocale, AppStrings> = {
  vi: VI_STRINGS,
  en: EN_STRINGS,
};

let localeStorageAdapter: ILocaleStorageAdapter | null = null;

interface MobileLocaleState {
  locale: AppLocale;
  intlLocale: 'vi-VN' | 'en-US';
  t: AppStrings;
  isHydrated: boolean;
  initLocale: (adapter: ILocaleStorageAdapter) => Promise<AppLocale>;
  setLocale: (next: AppLocale) => Promise<void>;
}

export const useMobileLocaleStore = create<MobileLocaleState>((set) => ({
  locale: DEFAULT_APP_LOCALE,
  intlLocale: resolveIntlLocale(DEFAULT_APP_LOCALE),
  t: DICTIONARIES[DEFAULT_APP_LOCALE],
  isHydrated: false,
  initLocale: async (adapter: ILocaleStorageAdapter): Promise<AppLocale> => {
    localeStorageAdapter = adapter;
    try {
      const saved = await adapter.getItem(MOBILE_LOCALE_STORAGE_KEY);
      const resolved = saved ? normalizeAppLocale(saved) : DEFAULT_APP_LOCALE;
      set({
        locale: resolved,
        intlLocale: resolveIntlLocale(resolved),
        t: DICTIONARIES[resolved],
        isHydrated: true,
      });
      return resolved;
    } catch (err) {
      console.warn('[i18n] Failed to read persisted locale, falling back to default:', err);
      set({ isHydrated: true });
      return DEFAULT_APP_LOCALE;
    }
  },
  setLocale: async (next: AppLocale): Promise<void> => {
    const resolved = normalizeAppLocale(next);
    set({
      locale: resolved,
      intlLocale: resolveIntlLocale(resolved),
      t: DICTIONARIES[resolved],
    });
    if (localeStorageAdapter) {
      try {
        await localeStorageAdapter.setItem(MOBILE_LOCALE_STORAGE_KEY, resolved);
      } catch (err) {
        console.warn('[i18n] Failed to persist locale:', err);
      }
    }
  },
}));

export function useMobileLocale() {
  const locale = useMobileLocaleStore((s) => s.locale);
  const intlLocale = useMobileLocaleStore((s) => s.intlLocale);
  const t = useMobileLocaleStore((s) => s.t);
  const setLocale = useMobileLocaleStore((s) => s.setLocale);
  return { locale, intlLocale, t, setLocale };
}

export function useAppStrings(): AppStrings {
  return useMobileLocaleStore((s) => s.t);
}

/**
 * Dynamic proxy over the active locale dictionary so shared constants,
 * formatters, and imperative services always read the active language.
 */
export const STRINGS: AppStrings = new Proxy({} as AppStrings, {
  get(_target, prop: string | symbol) {
    if (typeof prop !== 'string') return undefined;
    return useMobileLocaleStore.getState().t[prop as keyof AppStrings];
  },
});
