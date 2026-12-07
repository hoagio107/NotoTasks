import { useCallback, useRef, useEffect } from 'react';
import { create } from 'zustand';
import { WIDGET_RESTORE_DELAY_MS } from '../constants/timeout';

// Default widget window dimensions (must match spawn_task_widget in lib.rs)
export const WIDGET_DEFAULT_WIDTH = 320;
export const WIDGET_DEFAULT_HEIGHT = 520;

// Extra width for context-menu / popover expansion (context menu 224 + sub-menu 192 + gap)
export const WIDGET_DROPDOWN_EXTRA_WIDTH = 480;
// Extra width for the TaskDetailPanel (16 gap + 480 panel + 4 margin = 500)
export const WIDGET_DIALOG_EXTRA_WIDTH = 500;

const IS_WIDGET =
  typeof window !== 'undefined' &&
  new URLSearchParams(window.location.search).get('widget') === 'true';

// ---------------------------------------------------------------------------
// Store
// ---------------------------------------------------------------------------
interface WidgetSizeStore {
  isExpanded: boolean;
  originalWidth: number;
  originalHeight: number;
  isNearRightEdge: boolean;
  isNearBottomEdge: boolean;
  initOriginalSize: (w: number, h: number) => void;
  setExpanded: (expanded: boolean) => void;
  setEdgeInfo: (nearRight: boolean, nearBottom: boolean) => void;
}

export const useWidgetExpandStore = create<WidgetSizeStore>((set) => ({
  isExpanded: false,
  originalWidth: WIDGET_DEFAULT_WIDTH,
  originalHeight: WIDGET_DEFAULT_HEIGHT,
  isNearRightEdge: false,
  isNearBottomEdge: false,
  initOriginalSize: (w, h) => set({ originalWidth: w, originalHeight: h }),
  setExpanded: (expanded) => set({ isExpanded: expanded }),
  setEdgeInfo: (nearRight, nearBottom) =>
    set({ isNearRightEdge: nearRight, isNearBottomEdge: nearBottom }),
}));

// ---------------------------------------------------------------------------
// Capture real Tauri window size + position on app boot
// ---------------------------------------------------------------------------
export async function captureOriginalWindowSize() {
  if (!IS_WIDGET) return;
  try {
    const { getCurrentWindow, currentMonitor } = await import('@tauri-apps/api/window');
    const win = getCurrentWindow();
    const monitor = await currentMonitor();
    const scaleFactor = monitor?.scaleFactor ?? 1;

    const physicalSize = await win.innerSize();
    const logicalSize = physicalSize.toLogical(scaleFactor);

    const physicalPos = await win.outerPosition();
    const logicalPos = physicalPos.toLogical(scaleFactor);

    const monitorLogicalPos = monitor ? monitor.position.toLogical(scaleFactor) : { x: 0, y: 0 };
    const monitorLogicalSize = monitor
      ? monitor.size.toLogical(scaleFactor)
      : { width: window.screen.width, height: window.screen.height };

    const monitorCenterX = monitorLogicalPos.x + monitorLogicalSize.width / 2;
    const monitorCenterY = monitorLogicalPos.y + monitorLogicalSize.height / 2;
    const widgetCenterX = logicalPos.x + logicalSize.width / 2;
    const widgetCenterY = logicalPos.y + logicalSize.height / 2;

    const isNearRightEdge = widgetCenterX > monitorCenterX;
    const isNearBottomEdge = widgetCenterY > monitorCenterY;

    useWidgetExpandStore.getState().initOriginalSize(logicalSize.width, logicalSize.height);
    useWidgetExpandStore.getState().setEdgeInfo(isNearRightEdge, isNearBottomEdge);
  } catch (e) {
    console.error('[useWidgetExpand] captureOriginalWindowSize failed', e);
    const isNearRightEdge = window.screenX + window.innerWidth / 2 > window.screen.width / 2;
    const isNearBottomEdge = window.screenY + window.innerHeight / 2 > window.screen.height / 2;
    useWidgetExpandStore.getState().initOriginalSize(window.innerWidth, window.innerHeight);
    useWidgetExpandStore.getState().setEdgeInfo(isNearRightEdge, isNearBottomEdge);
  }
}

// ---------------------------------------------------------------------------
// Hook
// ---------------------------------------------------------------------------
export function useWidgetExpand() {
  const restoreTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  // Tracks how far the window has been shifted from its original position
  const shiftRef = useRef({ x: 0 });
  // Tracks the original unexpanded window position to prevent race conditions during rapid expansion
  const anchorLogicalPosRef = useRef<{ x: number; y: number } | null>(null);

  const setWindowSize = useCallback(async (
    targetWidth: number,
    targetHeight: number,
    expandDir: 'right' | 'left' = 'right',
  ) => {
    if (!IS_WIDGET) return;
    if (restoreTimerRef.current) {
      clearTimeout(restoreTimerRef.current);
      restoreTimerRef.current = null;
    }

    try {
      const { getCurrentWindow, LogicalSize, LogicalPosition } =
        await import('@tauri-apps/api/window');
      const win = getCurrentWindow();
      const scaleFactor = await win.scaleFactor();

      if (expandDir === 'left') {
        const { originalWidth } = useWidgetExpandStore.getState();
        const totalShift = targetWidth - originalWidth;
        const additionalShift = totalShift - shiftRef.current.x;
        if (additionalShift === 0) {
          await win.setSize(new LogicalSize(targetWidth, targetHeight));
          return;
        }
        if (shiftRef.current.x === 0) {
          const physicalPos = await win.outerPosition();
          anchorLogicalPosRef.current = physicalPos.toLogical(scaleFactor);
        }
        if (!anchorLogicalPosRef.current) return;
        const nextPos = new LogicalPosition(
          anchorLogicalPosRef.current.x - totalShift,
          anchorLogicalPosRef.current.y,
        );
        const nextSize = new LogicalSize(targetWidth, targetHeight);
        shiftRef.current.x = totalShift;
        if (additionalShift > 0) {
          await win.setPosition(nextPos);
          await win.setSize(nextSize);
        } else {
          await win.setSize(nextSize);
          await win.setPosition(nextPos);
        }
        return;
      }

      await win.setSize(new LogicalSize(targetWidth, targetHeight));
      if (shiftRef.current.x > 0) {
        const physicalPos = await win.outerPosition();
        const logicalPos = physicalPos.toLogical(scaleFactor);
        const restoreShift = shiftRef.current.x;
        shiftRef.current.x = 0;
        anchorLogicalPosRef.current = null;
        await win.setPosition(new LogicalPosition(logicalPos.x + restoreShift, logicalPos.y));
      }
    } catch (e) {
      console.error('[useWidgetExpand] setWindowSize failed', e);
    }
  }, []);

  /**
   * Expand the window for context-menu / popover interactions.
   * Called on mouseenter over a task item so that by the time the user
   * right-clicks, the window has already grown and the menu won't be clipped.
   */
  const expandForDropdown = useCallback(async () => {
    if (!IS_WIDGET) return;
    const { originalWidth, originalHeight, isNearRightEdge } =
      useWidgetExpandStore.getState();
    useWidgetExpandStore.getState().setExpanded(true);
    const dir = isNearRightEdge ? 'left' : 'right';
    
    // Only expand vertically to avoid the horizontal "jump" artifact on Windows.
    // The AddTaskBar dropdowns/date picker fit within the 300px width but need vertical space.
    await setWindowSize(
      originalWidth, // No horizontal expansion needed anymore (context menu uses OS popup)
      Math.max(originalHeight, 500),
      dir,
    );
  }, [setWindowSize]);

  /**
   * Expand the window for the TaskDetailPanel.
   * Returns a Promise so callers can await completion before mounting the panel.
   */
  const expandForDialog = useCallback(async () => {
    if (!IS_WIDGET) return;
    const { originalWidth, originalHeight, isNearRightEdge } =
      useWidgetExpandStore.getState();
    useWidgetExpandStore.getState().setExpanded(true);
    const expandedHeight = Math.max(originalHeight, 680);
    const dir = isNearRightEdge ? 'left' : 'right';
    await setWindowSize(originalWidth + WIDGET_DIALOG_EXTRA_WIDTH, expandedHeight, dir);
  }, [setWindowSize]);

  /**
   * Restore the window to its original size.
   * Delayed by WIDGET_RESTORE_DELAY_MS so closing animations complete first.
   */
  const restoreSize = useCallback(() => {
    if (restoreTimerRef.current) {
      clearTimeout(restoreTimerRef.current);
    }
    restoreTimerRef.current = setTimeout(async () => {
      // If the user has a task selected, the TaskDetailPanel is open.
      // Do not restore the window size, let the panel stay expanded!
      const { useTasksStore } = await import('@notoplus/tasks');
      if (useTasksStore.getState().selectedTaskId) {
        restoreTimerRef.current = null;
        return;
      }

      const { originalWidth, originalHeight } = useWidgetExpandStore.getState();
      useWidgetExpandStore.getState().setExpanded(false);
      // Pass 'right' to undo any leftward position shift.
      await setWindowSize(originalWidth, originalHeight, 'right');
      shiftRef.current.x = 0;
      restoreTimerRef.current = null;
    }, WIDGET_RESTORE_DELAY_MS);
  }, [setWindowSize]);

  return { expandForDropdown, expandForDialog, restoreSize, isWidget: IS_WIDGET };
}

// ---------------------------------------------------------------------------
// useInitWidgetSize — call once from TaskWidgetApp
// ---------------------------------------------------------------------------
export function useInitWidgetSize() {
  useEffect(() => {
    captureOriginalWindowSize();

    // Keep originalWidth / originalHeight in sync with manual user resizes
    // (only when the window is at its resting / un-expanded size).
    const handleResize = () => {
      const { isExpanded, initOriginalSize } = useWidgetExpandStore.getState();
      if (!isExpanded) {
        initOriginalSize(window.innerWidth, window.innerHeight);
      }
    };
    window.addEventListener('resize', handleResize);

    // Re-detect edge position when the user drags the widget to a new location.
    let unlistenMove: (() => void) | null = null;
    if (IS_WIDGET) {
      import('@tauri-apps/api/window').then(({ getCurrentWindow }) => {
        getCurrentWindow()
          .onMoved(() => {
            const { isExpanded } = useWidgetExpandStore.getState();
            if (isExpanded) return; // Ignore programmatic moves and moves while open

            const newNearRight = window.screenX + window.innerWidth / 2 > window.screen.width / 2;
            const newNearBottom = window.screenY + window.innerHeight / 2 > window.screen.height / 2;
            
            // Only update edge info, don't overwrite original size during drag to prevent jitter
            useWidgetExpandStore.getState().setEdgeInfo(newNearRight, newNearBottom);
          })
          .then((fn) => {
            unlistenMove = fn;
          });
      });
    }

    return () => {
      window.removeEventListener('resize', handleResize);
      unlistenMove?.();
    };
  }, []);
}
