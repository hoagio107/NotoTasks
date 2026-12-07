import { useEffect, useRef } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useWidgetStore, DEFAULT_WIDGET_CONFIG } from '@notoplus/core';
import { useTasksStore } from '@notoplus/tasks';
import { Box } from '@/components/ui/Box';
import { getActiveAccountSyncDir } from '@/api/db/helpers';
import { tasksDb } from '@/api/tasksDb';
import { registerVaultDirectoryScope } from '@/api/vaultAdapter';
import { WidgetAddTaskBar } from './WidgetAddTaskBar';

export function StandaloneAddTaskApp({ widgetId }: { widgetId: string }) {
  const initStore = useTasksStore((state) => state.initStore);
  const hasInitialized = useRef(false);
  const widgetConfig = useWidgetStore((state) => state.widgets[widgetId]);
  const isAlwaysOnTop = widgetConfig?.alwaysOnTop ?? true;

  useEffect(() => {
    if (!hasInitialized.current) {
      hasInitialized.current = true;
      const bootstrap = async () => {
        try {
          const customSyncDir = getActiveAccountSyncDir();
          if (customSyncDir) {
            await registerVaultDirectoryScope(customSyncDir);
          }
          await initStore(tasksDb);
        } catch (err) {
          console.error('[StandaloneAddTaskApp] Failed to initialize tasks store:', err);
        }
      };
      void bootstrap();
    }
  }, [initStore]);

  useEffect(() => {
    if (!widgetConfig && !hasInitialized.current) return;
    const config = widgetConfig || DEFAULT_WIDGET_CONFIG;

    const applyTheme = () => {
      const isSystemDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
      const isDark = config.theme === 'dark' || (config.theme === 'system' && isSystemDark);
      document.documentElement.classList.toggle('dark', isDark);
    };

    applyTheme();

    if (config.theme === 'system') {
      window.addEventListener('focus', applyTheme);
      return () => window.removeEventListener('focus', applyTheme);
    }
    return undefined;
  }, [widgetConfig]);

  useEffect(() => {
    document.documentElement.classList.add('widget-mode');
    return () => document.documentElement.classList.remove('widget-mode');
  }, []);

  useEffect(() => {
    void getCurrentWindow().show();
  }, []);

  useEffect(() => {
    void getCurrentWindow().setAlwaysOnTop(isAlwaysOnTop);
  }, [isAlwaysOnTop]);

  return (
    <Box className="w-screen min-h-screen bg-transparent">
      <WidgetAddTaskBar
        widgetId={widgetId}
        onCancel={() => void getCurrentWindow().hide()}
        autoFocus={false}
      />
    </Box>
  );
}
