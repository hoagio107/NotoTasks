/**
 * useAppNavigation.ts
 *
 * Deterministically syncs React Router location with the active tab & note
 * from useNotesStore so switching between two editor tabs always updates
 * `/editor/:id` cleanly without stale route parameters.
 */

import { useLayoutEffect } from 'react';
import { useNavigate, useLocation } from 'react-router-dom';
import { useNotesStore } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';

const VIEW_PATH_MAP: Record<string, string> = {
  'all-docs': '/',
  tasks: '/tasks',
  graph: '/graph',
  'user-guide': '/user-guide',
  diary: '/diary',
};

export function useAppNavigation(): void {
  const { activeNoteId, currentView } = useNotesStore(
    useShallow((s) => ({ activeNoteId: s.activeNoteId, currentView: s.currentView }))
  );
  const navigate = useNavigate();
  const location = useLocation();

  // Sync URL before browser paint so route transitions never flash an intermediate frame
  useLayoutEffect(() => {
    if (activeNoteId) {
      const targetPath = `/editor/${activeNoteId}`;
      if (location.pathname !== targetPath) {
        navigate(targetPath, { replace: location.pathname.startsWith('/editor/') });
      }
      return;
    }

    const mappedPath = VIEW_PATH_MAP[currentView] ?? '/';
    if (location.pathname !== mappedPath) {
      navigate(mappedPath);
    }
  }, [activeNoteId, currentView, location.pathname, navigate]);
}
