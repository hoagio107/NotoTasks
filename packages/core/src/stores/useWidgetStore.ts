import { create } from 'zustand';
import { createJSONStorage, persist, type StateStorage } from 'zustand/middleware';

export type WidgetViewMode = 'timeline' | 'calendar' | 'project' | 'overdue' | 'unplanned';
export type WidgetSortBy = 'default' | 'priority' | 'name' | 'date';

export interface WidgetConfig {
  theme: 'light' | 'dark' | 'system';
  opacity: number;
  stickToTop: boolean;
  showInputBox: boolean;
  groupBy: 'custom' | 'date' | 'list';
  sortBy: WidgetSortBy;
  hideCompleted: boolean;
  viewMode: WidgetViewMode;
  viewProjectId?: string;
  alwaysOnTop: boolean;
}

export const DEFAULT_WIDGET_CONFIG: WidgetConfig = {
  theme: 'dark',
  opacity: 80,
  stickToTop: false,
  showInputBox: true,
  groupBy: 'custom',
  sortBy: 'default',
  hideCompleted: false,
  viewMode: 'timeline',
  alwaysOnTop: true,
};

function normalizeWidgetConfig(raw: Partial<WidgetConfig> & { sortBy?: string }): WidgetConfig {
  const normalizedSort: WidgetSortBy =
    raw.sortBy === 'priority' || raw.sortBy === 'name' || raw.sortBy === 'date'
      ? raw.sortBy
      : 'default';
  return {
    ...DEFAULT_WIDGET_CONFIG,
    ...raw,
    sortBy: normalizedSort,
  };
}

function normalizeWidgetsMap(
  widgets: Record<string, Partial<WidgetConfig> & { sortBy?: string }> | undefined,
): Record<string, WidgetConfig> {
  if (!widgets) return {};
  const result: Record<string, WidgetConfig> = {};
  for (const [id, cfg] of Object.entries(widgets)) {
    if (cfg && typeof cfg === 'object') {
      result[id] = normalizeWidgetConfig(cfg);
    }
  }
  return result;
}

interface BrowserStorageLike {
  getItem: (name: string) => string | null;
  setItem: (name: string, value: string) => void;
  removeItem: (name: string) => void;
}

const memoryFallback = new Map<string, string>();
let injectedStorageAdapter: StateStorage | null = null;
let rehydrationPromise: Promise<void> = Promise.resolve();

function resolveDefaultStorage(): StateStorage {
  const globalObj = globalThis as { localStorage?: BrowserStorageLike };
  return {
    getItem: async (name: string) => {
      if (injectedStorageAdapter) return injectedStorageAdapter.getItem(name);
      if (globalObj.localStorage) return globalObj.localStorage.getItem(name);
      return memoryFallback.get(name) ?? null;
    },
    setItem: async (name: string, value: string) => {
      if (injectedStorageAdapter) {
        await injectedStorageAdapter.setItem(name, value);
        return;
      }
      if (globalObj.localStorage) {
        globalObj.localStorage.setItem(name, value);
        return;
      }
      memoryFallback.set(name, value);
    },
    removeItem: async (name: string) => {
      if (injectedStorageAdapter) {
        await injectedStorageAdapter.removeItem(name);
        return;
      }
      if (globalObj.localStorage) {
        globalObj.localStorage.removeItem(name);
        return;
      }
      memoryFallback.delete(name);
    },
  };
}

export function setWidgetStorageAdapter(adapter: StateStorage): Promise<void> {
  injectedStorageAdapter = adapter;
  const maybePromise = useWidgetStore.persist.rehydrate();
  rehydrationPromise = Promise.resolve(maybePromise).then(() => {
    useWidgetStore.setState({ hasHydrated: true });
  });
  return rehydrationPromise;
}

export function waitForWidgetHydration(): Promise<void> {
  if (useWidgetStore.getState().hasHydrated) {
    return Promise.resolve();
  }
  return rehydrationPromise;
}

interface WidgetStore {
  widgets: Record<string, WidgetConfig>;
  updatedAt: number;
  hasHydrated: boolean;
  updateWidgetConfig: (id: string, updates: Partial<WidgetConfig>) => void;
  removeWidgetConfig: (id: string) => void;
}

export const useWidgetStore = create<WidgetStore>()(
  persist(
    (set) => ({
      widgets: {},
      updatedAt: 0,
      hasHydrated: false,

      updateWidgetConfig: (id, updates) =>
        set((state) => ({
          widgets: {
            ...state.widgets,
            [id]: normalizeWidgetConfig({
              ...(state.widgets[id] ?? DEFAULT_WIDGET_CONFIG),
              ...updates,
            }),
          },
          updatedAt: Date.now(),
        })),

      removeWidgetConfig: (id) =>
        set((state) => {
          const newWidgets = { ...state.widgets };
          delete newWidgets[id];
          return { widgets: newWidgets, updatedAt: Date.now() };
        }),
    }),
    {
      name: 'notoplus-widget-storage',
      storage: createJSONStorage(resolveDefaultStorage),
      partialize: (state) => ({
        widgets: state.widgets,
        updatedAt: state.updatedAt,
      }),
      merge: (persistedState, currentState) => {
        const persisted = persistedState as
          | { widgets?: Record<string, Partial<WidgetConfig>>; updatedAt?: number }
          | undefined;
        return {
          ...currentState,
          widgets: normalizeWidgetsMap(persisted?.widgets),
          updatedAt: typeof persisted?.updatedAt === 'number' ? persisted.updatedAt : 0,
          hasHydrated: true,
        };
      },
      onRehydrateStorage: () => () => {
        useWidgetStore.setState({ hasHydrated: true });
      },
    },
  ),
);

interface StorageEventLike {
  key?: string | null;
  newValue?: string | null;
}

interface BrowserWindowLike {
  addEventListener?: (type: string, listener: (event: StorageEventLike) => void) => void;
}

function isWidgetStoragePayload(
  value: unknown,
): value is { state: { widgets?: Record<string, Partial<WidgetConfig>>; updatedAt?: number } } {
  if (typeof value !== 'object' || value === null || !('state' in value)) {
    return false;
  }
  const state = (value as { state: unknown }).state;
  return typeof state === 'object' && state !== null;
}

const browserWindow = (globalThis as { window?: BrowserWindowLike }).window;
if (browserWindow && typeof browserWindow.addEventListener === 'function') {
  browserWindow.addEventListener('storage', (event: StorageEventLike) => {
    if (event.key !== 'notoplus-widget-storage' || !event.newValue) {
      return;
    }
    try {
      const parsed: unknown = JSON.parse(event.newValue);
      if (!isWidgetStoragePayload(parsed)) return;

      const incomingWidgets = normalizeWidgetsMap(parsed.state.widgets);
      const incomingUpdatedAt =
        typeof parsed.state.updatedAt === 'number' ? parsed.state.updatedAt : Date.now();
      const currentUpdatedAt = useWidgetStore.getState().updatedAt;

      if (incomingUpdatedAt >= currentUpdatedAt) {
        useWidgetStore.setState({
          widgets: incomingWidgets,
          updatedAt: incomingUpdatedAt,
        });
      }
    } catch (err) {
      console.error('Failed to parse widget storage sync', err);
    }
  });
}
