import { useState, useCallback } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { appLocalDataDir } from '@tauri-apps/api/path';
import { open } from '@tauri-apps/plugin-dialog';
import { getDbKey } from '../api/db/helpers';
import { getDesktopLocale, useDesktopLocaleStore } from '../i18n';
import { useNotesStore } from '../stores/useNotesStore';
import type { ThemePreference } from '../utils/themeDom';

export const defaultNotificationSettings = {
  pushEnabled: true,
  inAppEnabled: true,
  soundsEnabled: true,
  soundType: 'chime',
  taskReminders: true,
  dailyDigest: false,
  systemSync: true,
  dndEnabled: false,
  dndStart: '22:00',
  dndEnd: '07:00'
};

export function useSettings() {
  const [dataDir, setDataDir] = useState('');
  const [originalDir, setOriginalDir] = useState('');
  
  const [dateFormat, setDateFormat] = useState('MM/DD/YYYY');
  const [originalDateFormat, setOriginalDateFormat] = useState('MM/DD/YYYY');

  const [language, setLanguage] = useState<string>(() => getDesktopLocale());
  const [originalLanguage, setOriginalLanguage] = useState<string>(() => getDesktopLocale());

  const [appTheme, setAppTheme] = useState('system');
  const [originalTheme, setOriginalTheme] = useState('system');

  const [brandColor, setBrandColor] = useState('orange');
  const [originalBrandColor, setOriginalBrandColor] = useState('orange');

  const [transparentSidebar, setTransparentSidebar] = useState(false);
  const [originalTransparentSidebar, setOriginalTransparentSidebar] = useState(false);

  const [diaryPassword, setDiaryPassword] = useState('');
  const [originalDiaryPassword, setOriginalDiaryPassword] = useState('');

  const [diarySecurityQuestion, setDiarySecurityQuestion] = useState('');
  const [originalDiarySecurityQuestion, setOriginalDiarySecurityQuestion] = useState('');

  const [diarySecurityAnswer, setDiarySecurityAnswer] = useState('');
  const [originalDiarySecurityAnswer, setOriginalDiarySecurityAnswer] = useState('');

  const [notificationSettings, setNotificationSettings] = useState(defaultNotificationSettings);
  const [originalNotificationSettings, setOriginalNotificationSettings] = useState(defaultNotificationSettings);

  const loadSettings = useCallback(async () => {
    const storedFormat = localStorage.getItem('localnote-date-format');
    if (storedFormat) {
      setDateFormat(storedFormat);
      setOriginalDateFormat(storedFormat);
    }

    const storedTheme = localStorage.getItem('localnote-theme');
    if (storedTheme) {
      setAppTheme(storedTheme);
      setOriginalTheme(storedTheme);
    }

    const storedBrand = localStorage.getItem('localnote-brand-color');
    if (storedBrand) {
      setBrandColor(storedBrand);
      setOriginalBrandColor(storedBrand);
    }

    const storedLanguage = localStorage.getItem('localnote-language');
    if (storedLanguage) {
      setLanguage(storedLanguage);
      setOriginalLanguage(storedLanguage);
    }

    const storedTransparent = localStorage.getItem('localnote-transparent-sidebar');
    if (storedTransparent) {
      const isTransparent = storedTransparent === 'true';
      setTransparentSidebar(isTransparent);
      setOriginalTransparentSidebar(isTransparent);
    }

    const storedDiaryPassword = localStorage.getItem(getDbKey('localnote-diary-password'));
    if (storedDiaryPassword !== null) {
      setDiaryPassword(storedDiaryPassword);
      setOriginalDiaryPassword(storedDiaryPassword);
    }

    const storedSecurityQuestion = localStorage.getItem(getDbKey('localnote-diary-security-question'));
    if (storedSecurityQuestion !== null) {
      setDiarySecurityQuestion(storedSecurityQuestion);
      setOriginalDiarySecurityQuestion(storedSecurityQuestion);
    }

    const storedDiarySecurityAnswer = localStorage.getItem(getDbKey('localnote-diary-security-answer'));
    if (storedDiarySecurityAnswer) {
      setDiarySecurityAnswer(storedDiarySecurityAnswer);
      setOriginalDiarySecurityAnswer(storedDiarySecurityAnswer);
    }

    const storedNotif = localStorage.getItem('localnote-notifications');
    if (storedNotif) {
      try {
        const parsed = JSON.parse(storedNotif);
        const merged = { ...defaultNotificationSettings, ...parsed };
        setNotificationSettings(merged);
        setOriginalNotificationSettings(merged);
      } catch (err) {
        console.warn('[useSettings] Failed to parse notification settings:', err);
      }
    }

    if (isTauri()) {
      const storedDir = localStorage.getItem(getDbKey('localnote-data-dir'));
      if (storedDir) {
        setDataDir(storedDir);
        setOriginalDir(storedDir);
      } else {
        const defaultDir = await appLocalDataDir();
        setDataDir(defaultDir);
        setOriginalDir(defaultDir);
      }
    }
  }, []);

  const resetToDefaults = useCallback(() => {
    setAppTheme('system');
    setBrandColor('orange');
    setLanguage('en');
    setTransparentSidebar(false);
    setDiaryPassword('');
    setDiarySecurityQuestion('');
    setDiarySecurityAnswer('');
    setNotificationSettings(defaultNotificationSettings);
  }, []);

  const discardChanges = useCallback(() => {
    setDataDir(originalDir);
    setDateFormat(originalDateFormat);
    setAppTheme(originalTheme);
    setBrandColor(originalBrandColor);
    setLanguage(originalLanguage);
    useDesktopLocaleStore.getState().setLocale(originalLanguage);
    setTransparentSidebar(originalTransparentSidebar);
    setDiaryPassword(originalDiaryPassword);
    setDiarySecurityQuestion(originalDiarySecurityQuestion);
    setDiarySecurityAnswer(originalDiarySecurityAnswer);
    setNotificationSettings(originalNotificationSettings);
  }, [
    originalDir, originalDateFormat, originalTheme, 
    originalBrandColor, originalLanguage, originalTransparentSidebar, 
    originalDiaryPassword, originalDiarySecurityQuestion, originalDiarySecurityAnswer,
    originalNotificationSettings
  ]);

  const saveSettings = useCallback(() => {
    let shouldReload = false;

    if (dataDir !== originalDir) {
      localStorage.setItem(getDbKey('localnote-data-dir'), dataDir);
      setOriginalDir(dataDir);
      shouldReload = true;
    }

    if (dateFormat !== originalDateFormat) {
      localStorage.setItem('localnote-date-format', dateFormat);
      setOriginalDateFormat(dateFormat);
      shouldReload = true;
    }

    if (appTheme !== originalTheme) {
      const normalizedTheme: ThemePreference =
        appTheme === 'light' || appTheme === 'dark' || appTheme === 'system'
          ? appTheme
          : 'system';
      useNotesStore.getState().setThemeMode(normalizedTheme);
      setOriginalTheme(normalizedTheme);
    }

    if (brandColor !== originalBrandColor) {
      localStorage.setItem('localnote-brand-color', brandColor);
      setOriginalBrandColor(brandColor);
      shouldReload = true;
    }

    if (language !== originalLanguage) {
      useDesktopLocaleStore.getState().setLocale(language);
      setOriginalLanguage(language);
    }

    if (transparentSidebar !== originalTransparentSidebar) {
      localStorage.setItem('localnote-transparent-sidebar', String(transparentSidebar));
      setOriginalTransparentSidebar(transparentSidebar);
      shouldReload = true;
    }

    if (diaryPassword !== originalDiaryPassword) {
      localStorage.setItem(getDbKey('localnote-diary-password'), diaryPassword);
      setOriginalDiaryPassword(diaryPassword);
      shouldReload = true;
    }

    if (diarySecurityQuestion !== originalDiarySecurityQuestion) {
      localStorage.setItem(getDbKey('localnote-diary-security-question'), diarySecurityQuestion);
      setOriginalDiarySecurityQuestion(diarySecurityQuestion);
      shouldReload = true;
    }

    if (diarySecurityAnswer !== originalDiarySecurityAnswer) {
      localStorage.setItem(getDbKey('localnote-diary-security-answer'), diarySecurityAnswer);
      setOriginalDiarySecurityAnswer(diarySecurityAnswer);
      shouldReload = true;
    }

    if (JSON.stringify(notificationSettings) !== JSON.stringify(originalNotificationSettings)) {
      localStorage.setItem('localnote-notifications', JSON.stringify(notificationSettings));
      setOriginalNotificationSettings(notificationSettings);
    }

    return shouldReload;
  }, [
    dataDir, originalDir, dateFormat, originalDateFormat,
    appTheme, originalTheme, brandColor, originalBrandColor,
    language, originalLanguage, transparentSidebar, originalTransparentSidebar,
    diaryPassword, originalDiaryPassword,
    diarySecurityQuestion, originalDiarySecurityQuestion,
    diarySecurityAnswer, originalDiarySecurityAnswer,
    notificationSettings, originalNotificationSettings
  ]);

  const selectDataDir = useCallback(async () => {
    if (!isTauri()) return;
    const selected = await open({
      directory: true,
      multiple: false,
      defaultPath: dataDir
    });
    if (selected && typeof selected === 'string') {
      setDataDir(selected);
    }
  }, [dataDir]);

  return {
    dataDir,
    setDataDir,
    dateFormat,
    setDateFormat,
    language,
    setLanguage,
    appTheme,
    setAppTheme,
    brandColor,
    setBrandColor,
    transparentSidebar,
    setTransparentSidebar,
    diaryPassword,
    setDiaryPassword,
    diarySecurityQuestion,
    setDiarySecurityQuestion,
    diarySecurityAnswer,
    setDiarySecurityAnswer,
    notificationSettings,
    setNotificationSettings,
    loadSettings,
    resetToDefaults,
    discardChanges,
    saveSettings,
    selectDataDir
  };
}
