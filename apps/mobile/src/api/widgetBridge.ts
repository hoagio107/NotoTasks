import { AppRegistry, Linking, PermissionsAndroid, Platform } from 'react-native';
import { useWidgetStore } from '@notoplus/core';
import {
  parseNaturalTaskCommand,
  parsedVoiceTaskToAddOptions,
  useTasksStore,
} from '@notoplus/tasks';
import NotoWidgetModule, { type QuickNotifConfig } from '@modules/noto-widget/src/NotoWidgetModule';
import { useMobileLocaleStore } from '@/i18n';
import { reconcileNativeAlarms } from './alarmManager';
import {
  ensureMobileWidgetHydrated,
  mobileLocaleStorageAdapter,
  mobileStorageAdapter,
} from './mobileStorageAdapter';
import { buildWidgetSnapshotJson } from './widgetSnapshotBuilder';

export { buildWidgetSnapshotJson };

export const ANDROID_MAIN_WIDGET_ID = 'android-main';

export type WidgetDeepLinkCommand =
  | { type: 'add-task'; unplanned?: boolean; dueDateMs?: number; projectId?: string }
  | { type: 'voice-add'; initialText?: string }
  | { type: 'open-task'; taskId: string }
  | { type: 'tab'; tab: 'calendar' | 'inbox' }
  | { type: 'workspace-route'; route: 'overdue' | 'widgets' };

interface PendingWidgetToggleEntry {
  taskId: string;
  timestamp: number;
}

function isPendingWidgetToggleEntry(value: unknown): value is PendingWidgetToggleEntry {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as { taskId?: unknown; timestamp?: unknown };
  return (
    typeof candidate.taskId === 'string' &&
    candidate.taskId.length > 0 &&
    typeof candidate.timestamp === 'number' &&
    Number.isFinite(candidate.timestamp)
  );
}

function parsePendingTogglesJson(rawJson: string): PendingWidgetToggleEntry[] {
  if (!rawJson || rawJson === '[]') return [];
  try {
    const parsed: unknown = JSON.parse(rawJson);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(isPendingWidgetToggleEntry);
  } catch (err) {
    console.warn('Failed to parse pending widget toggles JSON', err);
    return [];
  }
}

let activeDrainPromise: Promise<boolean> | null = null;

export async function drainPendingWidgetToggles(): Promise<boolean> {
  if (!NotoWidgetModule) return false;
  if (activeDrainPromise) return activeDrainPromise;

  activeDrainPromise = (async (): Promise<boolean> => {
    try {
      const rawJson = NotoWidgetModule.drainPendingToggles();
      const entries = parsePendingTogglesJson(rawJson);
      if (entries.length === 0) return false;

      const storeSnapshot = useTasksStore.getState();
      const toggleCounts = new Map<string, number>();

      for (const entry of entries) {
        const existingTask = storeSnapshot.tasks.find((t) => t.id === entry.taskId);
        const taskUpdatedAt = existingTask?.updatedAt ?? 0;
        if (taskUpdatedAt > entry.timestamp) {
          continue;
        }
        toggleCounts.set(entry.taskId, (toggleCounts.get(entry.taskId) ?? 0) + 1);
      }

      let hasAppliedAny = false;
      for (const [taskId, count] of toggleCounts.entries()) {
        if (count % 2 === 1) {
          await useTasksStore.getState().toggleTask(taskId);
          hasAppliedAny = true;
        }
      }
      return hasAppliedAny;
    } catch (err) {
      console.warn('Failed draining pending widget toggles', err);
      return false;
    } finally {
      activeDrainPromise = null;
    }
  })();

  return activeDrainPromise;
}

const ANDROID_TIRAMISU_API = 33;
const DEFAULT_RESURFACE_MINUTES = 15;

interface PendingQuickAddEntry {
  text: string;
  timestamp: number;
}

function isPendingQuickAddEntry(value: unknown): value is PendingQuickAddEntry {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as { text?: unknown; timestamp?: unknown };
  return (
    typeof candidate.text === 'string' &&
    candidate.text.trim().length > 0 &&
    typeof candidate.timestamp === 'number' &&
    Number.isFinite(candidate.timestamp)
  );
}

function parsePendingQuickAddsJson(rawJson: string): PendingQuickAddEntry[] {
  if (!rawJson || rawJson === '[]') return [];
  try {
    const parsed: unknown = JSON.parse(rawJson);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(isPendingQuickAddEntry);
  } catch (err) {
    console.warn('Failed to parse pending quick-adds JSON', err);
    return [];
  }
}

let activeQuickAddDrainPromise: Promise<boolean> | null = null;

export async function drainPendingQuickAdds(): Promise<boolean> {
  if (!NotoWidgetModule) return false;
  if (activeQuickAddDrainPromise) return activeQuickAddDrainPromise;

  activeQuickAddDrainPromise = (async (): Promise<boolean> => {
    try {
      const rawJson = NotoWidgetModule.drainPendingQuickAdds();
      const entries = parsePendingQuickAddsJson(rawJson);
      if (entries.length === 0) return false;

      const store = useTasksStore.getState();
      for (const entry of entries) {
        const parsed = parseNaturalTaskCommand(entry.text, entry.timestamp);
        const title = parsed.title.trim() || entry.text.trim();
        if (!title) continue;
        await store.addTask(title, parsedVoiceTaskToAddOptions(parsed));
      }
      return true;
    } catch (err) {
      console.warn('Failed draining pending quick-add tasks', err);
      return false;
    } finally {
      activeQuickAddDrainPromise = null;
    }
  })();

  return activeQuickAddDrainPromise;
}

export async function ensurePostNotificationsPermission(): Promise<boolean> {
  if (Platform.OS !== 'android') return false;
  if (typeof Platform.Version === 'number' && Platform.Version < ANDROID_TIRAMISU_API) {
    return true;
  }
  try {
    const perm = PermissionsAndroid.PERMISSIONS.POST_NOTIFICATIONS;
    if (!perm) return true;
    const alreadyGranted = await PermissionsAndroid.check(perm);
    if (alreadyGranted) return true;
    const result = await PermissionsAndroid.request(perm);
    return result === PermissionsAndroid.RESULTS.GRANTED;
  } catch (err) {
    console.warn('Failed requesting POST_NOTIFICATIONS permission', err);
    return false;
  }
}

export function getQuickNotificationConfig(): QuickNotifConfig {
  if (!NotoWidgetModule) {
    return { isEnabled: false, resurfaceMinutes: DEFAULT_RESURFACE_MINUTES };
  }
  try {
    return NotoWidgetModule.getQuickNotifConfig();
  } catch (err) {
    console.warn('Failed reading quick notification config', err);
    return { isEnabled: false, resurfaceMinutes: DEFAULT_RESURFACE_MINUTES };
  }
}

export async function configureQuickNotification(
  isEnabled: boolean,
  resurfaceMinutes: number,
): Promise<boolean> {
  if (!NotoWidgetModule) return false;
  if (isEnabled) {
    await ensurePostNotificationsPermission();
  }
  try {
    NotoWidgetModule.configureQuickNotif(isEnabled, resurfaceMinutes);
    return true;
  } catch (err) {
    console.warn('Failed configuring quick notification', err);
    return false;
  }
}

export function syncTasksToNativeWidget(): void {
  if (!NotoWidgetModule) return;
  try {
    const { tasks, projects } = useTasksStore.getState();
    const cfg = useWidgetStore.getState().widgets[ANDROID_MAIN_WIDGET_ID];
    const json = buildWidgetSnapshotJson(tasks, projects, cfg);
    NotoWidgetModule.syncWidgetData(json);
  } catch (err) {
    console.warn('Failed to sync snapshot to Android AppWidget', err);
  }
}

export function requestNativeWidgetPin(
  kind: 'list' | 'quick_add',
): 'pinned' | 'unsupported' {
  syncTasksToNativeWidget();
  if (!NotoWidgetModule) return 'unsupported';
  try {
    return NotoWidgetModule.requestPinWidget(kind) ? 'pinned' : 'unsupported';
  } catch (err) {
    console.warn('Failed to request native widget pin', err);
    return 'unsupported';
  }
}

function extractQueryParam(queryString: string, keys: readonly string[]): string | undefined {
  if (!queryString) return undefined;
  for (const pair of queryString.split('&')) {
    const [rawKey, rawVal = ''] = pair.split('=');
    if (keys.includes(rawKey)) {
      try {
        const decoded = decodeURIComponent(rawVal.replace(/\+/g, ' ')).trim();
        return decoded || undefined;
      } catch (err) {
        console.warn('Failed decoding deep link query param', err);
        return undefined;
      }
    }
  }
  return undefined;
}

function parseLocalDateKeyMs(dateKey: string | undefined): number | undefined {
  if (!dateKey || !/^\d{4}-\d{2}-\d{2}$/.test(dateKey)) return undefined;
  const [y, m, d] = dateKey.split('-').map(Number);
  const ts = new Date(y, m - 1, d).getTime();
  return Number.isFinite(ts) ? ts : undefined;
}

function parseWidgetUrl(url: string | null): WidgetDeepLinkCommand | null {
  if (!url || !url.startsWith('nototasks://')) return null;
  const rawSuffix = url.slice('nototasks://'.length).replace(/^\/+/, '');
  const [path, query = ''] = rawSuffix.split('?');
  if (path === 'add-task') {
    const isUnplanned = query.split('&').includes('mode=inbox');
    const dueDateMs = parseLocalDateKeyMs(extractQueryParam(query, ['date']));
    const projectId = extractQueryParam(query, ['projectId']);
    return { type: 'add-task', unplanned: isUnplanned, dueDateMs, projectId };
  }
  if (path === 'voice-add') {
    return { type: 'voice-add', initialText: extractQueryParam(query, ['text', 'q']) };
  }
  if (path === 'today' || path === 'calendar') return { type: 'tab', tab: 'calendar' };
  if (path === 'inbox') return { type: 'tab', tab: 'inbox' };
  if (path === 'overdue') return { type: 'workspace-route', route: 'overdue' };
  if (path === 'widgets') return { type: 'workspace-route', route: 'widgets' };
  if (path.startsWith('task/')) {
    const taskId = path.slice('task/'.length).trim();
    if (taskId) return { type: 'open-task', taskId };
  }
  return null;
}

export function subscribeWidgetDeepLinks(
  onCommand: (cmd: WidgetDeepLinkCommand) => void,
): () => void {
  void Linking.getInitialURL()
    .then((initialUrl) => {
      const cmd = parseWidgetUrl(initialUrl);
      if (cmd) onCommand(cmd);
    })
    .catch((err) => {
      console.warn('Failed reading initial widget deep link', err);
    });

  const sub = Linking.addEventListener('url', ({ url }) => {
    const cmd = parseWidgetUrl(url);
    if (cmd) onCommand(cmd);
  });

  return () => sub.remove();
}

const WidgetHeadlessTask = async (data: { ACTION?: string; TASK_ID?: string; TEXT?: string }) => {
  if (data.ACTION !== 'TOGGLE_TASK' && data.ACTION !== 'QUICK_ADD_TEXT') return;
  try {
    await useMobileLocaleStore.getState().initLocale(mobileLocaleStorageAdapter);
    await ensureMobileWidgetHydrated();
    const store = useTasksStore.getState();
    if (!store.isInitialized) {
      await store.initStore(mobileStorageAdapter);
    }
    const didToggle = await drainPendingWidgetToggles();
    const didQuickAdd = await drainPendingQuickAdds();
    if (didToggle || didQuickAdd) {
      await reconcileNativeAlarms(useTasksStore.getState().tasks);
    }
    syncTasksToNativeWidget();
  } catch (err) {
    console.error('WidgetHeadlessTask failed handling native action', err);
  }
};

AppRegistry.registerHeadlessTask('WidgetHeadlessTask', () => WidgetHeadlessTask);
