import { useEffect } from 'react';
import { listen } from '@tauri-apps/api/event';
import { useShallow } from 'zustand/react/shallow';
import { useTasksStore } from '@notoplus/tasks';
import { tasksDb } from '../api/tasksDb';
import { syncActiveWorkspaceManifest } from '../api/workspaceManifest';
import { initDesktopSyncOrchestrator } from '../services/desktopSyncOrchestrator';
import { useDesktopLocaleStore } from '../i18n';
import { useAuthStore } from '../stores/useAuthStore';
import { useNotesStore } from '../stores/useNotesStore';
import { useNotificationsStore } from '../stores/useNotificationsStore';

export function useAppInit(): void {
  const { loadIndex, loadSavedGroups } = useNotesStore(
    useShallow((s) => ({ loadIndex: s.loadIndex, loadSavedGroups: s.loadSavedGroups })),
  );
  const activeAccountId = useAuthStore((s) => s.activeAccountId);

  useEffect(() => {
    void useNotesStore.getState().initTheme();
  }, []);

  useEffect(() => {
    if (!activeAccountId) return;

    let unlistenOpenTask: (() => void) | null = null;
    let isDisposed = false;

    const initApp = async () => {
      // Register custom Vault / Data directories in Rust FS scope before reading DB
      await initDesktopSyncOrchestrator();
      await useTasksStore.getState().initStore(tasksDb);

      await loadIndex();
      await loadSavedGroups();
      await useNotesStore.getState().initTheme();
      await syncActiveWorkspaceManifest();
      useNotificationsStore.getState().init();

      const unlisten = await listen<{ taskId?: string }>('open-task-in-main', (event) => {
        if (event.payload?.taskId) {
          useNotesStore.setState({ activeNoteId: null });
          useNotesStore.getState().setCurrentView('tasks');
          useTasksStore.getState().selectTask(event.payload.taskId);
        }
      });

      if (isDisposed) {
        unlisten();
      } else {
        unlistenOpenTask = unlisten;
      }
    };

    const unsubLocale = useDesktopLocaleStore.subscribe(() => {
      void syncActiveWorkspaceManifest();
    });
    const unsubTheme = useNotesStore.subscribe((state, prev) => {
      if (state.isDarkMode !== prev.isDarkMode) {
        void syncActiveWorkspaceManifest();
      }
    });

    void initApp();

    return () => {
      isDisposed = true;
      unsubLocale();
      unsubTheme();
      unlistenOpenTask?.();
    };
  }, [activeAccountId, loadIndex, loadSavedGroups]);
}
