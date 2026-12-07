import { useEffect, useState } from 'react';
import { AppState, type AppStateStatus } from 'react-native';
import { create } from 'zustand';
import { addDays, startOfDay, useTasksStore } from '@notoplus/tasks';
import {
  ensureMobileWidgetHydrated,
  mobileLocaleStorageAdapter,
  mobileStorageAdapter,
} from '@/api/mobileStorageAdapter';
import {
  drainPendingQuickAdds,
  drainPendingWidgetToggles,
  ensurePostNotificationsPermission,
  getQuickNotificationConfig,
  syncTasksToNativeWidget,
} from '@/api/widgetBridge';
import { MIDNIGHT_ROLLOVER_BUFFER_MS } from '@/constants/tasks';
import { useMobileLocaleStore } from '@/i18n';
import { mobileGoogleAuth } from '@/services/MobileGoogleAuth';
import { mobileSyncOrchestrator } from '@/services/MobileSyncOrchestrator';

interface DayAnchorState {
  todayStartMs: number;
  refreshTodayAnchor: () => boolean;
}

export const useDayAnchorStore = create<DayAnchorState>((set, get) => ({
  todayStartMs: startOfDay(Date.now()),
  refreshTodayAnchor: () => {
    const nextStart = startOfDay(Date.now());
    if (nextStart !== get().todayStartMs) {
      set({ todayStartMs: nextStart });
      return true;
    }
    return false;
  },
}));

function msUntilNextLocalMidnight(): number {
  const now = Date.now();
  const tomorrowMidnight = startOfDay(addDays(now, 1));
  return Math.max(MIDNIGHT_ROLLOVER_BUFFER_MS, tomorrowMidnight - now + MIDNIGHT_ROLLOVER_BUFFER_MS);
}

export function useAppLifecycle(): { initError: string | null } {
  const [initError, setInitError] = useState<string | null>(null);

  useEffect(() => {
    let isMounted = true;
    let midnightTimer: ReturnType<typeof setTimeout> | null = null;

    const scheduleNextMidnightRollover = () => {
      if (!isMounted) return;
      if (midnightTimer) clearTimeout(midnightTimer);
      const delayMs = msUntilNextLocalMidnight();
      midnightTimer = setTimeout(() => {
        if (!isMounted) return;
        useDayAnchorStore.getState().refreshTodayAnchor();
        if (useTasksStore.getState().isInitialized) {
          void useTasksStore
            .getState()
            .autoSpawnMissedTasks()
            .then(() => {
              syncTasksToNativeWidget();
            })
            .catch((err: unknown) => {
              console.warn('Midnight autoSpawnMissedTasks failed', err);
            });
        }
        scheduleNextMidnightRollover();
      }, delayMs);
    };

    const unsubscribeAfterSave = useTasksStore.subscribeAfterSave(() => {
      syncTasksToNativeWidget();
    });

    const appStateSub = AppState.addEventListener('change', (nextState: AppStateStatus) => {
      if (nextState !== 'active') return;
      useDayAnchorStore.getState().refreshTodayAnchor();
      if (!useTasksStore.getState().isInitialized) return;

      void (async () => {
        await drainPendingWidgetToggles();
        await drainPendingQuickAdds();
        await useTasksStore.getState().autoSpawnMissedTasks();
        syncTasksToNativeWidget();
      })().catch((err: unknown) => {
        console.warn('Foreground resume lifecycle sync failed', err);
      });
    });

    void (async () => {
      try {
        await useMobileLocaleStore.getState().initLocale(mobileLocaleStorageAdapter);
        await ensureMobileWidgetHydrated();
        await useTasksStore.getState().initStore(mobileStorageAdapter);
        if (!isMounted) return;

        await drainPendingWidgetToggles();
        await drainPendingQuickAdds();
        await useTasksStore.getState().autoSpawnMissedTasks();
        if (getQuickNotificationConfig().isEnabled) {
          await ensurePostNotificationsPermission();
        }
        syncTasksToNativeWidget();

        void mobileGoogleAuth.init();
        mobileSyncOrchestrator.init();
        scheduleNextMidnightRollover();
      } catch (err: unknown) {
        if (!isMounted) return;
        setInitError(err instanceof Error ? err.message : String(err));
      }
    })();

    return () => {
      isMounted = false;
      if (midnightTimer) clearTimeout(midnightTimer);
      appStateSub.remove();
      unsubscribeAfterSave();
      mobileSyncOrchestrator.destroy();
    };
  }, []);

  return { initError };
}
