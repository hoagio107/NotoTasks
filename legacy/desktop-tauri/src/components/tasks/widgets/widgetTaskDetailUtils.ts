import type React from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { invoke } from '@tauri-apps/api/core';
import { emit as tauriEmit } from '@tauri-apps/api/event';
import {
  useTasksStore,
  type Project,
  type Reminder,
  type RepeatConfig,
  type Task,
} from '@notoplus/tasks';
import { ACTION_DELAY_MS } from '@/constants/timeout';

interface StoreTagItem {
  id: string;
  name: string;
  color: string;
}

export type DetailPopupType =
  | 'date-picker'
  | 'project-picker'
  | 'tags-picker'
  | 'priority-picker'
  | 'repeat-picker'
  | 'duration'
  | 'reminders';

const MODE_DATE_PICKER = 'date-picker';
const MODE_TAGS_PICKER = 'tags-picker';
const MODE_PROJECT_PICKER = 'project-picker';
const MODE_PRIORITY_PICKER = 'priority-picker';

function hasScheduledClockTime(timestamp?: number): boolean {
  if (!timestamp) return false;
  const d = new Date(timestamp);
  return d.getHours() !== 0 || d.getMinutes() !== 0;
}

interface PopupSpec {
  width: number;
  height: number;
  data: Record<string, unknown>;
}

const POPUP_SPEC_BUILDERS: Record<
  DetailPopupType,
  (task: Task, projects: Project[]) => PopupSpec
> = {
  [MODE_DATE_PICKER]: (task) => ({
    width: 360,
    height: 580,
    data: {
      theme: 'system',
      mode: MODE_DATE_PICKER,
      scheduledDate: task.scheduledDate,
      dueDate: task.dueDate,
      hasTime: hasScheduledClockTime(task.scheduledDate),
      reminders: task.reminders,
      repeatConfig: task.repeatConfig,
      duration: task.duration,
      showExtraOptions: true,
      initialView: 'date',
    },
  }),
  'repeat-picker': (task) => ({
    width: 360,
    height: 580,
    data: {
      theme: 'system',
      mode: MODE_DATE_PICKER,
      scheduledDate: task.scheduledDate,
      dueDate: task.dueDate,
      hasTime: hasScheduledClockTime(task.scheduledDate),
      reminders: task.reminders,
      repeatConfig: task.repeatConfig,
      duration: task.duration,
      showExtraOptions: true,
      initialView: 'repeat',
    },
  }),
  [MODE_PROJECT_PICKER]: (task, projects) => ({
    width: 280,
    height: 360,
    data: {
      theme: 'system',
      mode: MODE_PROJECT_PICKER,
      projectId: task.projectId,
      projects: projects.map((p) => ({ id: p.id, name: p.name, color: p.color, emoji: p.emoji })),
    },
  }),
  [MODE_TAGS_PICKER]: (task) => ({
    width: 280,
    height: 360,
    data: { theme: 'system', mode: MODE_TAGS_PICKER, tags: task.tags },
  }),
  [MODE_PRIORITY_PICKER]: (task) => ({
    width: 224,
    height: 120,
    data: { theme: 'system', mode: MODE_PRIORITY_PICKER, priority: task.priority },
  }),
  duration: (task) => ({
    width: 224,
    height: 200,
    data: { theme: 'system', mode: MODE_DATE_PICKER, initialView: 'duration', duration: task.duration },
  }),
  reminders: (task) => ({
    width: 320,
    height: 380,
    data: {
      theme: 'system',
      mode: MODE_DATE_PICKER,
      initialView: 'reminders',
      reminders: task.reminders,
      scheduledDate: task.scheduledDate,
      hasTime: hasScheduledClockTime(task.scheduledDate),
    },
  }),
};

export function registerWidgetDetailPopupListeners(taskId: string): () => void {
  let isCancelled = false;
  const unlistens: Array<() => void> = [];

  const setup = async () => {
    const win = getCurrentWindow();
    const handlers = await Promise.all([
      win.listen('widget-popup-date', (event) => {
        const payload = event.payload as { startDate?: number; endDate?: number; newHasTime?: boolean };
        const upd: Partial<Task> = {
          scheduledDate: payload.startDate,
        };
        if (payload.endDate !== undefined) upd.dueDate = payload.endDate;
        useTasksStore.getState().updateTaskMetadata(taskId, upd);
      }),
      win.listen('widget-popup-reminders', (event) => {
        const payload = event.payload as { reminders?: Reminder[] } | Reminder[];
        const reminders = Array.isArray(payload) ? payload : (payload.reminders ?? []);
        useTasksStore.getState().updateTaskMetadata(taskId, { reminders });
      }),
      win.listen('widget-popup-repeat', (event) => {
        const raw = event.payload;
        let nextRepeat: RepeatConfig | undefined;
        if (raw && typeof raw === 'object' && 'repeatConfig' in raw) {
          nextRepeat = (raw as { repeatConfig?: RepeatConfig | null }).repeatConfig ?? undefined;
        } else if (raw && typeof raw === 'object') {
          nextRepeat = raw as RepeatConfig;
        }
        useTasksStore.getState().updateTaskMetadata(taskId, { repeatConfig: nextRepeat });
      }),
      win.listen('widget-popup-duration', (event) => {
        const payload = event.payload as { duration?: number } | number;
        const duration =
          typeof payload === 'object' && payload !== null ? payload.duration : payload;
        useTasksStore.getState().updateTaskMetadata(taskId, { duration });
      }),
      win.listen('widget-popup-project', (event) => {
        const val = event.payload as string;
        useTasksStore.getState().updateTaskMetadata(taskId, {
          projectId: val === 'inbox' ? undefined : val,
        });
      }),
      win.listen('widget-popup-tags-picker', (event) => {
        useTasksStore.getState().updateTaskMetadata(taskId, { tags: event.payload as string[] });
      }),
      win.listen('widget-popup-priority', (event) => {
        useTasksStore.getState().updateTaskMetadata(taskId, {
          priority: event.payload as Task['priority'],
        });
      }),
    ]);

    if (isCancelled) {
      handlers.forEach((u) => u());
    } else {
      unlistens.push(...handlers);
    }
  };

  void setup();

  return () => {
    isCancelled = true;
    unlistens.forEach((u) => u());
  };
}

function resolvePopupTargetElement(
  e: React.MouseEvent | Event | null,
  overrideTarget?: HTMLElement | null,
): HTMLElement | null {
  if (overrideTarget !== undefined) return overrideTarget;
  if (!e) return null;
  return (e.currentTarget ?? e.target) as HTMLElement | null;
}

export async function openWidgetTaskDetailPopup(params: {
  event: React.MouseEvent | Event | null;
  type: DetailPopupType;
  task: Task;
  projects: Project[];
  allStoreTags: StoreTagItem[];
  overrideTarget?: HTMLElement | null;
}): Promise<void> {
  const { event, type, task, projects, allStoreTags, overrideTarget } = params;
  if (event) {
    event.preventDefault();
    event.stopPropagation();
  }

  const target = resolvePopupTargetElement(event, overrideTarget);

  try {
    const win = getCurrentWindow();
    const scaleFactor = await win.scaleFactor();
    const logicalPos = (await win.outerPosition()).toLogical(scaleFactor);
    const logicalSize = (await win.outerSize()).toLogical(scaleFactor);

    const rect = target?.getBoundingClientRect();
    const screenX = rect ? logicalPos.x + rect.left : logicalPos.x + logicalSize.width / 2 - 128;
    const screenY = rect ? logicalPos.y + rect.bottom : logicalPos.y + logicalSize.height / 3;

    const spec = POPUP_SPEC_BUILDERS[type](task, projects);

    await invoke('spawn_widget_popup', {
      widgetId: win.label,
      parentLabel: win.label,
      x: screenX,
      y: screenY,
      width: spec.width,
      height: spec.height,
      data: JSON.stringify(spec.data),
    });

    if (type === MODE_TAGS_PICKER) {
      const tagsPayload = allStoreTags.map((tag) => ({
        id: tag.id,
        name: tag.name,
        color: tag.color,
      }));
      setTimeout(() => {
        tauriEmit('widget-context-tags-data', tagsPayload).catch(console.error);
      }, ACTION_DELAY_MS);
    }
  } catch (err) {
    console.error('[WidgetTaskDetailPanel] Failed to open popup:', err);
  }
}
