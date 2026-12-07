import { useEffect, useState } from 'react';
import { useWidgetStore, DEFAULT_WIDGET_CONFIG } from '@notoplus/core';
import { useTasksStore } from '@notoplus/tasks';
import type { Task } from '@notoplus/tasks';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getActiveAccountSyncDir } from '@/api/db/helpers';
import { tasksDb } from '@/api/tasksDb';
import { registerVaultDirectoryScope } from '@/api/vaultAdapter';
import { cn } from '@/lib/utils';
import { Box } from '@/components/ui/Box';
import { Toaster } from '@/components/ui/sonner';
import { ErrorBoundary } from '@/components/ErrorBoundary';
import { useWidgetExpandStore, useInitWidgetSize } from '@/hooks/useWidgetExpand';
import { TaskWidget } from './TaskWidget';

type TaskPriority = NonNullable<Task['priority']>;

const WIDGET_MODE_CLASS = 'widget-mode';

function useWidgetContextEvents(widgetId: string): void {
  useEffect(() => {
    const { updateTaskMetadata, deleteTask, duplicateTask, cancelTask } =
      useTasksStore.getState();
    const shouldHandleWidget = (targetWidgetId?: string) =>
      !targetWidgetId || targetWidgetId === widgetId;

    const unlisteners = Promise.all([
      listen<{ widgetId?: string; taskId: string; value: TaskPriority }>(
        'widget-ctx-priority',
        (e) => {
          if (!shouldHandleWidget(e.payload.widgetId)) return;
          void updateTaskMetadata(e.payload.taskId, { priority: e.payload.value });
        },
      ),
      listen<{ widgetId?: string; taskId: string; value: boolean }>('widget-ctx-pin', (e) => {
        if (!shouldHandleWidget(e.payload.widgetId)) return;
        void updateTaskMetadata(e.payload.taskId, { pinned: e.payload.value });
      }),
      listen<{ widgetId?: string; taskId: string; value: boolean }>('widget-ctx-cancel', (e) => {
        if (!shouldHandleWidget(e.payload.widgetId)) return;
        void cancelTask(e.payload.taskId);
      }),
      listen<{ widgetId?: string; taskId: string; value: string }>('widget-ctx-move', (e) => {
        if (!shouldHandleWidget(e.payload.widgetId)) return;
        void updateTaskMetadata(e.payload.taskId, {
          projectId: e.payload.value === 'inbox' ? undefined : e.payload.value,
        });
      }),
      listen<{ widgetId?: string; taskId: string; value: string }>('widget-ctx-tag', (e) => {
        if (!shouldHandleWidget(e.payload.widgetId)) return;
        const task = useTasksStore.getState().tasks.find((t) => t.id === e.payload.taskId);
        if (!task) return;
        const currentTags = task.tags ?? [];
        const tagName = e.payload.value;
        const nextTags = currentTags.includes(tagName)
          ? currentTags.filter((t) => t !== tagName)
          : [...currentTags, tagName];
        void updateTaskMetadata(e.payload.taskId, { tags: nextTags });
      }),
      listen<string | { widgetId?: string; taskId: string }>('widget-ctx-duplicate', (e) => {
        if (typeof e.payload === 'string') {
          void duplicateTask(e.payload);
        } else if (shouldHandleWidget(e.payload.widgetId)) {
          void duplicateTask(e.payload.taskId);
        }
      }),
      listen<string | { widgetId?: string; taskId: string }>('widget-ctx-delete', (e) => {
        if (typeof e.payload === 'string') {
          void deleteTask(e.payload);
        } else if (shouldHandleWidget(e.payload.widgetId)) {
          void deleteTask(e.payload.taskId);
        }
      }),
    ]);

    return () => {
      void unlisteners.then((fns) => fns.forEach((fn) => fn()));
    };
  }, [widgetId]);
}

export function TaskWidgetApp({ widgetId }: { widgetId: string }) {
  const [isReady, setIsReady] = useState(false);
  const widgetConfig = useWidgetStore((s) => s.widgets[widgetId]);
  const hasWidgetHydrated = useWidgetStore((s) => s.hasHydrated);
  const isNearRightEdge = useWidgetExpandStore((s) => s.isNearRightEdge);

  useInitWidgetSize();
  useWidgetContextEvents(widgetId);

  useEffect(() => {
    if (hasWidgetHydrated && !widgetConfig) {
      useWidgetStore.getState().updateWidgetConfig(widgetId, {});
    }
  }, [hasWidgetHydrated, widgetConfig, widgetId]);

  const isAlwaysOnTop = widgetConfig?.alwaysOnTop ?? DEFAULT_WIDGET_CONFIG.alwaysOnTop;
  useEffect(() => {
    if (!hasWidgetHydrated) return;
    invoke('set_widget_pin', { pinned: isAlwaysOnTop }).catch(console.error);
    import('@tauri-apps/api/window')
      .then(({ getCurrentWindow }) => {
        void getCurrentWindow().setAlwaysOnTop(isAlwaysOnTop);
      })
      .catch(console.error);
  }, [hasWidgetHydrated, isAlwaysOnTop]);

  useEffect(() => {
    if (!widgetConfig && isReady) return;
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
  }, [widgetConfig, isReady]);

  useEffect(() => {
    if (widgetConfig?.opacity !== undefined) {
      document.documentElement.style.setProperty('--widget-opacity', `${widgetConfig.opacity}%`);
    }
  }, [widgetConfig?.opacity]);

  useEffect(() => {
    const initApp = async () => {
      try {
        const customSyncDir = getActiveAccountSyncDir();
        if (customSyncDir) {
          await registerVaultDirectoryScope(customSyncDir);
        }
        await useTasksStore.getState().initStore(tasksDb);
      } catch (error) {
        console.error('Failed to initialize tasks store:', error);
      } finally {
        setIsReady(true);
      }
      document.body.classList.add(WIDGET_MODE_CLASS);
      document.documentElement.classList.add(WIDGET_MODE_CLASS);
    };
    void initApp();
    return () => {
      document.body.classList.remove(WIDGET_MODE_CLASS);
      document.documentElement.classList.remove(WIDGET_MODE_CLASS);
    };
  }, []);

  if (!isReady) {
    return (
      <Box className="h-screen w-screen text-foreground flex items-center justify-center">
        Loading...
      </Box>
    );
  }

  return (
    <ErrorBoundary>
      <Box className="h-screen w-screen relative text-foreground p-0">
        <Box className={cn('absolute top-0', isNearRightEdge ? 'right-0' : 'left-0')}>
          <TaskWidget widgetId={widgetId} />
        </Box>
        <Toaster />
      </Box>
    </ErrorBoundary>
  );
}
