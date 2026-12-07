import { useEffect, useLayoutEffect, useRef, type RefObject } from 'react';
import { useNotesStore } from '../stores/useNotesStore';

const WINDOW_REFOCUS_GUARD_MS = 320;
const MOUNT_RESTORE_WINDOW_MS = 650;

/**
 * Craft.do-grade viewport scroll & focus guardian for the Desktop Note Editor:
 * 1. Restores exact `scrollTop` per tab (`activeTabId`) immediately before paint (`useLayoutEffect`)
 *    and across async BlockNote block rendering (`ResizeObserver`).
 * 2. Prevents WebView2 / Chromium from snapping `scrollTop` back to `0` when switching away to
 *    another OS window (Alt+Tab / clicking outside) and returning while focus sits on `.bn-editor`
 *    or the document Title textarea.
 * 3. Flushes pending debounced note edits whenever the window blurs or unloads.
 */
export function useEditorScrollPreserver(
  scrollContainerRef: RefObject<HTMLDivElement | null>,
  activeTabId: string,
  activeNoteId: string | null
): void {
  const lastValidScrollTopRef = useRef<number>(0);
  const frozenScrollTopRef = useRef<number>(0);
  const isWindowBlurredRef = useRef<boolean>(false);
  const guardUntilTimestampRef = useRef<number>(0);

  // 1. Restore saved scroll position for this tab on mount / tab switch before first paint
  useLayoutEffect(() => {
    const container = scrollContainerRef.current;
    if (!container || !activeTabId || !activeNoteId) return;

    const targetScrollTop = useNotesStore.getState().getTabScrollTop(activeTabId);
    lastValidScrollTopRef.current = targetScrollTop;
    frozenScrollTopRef.current = targetScrollTop;

    if (targetScrollTop <= 0) {
      container.scrollTop = 0;
      return;
    }

    container.scrollTop = targetScrollTop;

    let isUserInteracted = false;
    const mountDeadline = performance.now() + MOUNT_RESTORE_WINDOW_MS;

    const applyTargetScroll = () => {
      if (isUserInteracted || performance.now() > mountDeadline) return;
      if (Math.abs(container.scrollTop - targetScrollTop) > 2) {
        container.scrollTop = targetScrollTop;
      }
    };

    const cancelAutoRestore = () => {
      isUserInteracted = true;
    };

    const rafId = requestAnimationFrame(applyTargetScroll);
    const innerContent = container.firstElementChild;
    let resizeObserver: ResizeObserver | null = null;

    if (innerContent && typeof ResizeObserver !== 'undefined') {
      resizeObserver = new ResizeObserver(() => {
        applyTargetScroll();
        if (Math.abs(container.scrollTop - targetScrollTop) <= 2) {
          resizeObserver?.disconnect();
        }
      });
      resizeObserver.observe(innerContent);
    }

    container.addEventListener('wheel', cancelAutoRestore, { passive: true });
    container.addEventListener('pointerdown', cancelAutoRestore, { passive: true });

    return () => {
      cancelAnimationFrame(rafId);
      resizeObserver?.disconnect();
      container.removeEventListener('wheel', cancelAutoRestore);
      container.removeEventListener('pointerdown', cancelAutoRestore);
      useNotesStore.getState().commitTabSession(activeTabId, {
        scrollTop: lastValidScrollTopRef.current,
      });
    };
  }, [scrollContainerRef, activeTabId, activeNoteId]);

  // 2. Track live user scroll & guard against OS window blur/refocus scroll-to-top jumps
  useEffect(() => {
    const container = scrollContainerRef.current;
    if (!container || !activeTabId || !activeNoteId) return;

    const isGuardActive = () =>
      isWindowBlurredRef.current || performance.now() < guardUntilTimestampRef.current;

    const releaseGuardOnExplicitScrollIntent = () => {
      if (!isWindowBlurredRef.current) {
        guardUntilTimestampRef.current = 0;
      }
    };

    const handleScroll = () => {
      // Allow explicit programmatic TOC jumps marked on container
      if (container.dataset.programmaticScroll === 'true') {
        lastValidScrollTopRef.current = container.scrollTop;
        frozenScrollTopRef.current = container.scrollTop;
        useNotesStore.getState().setTabScrollTop(activeTabId, container.scrollTop);
        return;
      }

      if (isGuardActive()) {
        const lockedTop = frozenScrollTopRef.current;
        if (Math.abs(container.scrollTop - lockedTop) > 2) {
          container.scrollTop = lockedTop;
        }
        return;
      }

      lastValidScrollTopRef.current = container.scrollTop;
      useNotesStore.getState().setTabScrollTop(activeTabId, container.scrollTop);
    };

    const handleFocusIn = () => {
      if (!isGuardActive()) return;
      const lockedTop = frozenScrollTopRef.current;
      if (Math.abs(container.scrollTop - lockedTop) > 2) {
        container.scrollTop = lockedTop;
      }
      requestAnimationFrame(() => {
        if (isGuardActive() && Math.abs(container.scrollTop - lockedTop) > 2) {
          container.scrollTop = lockedTop;
        }
      });
    };

    const handleWindowBlur = () => {
      frozenScrollTopRef.current = lastValidScrollTopRef.current;
      isWindowBlurredRef.current = true;
      useNotesStore.getState().setTabScrollTop(activeTabId, frozenScrollTopRef.current);
      void useNotesStore.getState().flushPendingNoteSaves();
    };

    const handleWindowFocus = () => {
      const lockedTop = frozenScrollTopRef.current;
      isWindowBlurredRef.current = false;
      guardUntilTimestampRef.current = performance.now() + WINDOW_REFOCUS_GUARD_MS;

      if (Math.abs(container.scrollTop - lockedTop) > 2) {
        container.scrollTop = lockedTop;
      }
      requestAnimationFrame(() => {
        if (performance.now() < guardUntilTimestampRef.current && Math.abs(container.scrollTop - lockedTop) > 2) {
          container.scrollTop = lockedTop;
        }
      });
    };

    const handleVisibilityChange = () => {
      if (document.hidden) {
        handleWindowBlur();
      } else {
        handleWindowFocus();
      }
    };

    const handleKeyDown = (e: KeyboardEvent) => {
      if (['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', ' '].includes(e.key)) {
        releaseGuardOnExplicitScrollIntent();
      }
    };

    const handleBeforeUnload = () => {
      void useNotesStore.getState().flushPendingNoteSaves();
    };

    container.addEventListener('scroll', handleScroll, { passive: true });
    container.addEventListener('focusin', handleFocusIn, true);
    container.addEventListener('wheel', releaseGuardOnExplicitScrollIntent, { passive: true });
    window.addEventListener('blur', handleWindowBlur);
    window.addEventListener('focus', handleWindowFocus);
    window.addEventListener('keydown', handleKeyDown, true);
    window.addEventListener('beforeunload', handleBeforeUnload);
    document.addEventListener('visibilitychange', handleVisibilityChange);

    return () => {
      container.removeEventListener('scroll', handleScroll);
      container.removeEventListener('focusin', handleFocusIn, true);
      container.removeEventListener('wheel', releaseGuardOnExplicitScrollIntent);
      window.removeEventListener('blur', handleWindowBlur);
      window.removeEventListener('focus', handleWindowFocus);
      window.removeEventListener('keydown', handleKeyDown, true);
      window.removeEventListener('beforeunload', handleBeforeUnload);
      document.removeEventListener('visibilitychange', handleVisibilityChange);
    };
  }, [scrollContainerRef, activeTabId, activeNoteId]);
}

