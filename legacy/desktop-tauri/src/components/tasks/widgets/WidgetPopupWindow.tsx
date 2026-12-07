import React, { useEffect, useRef, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { emitTo, listen } from '@tauri-apps/api/event';
import { Box } from '@/components/ui/Box';
import { POPUP_FOCUS_GUARD_MS, CLICK_GUARD_RESET_MS, FOCUS_DELAY_MS } from '@/constants/timeout';
import { WidgetProjectView } from '../TaskProjectPopover';
import { WidgetTagsView } from '../TaskTagsPopover';
import { WidgetDatePickerView } from '../TaskDatePickerDrawer';
import {
  CONTEXT_ACTION_EVENT,
  PriorityView,
  DurationView,
  RemindersView,
  RepeatView,
  ContextMenuView,
  type PopupData,
  type PopupTag,
} from './WidgetPopupViews';

const CONTEXT_MENU_MODE = 'context-menu';

function parsePopupData(raw: string): PopupData {
  try {
    const parsed = JSON.parse(decodeURIComponent(raw)) as Partial<PopupData>;
    return {
      theme: parsed.theme ?? 'system',
      mode: parsed.mode ?? 'add-task',
      taskId: parsed.taskId,
      cancelled: parsed.cancelled,
      priority: parsed.priority ?? 'none',
      projectId: parsed.projectId ?? 'inbox',
      projects: parsed.projects ?? [],
      tags: parsed.tags ?? [],
      allTags: parsed.allTags?.length ? parsed.allTags : undefined,
      scheduledDate: parsed.scheduledDate,
      dueDate: parsed.dueDate,
      hasTime: parsed.hasTime ?? false,
      duration: parsed.duration,
      reminders: parsed.reminders ?? [],
      repeatConfig: parsed.repeatConfig,
      initialView: parsed.initialView ?? 'date',
    };
  } catch {
    return {
      theme: 'system',
      mode: 'add-task',
      priority: 'none',
      projectId: 'inbox',
      projects: [],
      tags: [],
      allTags: undefined,
    };
  }
}

interface PopupModeRenderContext {
  currentMode: string;
  widgetId: string;
  data: PopupData;
  receivedTags?: PopupTag[];
  emit: (event: string, payload: unknown) => void;
  setMode: (mode: string) => void;
}

const POPUP_MODE_RENDERERS: Record<string, (ctx: PopupModeRenderContext) => React.ReactNode> = {
  [CONTEXT_MENU_MODE]: (ctx) => (
    <ContextMenuView widgetId={ctx.widgetId} data={ctx.data} emit={ctx.emit} setMode={ctx.setMode} />
  ),
  'context-project-picker': (ctx) => (
    <WidgetProjectView
      projects={ctx.data.projects}
      projectId={ctx.data.projectId}
      onChange={(v) => ctx.emit(CONTEXT_ACTION_EVENT, { widgetId: ctx.widgetId, taskId: ctx.data.taskId, action: 'move', projectId: v })}
      onClose={() => ctx.setMode(CONTEXT_MENU_MODE)}
    />
  ),
  'context-tags-picker': (ctx) => (
    <WidgetTagsView
      allTags={ctx.receivedTags}
      tags={ctx.data.tags}
      onChange={(tags) => ctx.emit(CONTEXT_ACTION_EVENT, { widgetId: ctx.widgetId, taskId: ctx.data.taskId, action: 'tags', tags })}
      onClose={() => ctx.setMode(CONTEXT_MENU_MODE)}
    />
  ),
  'priority-picker': (ctx) => (
    <PriorityView data={ctx.data} onSelect={(v) => ctx.emit('widget-popup-priority', v)} />
  ),
  'project-picker': (ctx) => (
    <WidgetProjectView
      projects={ctx.data.projects}
      projectId={ctx.data.projectId}
      onChange={(v) => ctx.emit('widget-popup-project', v)}
      onClose={() => void getCurrentWindow().close()}
    />
  ),
  'tags-picker': (ctx) => (
    <WidgetTagsView
      allTags={ctx.receivedTags}
      tags={ctx.data.tags}
      onChange={(tags) => ctx.emit('widget-popup-tags-picker', tags)}
      onClose={() => void getCurrentWindow().close()}
    />
  ),
  'date-picker': (ctx) => (
    <WidgetDatePickerView
      scheduledDate={ctx.data.scheduledDate}
      dueDate={ctx.data.dueDate}
      hasTime={Boolean(ctx.data.hasTime)}
      reminders={ctx.data.reminders as Parameters<typeof WidgetDatePickerView>[0]['reminders']}
      repeatConfig={ctx.data.repeatConfig as Parameters<typeof WidgetDatePickerView>[0]['repeatConfig']}
      duration={ctx.data.duration}
      showExtraOptions
      showTimeOnly
      initialView={(ctx.data.initialView === 'repeat' ? 'date' : (ctx.data.initialView as 'date' | 'time')) ?? 'date'}
      onChange={(startDate, newHasTime, endDate) =>
        ctx.emit('widget-popup-date', { startDate, endDate, newHasTime })
      }
      onUpdateReminders={(r) => ctx.emit('widget-popup-reminders', { reminders: r })}
      onUpdateRepeatConfig={(r) => ctx.emit('widget-popup-repeat', { repeatConfig: r })}
      onUpdateDuration={(d) => ctx.emit('widget-popup-duration', { duration: d })}
      onClose={() => void getCurrentWindow().close()}
      onOpenPriority={() => {}}
    />
  ),
  reminders: (ctx) => <RemindersView data={ctx.data} onDone={(r) => ctx.emit('widget-popup-reminders', r)} />,
  repeat: (ctx) => <RepeatView onDone={(r) => ctx.emit('widget-popup-repeat', r)} />,
};

function renderPopupModeContent(ctx: PopupModeRenderContext): React.ReactNode {
  const renderer = POPUP_MODE_RENDERERS[ctx.currentMode];
  if (renderer) return renderer(ctx);
  if (ctx.data.initialView === 'duration') {
    return <DurationView data={ctx.data} onDone={(m) => ctx.emit('widget-popup-duration', m)} />;
  }
  return (
    <>
      <PriorityView data={ctx.data} onSelect={(v) => ctx.emit('widget-popup-priority', v)} />
      <Box className="mx-3 h-px bg-border" />
      <WidgetProjectView
        projectId={ctx.data.projectId}
        onChange={(v) => ctx.emit('widget-popup-project', v)}
        onClose={() => void getCurrentWindow().close()}
      />
    </>
  );
}

function usePopupThemeEffect(theme: PopupData['theme']): void {
  useEffect(() => {
    if (!theme) return;
    const applyTheme = () => {
      const isSystemDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
      const isDark = theme === 'dark' || (theme === 'system' && isSystemDark);
      document.documentElement.classList.toggle('dark', isDark);
    };
    applyTheme();
    if (theme === 'system') {
      const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
      mediaQuery.addEventListener('change', applyTheme);
      window.addEventListener('focus', applyTheme);
      return () => {
        mediaQuery.removeEventListener('change', applyTheme);
        window.removeEventListener('focus', applyTheme);
      };
    }
  }, [theme]);
}

export function WidgetPopupWindow() {
  const params = new URLSearchParams(window.location.search);
  const widgetId = params.get('widget_id') ?? 'default';
  const data = parsePopupData(params.get('data') ?? '');
  const widgetLabel = params.get('parent_label') ?? `task_widget_${widgetId}`;

  const [internalMode, setInternalMode] = useState(data.mode);
  const [receivedTags, setReceivedTags] = useState<PopupTag[] | undefined>(data.allTags);
  const hasEmittedAction = useRef(false);
  const guardRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const isClickingRef = useRef(false);

  usePopupThemeEffect(data.theme);

  useEffect(() => {
    document.body.style.backgroundColor = 'transparent';
    document.documentElement.style.backgroundColor = 'transparent';
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let isCancelled = false;
    listen('widget-context-tags-data', (event) => {
      setReceivedTags(event.payload as PopupTag[]);
    }).then((fn) => {
      if (isCancelled) fn();
      else unlisten = fn;
    });
    return () => {
      isCancelled = true;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    void getCurrentWindow().show().then(() => getCurrentWindow().setFocus());
    let unlisten: (() => void) | null = null;

    const onMouseDown = () => { isClickingRef.current = true; };
    const onMouseUp = () => {
      setTimeout(() => { isClickingRef.current = false; }, CLICK_GUARD_RESET_MS);
    };
    document.addEventListener('mousedown', onMouseDown);
    document.addEventListener('mouseup', onMouseUp);

    guardRef.current = setTimeout(() => {
      void getCurrentWindow().onFocusChanged(({ payload: isFocused }) => {
        if (!isFocused && !isClickingRef.current && !hasEmittedAction.current) {
          void getCurrentWindow().close();
        }
      }).then((fn) => { unlisten = fn; });
    }, POPUP_FOCUS_GUARD_MS);

    return () => {
      if (guardRef.current) clearTimeout(guardRef.current);
      unlisten?.();
      document.removeEventListener('mousedown', onMouseDown);
      document.removeEventListener('mouseup', onMouseUp);
      if (!hasEmittedAction.current) {
        emitTo(widgetLabel, 'widget-popup-closed', {}).catch(console.error);
      }
    };
  }, [widgetLabel]);

  const emit = async (event: string, payload: unknown) => {
    try {
      hasEmittedAction.current = true;
      await emitTo(widgetLabel, event, payload);
      setTimeout(() => { void getCurrentWindow().close(); }, FOCUS_DELAY_MS);
    } catch (e) {
      console.error('Failed to emit', e);
    }
  };

  return (
    <Box className="inline-flex flex-col min-w-56 bg-background border border-border rounded-xl overflow-hidden text-foreground">
      {renderPopupModeContent({
        currentMode: internalMode,
        widgetId,
        data,
        receivedTags,
        emit,
        setMode: setInternalMode,
      })}
    </Box>
  );
}
