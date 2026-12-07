import { create } from 'zustand';
import { generateId } from '@notoplus/core';
import { toLocalDateKey, useTasksStore } from '@notoplus/tasks';
import { toast } from 'sonner';
import { useNotesStore } from './useNotesStore';
import { playNotificationAudio } from '../utils/notificationAudio';
import { isWithinDndHours, readNotificationPreferences } from '../utils/notificationSettings';
import {
  collectDueNotificationBatch,
  dispatchNativeOsToast,
  loadFiredReminderMap,
  saveFiredReminderMap,
} from '../utils/taskNotificationEngine';

const NOTIFICATIONS_STORAGE_KEY = 'app-notifications';
const SCHEDULER_INTERVAL_MS = 10_000;
const AUTO_SPAWN_INTERVAL_MS = 60_000;
const STORE_RESYNC_DEBOUNCE_MS = 800;
const MAX_STORED_NOTIFICATIONS = 100;

export interface AppNotification {
  id: string;
  title: string;
  body: string;
  timestamp: number;
  read: boolean;
  taskId?: string;
}

interface TriggerOptions {
  title?: string;
  ringtonePath?: string;
  shouldBypassDnd?: boolean;
}

interface NotificationsState {
  notifications: AppNotification[];
  checkInterval: number | null;
  unreadCount: number;

  init: () => void;
  startScheduler: () => void;
  stopScheduler: () => void;
  runSchedulerCheck: () => Promise<void>;
  trigger: (taskTitle: string, taskId?: string, options?: string | TriggerOptions) => Promise<void>;
  sendTestNotification: () => Promise<void>;
  openTaskFromNotification: (id: string, taskId?: string) => void;
  markAsRead: (id: string) => void;
  markAllAsRead: () => void;
  clearAll: () => void;
  saveToStorage: () => void;
  updateUnreadCount: () => void;
}

let isTickRunning = false;
let lastAutoSpawnCheckAt = 0;
let lastAutoSpawnDayKey = '';
let hasBoundGlobalHooks = false;
let resyncTimerId: number | null = null;

function navigateToTask(taskId: string): void {
  useNotesStore.setState({ activeNoteId: null });
  useNotesStore.getState().setCurrentView('tasks');
  useTasksStore.getState().selectTask(taskId);
}

function parseSavedNotifications(savedRaw: string | null): {
  cleaned: AppNotification[];
  didPruneLegacyMocks: boolean;
} {
  if (!savedRaw) return { cleaned: [], didPruneLegacyMocks: false };
  try {
    const parsed = JSON.parse(savedRaw) as AppNotification[];
    if (!Array.isArray(parsed)) return { cleaned: [], didPruneLegacyMocks: false };
    const cleaned = parsed.filter(
      (item) => item && typeof item.id === 'string' && !item.id.startsWith('mock-'),
    );
    return { cleaned, didPruneLegacyMocks: cleaned.length !== parsed.length };
  } catch (err) {
    console.warn('Failed to parse stored notifications', err);
    return { cleaned: [], didPruneLegacyMocks: false };
  }
}

export const useNotificationsStore = create<NotificationsState>((set, get) => ({
  notifications: [],
  checkInterval: null,
  unreadCount: 0,

  init: () => {
    const saved = localStorage.getItem(NOTIFICATIONS_STORAGE_KEY);
    if (saved) {
      const { cleaned, didPruneLegacyMocks } = parseSavedNotifications(saved);
      set({ notifications: cleaned });
      if (didPruneLegacyMocks) {
        get().saveToStorage();
      }
      get().updateUnreadCount();
    }

    get().startScheduler();

    if (!hasBoundGlobalHooks && typeof window !== 'undefined') {
      hasBoundGlobalHooks = true;
      const scheduleQuickCheck = () => {
        if (resyncTimerId) window.clearTimeout(resyncTimerId);
        resyncTimerId = window.setTimeout(() => {
          void get().runSchedulerCheck();
        }, STORE_RESYNC_DEBOUNCE_MS);
      };

      useTasksStore.subscribe((state, prevState) => {
        if (state.tasks !== prevState.tasks) {
          scheduleQuickCheck();
        }
      });
      window.addEventListener('focus', scheduleQuickCheck);
      document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible') scheduleQuickCheck();
      });
    }

    void get().runSchedulerCheck();
  },

  startScheduler: () => {
    const { checkInterval } = get();
    if (checkInterval) window.clearInterval(checkInterval);

    const interval = window.setInterval(() => {
      void get().runSchedulerCheck();
    }, SCHEDULER_INTERVAL_MS);

    set({ checkInterval: interval });
  },

  stopScheduler: () => {
    const { checkInterval } = get();
    if (checkInterval) {
      window.clearInterval(checkInterval);
      set({ checkInterval: null });
    }
  },

  runSchedulerCheck: async () => {
    if (isTickRunning) return;
    const tasksState = useTasksStore.getState();
    if (!tasksState.isInitialized) return;

    isTickRunning = true;
    try {
      const now = Date.now();
      const todayKey = toLocalDateKey(now);

      if (todayKey !== lastAutoSpawnDayKey || now - lastAutoSpawnCheckAt >= AUTO_SPAWN_INTERVAL_MS) {
        lastAutoSpawnCheckAt = now;
        lastAutoSpawnDayKey = todayKey;
        await tasksState.autoSpawnMissedTasks();
      }

      const prefs = readNotificationPreferences();
      if (isWithinDndHours(prefs, new Date(now))) return;

      const firedMap = loadFiredReminderMap(now);
      const batch = collectDueNotificationBatch(
        useTasksStore.getState().tasks,
        prefs,
        now,
        todayKey,
        firedMap,
      );

      for (const mutation of batch.reminderMutations) {
        await useTasksStore.getState().updateTaskMetadata(mutation.taskId, {
          reminders: mutation.reminders,
        });
      }

      for (const alert of batch.alerts) {
        await get().trigger(alert.body, alert.taskId, {
          title: alert.heading,
          ringtonePath: alert.ringtonePath,
        });
      }

      if (batch.hasFiredChanges) {
        saveFiredReminderMap(firedMap);
      }
    } finally {
      isTickRunning = false;
    }
  },

  trigger: async (taskTitle: string, taskId?: string, rawOptions?: string | TriggerOptions) => {
    const opts: TriggerOptions =
      typeof rawOptions === 'string' ? { ringtonePath: rawOptions } : (rawOptions ?? {});
    const prefs = readNotificationPreferences();
    if (!opts.shouldBypassDnd && isWithinDndHours(prefs, new Date())) return;

    const heading = opts.title ?? 'Task Reminder';
    const newNoti: AppNotification = {
      id: generateId(),
      title: heading,
      body: taskTitle,
      timestamp: Date.now(),
      read: false,
      taskId,
    };

    const nextList = [newNoti, ...get().notifications].slice(0, MAX_STORED_NOTIFICATIONS);
    set({ notifications: nextList });
    get().saveToStorage();
    get().updateUnreadCount();

    if (prefs.inAppEnabled) {
      toast(heading, {
        description: taskTitle,
        action: taskId
          ? {
              label: 'View',
              onClick: () => navigateToTask(taskId),
            }
          : undefined,
      });
    }

    const didPlayAudio = prefs.soundsEnabled
      ? await playNotificationAudio(prefs.soundType, opts.ringtonePath)
      : false;

    if (prefs.pushEnabled) {
      const shouldMuteOsToast = !prefs.soundsEnabled || didPlayAudio;
      await dispatchNativeOsToast(heading, taskTitle, shouldMuteOsToast);
    }
  },

  sendTestNotification: async () => {
    await get().trigger('Notifications and Windows Toast alerts are working!', undefined, {
      title: 'NotoTasks Test Alert',
      shouldBypassDnd: true,
    });
  },

  openTaskFromNotification: (id: string, taskId?: string) => {
    get().markAsRead(id);
    if (taskId) {
      navigateToTask(taskId);
    }
  },

  markAsRead: (id: string) => {
    const nextList = get().notifications.map((n) => (n.id === id && !n.read ? { ...n, read: true } : n));
    set({ notifications: nextList });
    get().saveToStorage();
    get().updateUnreadCount();
  },

  markAllAsRead: () => {
    const nextList = get().notifications.map((n) => ({ ...n, read: true }));
    set({ notifications: nextList });
    get().saveToStorage();
    get().updateUnreadCount();
  },

  clearAll: () => {
    set({ notifications: [] });
    get().saveToStorage();
    get().updateUnreadCount();
  },

  saveToStorage: () => {
    try {
      localStorage.setItem(NOTIFICATIONS_STORAGE_KEY, JSON.stringify(get().notifications));
    } catch (err) {
      console.warn('Failed to save notifications to storage', err);
    }
  },

  updateUnreadCount: () => {
    const unreadCount = get().notifications.filter((n) => !n.read).length;
    set({ unreadCount });
  },
}));
