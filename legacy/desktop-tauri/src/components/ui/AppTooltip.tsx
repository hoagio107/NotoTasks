import React, { useState, useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Slot } from '@radix-ui/react-slot';
import { Box } from './Box';
import { TOOLTIP_DELAY_MS } from '@/constants/timeout';

export interface AppTooltipProps {
  content: React.ReactNode;
  children: React.ReactNode;
  side?: 'top' | 'right' | 'bottom' | 'left';
  align?: 'start' | 'center' | 'end';
  checkTruncation?: boolean;
}

export function AppTooltip({ content, children, checkTruncation = false }: AppTooltipProps) {
  const [visible, setVisible] = useState(false);
  const [shouldShow, setShouldShow] = useState(!checkTruncation);
  const posRef = useRef({ x: 0, y: 0 });
  const tooltipElRef = useRef<HTMLDivElement>(null);
  const timerRef = useRef<NodeJS.Timeout | null>(null);
  const triggerRef = useRef<HTMLElement>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current) clearTimeout(timerRef.current);
    };
  }, []);

  if (!content) return <>{children}</>;

  const computeClampedPosition = (x: number, y: number) => {
    const left = typeof window !== 'undefined' ? Math.min(x + 12, window.innerWidth - 260) : x + 12;
    const top = typeof window !== 'undefined' ? Math.min(y + 18, window.innerHeight - 48) : y + 18;
    return {
      left: Math.max(8, left),
      top: Math.max(8, top),
    };
  };

  const initialPos = computeClampedPosition(posRef.current.x, posRef.current.y);

  return (
    <>
      <Slot
        ref={triggerRef}
        onMouseEnter={(e: React.MouseEvent) => {
          let isTrunc = false;
          if (checkTruncation && triggerRef.current) {
            const el = triggerRef.current;
            isTrunc = el.scrollWidth > el.clientWidth;
            if (!isTrunc && el.children.length > 0) {
              const child = el.children[0] as HTMLElement;
              if (child.scrollWidth > child.clientWidth) {
                isTrunc = true;
              }
            }
          }

          if (checkTruncation && !isTrunc) {
            setShouldShow(false);
            return;
          }

          setShouldShow(true);
          posRef.current = { x: e.clientX, y: e.clientY };
          if (timerRef.current) clearTimeout(timerRef.current);
          timerRef.current = setTimeout(() => {
            setVisible(true);
          }, TOOLTIP_DELAY_MS);
        }}
        onMouseMove={(e: React.MouseEvent) => {
          posRef.current = { x: e.clientX, y: e.clientY };
          if (tooltipElRef.current) {
            const next = computeClampedPosition(e.clientX, e.clientY);
            tooltipElRef.current.style.left = `${next.left}px`;
            tooltipElRef.current.style.top = `${next.top}px`;
          }
        }}
        onMouseLeave={() => {
          if (timerRef.current) clearTimeout(timerRef.current);
          setVisible(false);
        }}
        onMouseDown={() => {
          if (timerRef.current) clearTimeout(timerRef.current);
          setVisible(false);
        }}
      >
        {children}
      </Slot>
      {visible && shouldShow && typeof document !== 'undefined' && createPortal(
        <Box
          ref={tooltipElRef}
          data-slot="app-tooltip"
          className="fixed z-[9999] pointer-events-none select-none bg-tooltip text-tooltip-foreground border border-tooltip-border px-2.5 py-1.5 rounded-md text-xs font-medium leading-snug shadow-xl max-w-xs break-words opacity-100 animate-in fade-in-0 zoom-in-95 duration-100"
          style={{
            left: initialPos.left,
            top: initialPos.top,
          }}
        >
          {content}
        </Box>,
        document.body
      )}
    </>
  );
}
