export type ThemePreference = 'light' | 'dark' | 'system';

const THEME_STORAGE_KEY = 'localnote-theme';
const TRANSITION_LOCK_ATTR = 'data-theme-transition-lock';

export function getStoredThemePreference(): ThemePreference {
  if (typeof window === 'undefined') return 'system';
  try {
    const raw = localStorage.getItem(THEME_STORAGE_KEY);
    if (raw === 'light' || raw === 'dark' || raw === 'system') {
      return raw;
    }
  } catch (err) {
    console.warn('Unable to read stored theme preference', err);
  }
  return 'system';
}

export function resolveIsDarkForPreference(pref: ThemePreference): boolean {
  if (pref === 'dark') return true;
  if (pref === 'light') return false;
  if (typeof window === 'undefined') return false;
  return Boolean(window.matchMedia?.('(prefers-color-scheme: dark)')?.matches);
}

export function applyThemeToDom(
  isDark: boolean,
  options?: { shouldSuppressTransitions?: boolean },
): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  const mode = isDark ? 'dark' : 'light';

  let lockStyleEl: HTMLStyleElement | null = null;
  if (options?.shouldSuppressTransitions) {
    const existing = document.head.querySelector(`style[${TRANSITION_LOCK_ATTR}]`);
    if (existing) existing.remove();
    lockStyleEl = document.createElement('style');
    lockStyleEl.setAttribute(TRANSITION_LOCK_ATTR, 'true');
    lockStyleEl.textContent =
      '*, *::before, *::after { transition: none !important; animation-duration: 0s !important; }';
    document.head.appendChild(lockStyleEl);
  }

  root.classList.toggle('dark', isDark);
  root.setAttribute('theme-mode', mode);
  root.setAttribute('data-theme', mode);
  root.style.colorScheme = mode;

  if (lockStyleEl) {
    // Force synchronous style/layout flush, then wait 2 animation frames so React
    // finishes committing child theme props (BlockNoteView, Sonner, charts) before transitions resume.
    void window.getComputedStyle(root).opacity;
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        lockStyleEl?.remove();
      });
    });
  }
}

export function getInitialDarkMode(): boolean {
  const isDark = resolveIsDarkForPreference(getStoredThemePreference());
  applyThemeToDom(isDark, { shouldSuppressTransitions: false });
  return isDark;
}

export function persistThemePreference(pref: ThemePreference): void {
  if (typeof window === 'undefined') return;
  try {
    localStorage.setItem(THEME_STORAGE_KEY, pref);
  } catch (err) {
    console.warn('Unable to persist theme preference', err);
  }
}

