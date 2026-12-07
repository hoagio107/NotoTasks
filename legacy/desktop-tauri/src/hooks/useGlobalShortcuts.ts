/**
 * useGlobalShortcuts.ts
 *
 * Registers global keyboard shortcuts for the app:
 *   - Ctrl+K / Ctrl+P → toggle Command Palette
 *   - Escape (while in Present mode) → exit Present mode
 *
 * Extracted from App.tsx.
 */

import { useEffect } from 'react';
import { useCommandPaletteStore } from '../stores/useCommandPaletteStore';
import { useNotesStore } from '../stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';

export function useGlobalShortcuts(): void {
  const togglePalette = useCommandPaletteStore((s) => s.toggle);
  const { isPresentMode, setPresentMode } = useNotesStore(
    useShallow(s => ({ isPresentMode: s.isPresentMode, setPresentMode: s.setPresentMode }))
  );

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (isPresentMode && e.key === 'Escape') {
        e.preventDefault();
        setPresentMode(false);
      }
      if ((e.ctrlKey || e.metaKey) && (e.key === 'k' || e.key === 'p')) {
        e.preventDefault();
        togglePalette();
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [togglePalette, isPresentMode, setPresentMode]);
}
