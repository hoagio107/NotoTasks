import { useEffect, useRef } from 'react';
import { useWidgetStore } from '@notoplus/core';
import { useTasksStore } from '@notoplus/tasks';
import { useDayAnchorStore } from '@/hooks/useAppLifecycle';
import { useMobileLocaleStore } from '@/i18n';
import { ANDROID_MAIN_WIDGET_ID, syncTasksToNativeWidget } from './widgetBridge';

const WIDGET_SYNC_DEBOUNCE_MS = 350;

export function useTasksWidgetSync(): void {
  const tasks = useTasksStore((s) => s.tasks);
  const projects = useTasksStore((s) => s.projects);
  const isInitialized = useTasksStore((s) => s.isInitialized);
  const showLunarCalendar = useTasksStore((s) => s.showLunarCalendar);
  const groupByTimeBlock = useTasksStore((s) => s.groupByTimeBlock);
  const widgetConfig = useWidgetStore((s) => s.widgets[ANDROID_MAIN_WIDGET_ID]);
  const locale = useMobileLocaleStore((s) => s.locale);
  const todayStartMs = useDayAnchorStore((s) => s.todayStartMs);
  const hasSyncedOnceRef = useRef(false);

  useEffect(() => {
    if (!isInitialized) return undefined;
    if (!hasSyncedOnceRef.current) {
      hasSyncedOnceRef.current = true;
      syncTasksToNativeWidget();
      return undefined;
    }
    const timer = setTimeout(() => {
      syncTasksToNativeWidget();
    }, WIDGET_SYNC_DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [
    tasks,
    projects,
    isInitialized,
    showLunarCalendar,
    groupByTimeBlock,
    widgetConfig,
    locale,
    todayStartMs,
  ]);
}
