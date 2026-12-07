/**
 * AppViewPanel.tsx
 *
 * A consistent wrapper for each route view in App.tsx.
 * Provides the rounded panel look, sidebar toggle hover edge, and optional
 * right-side hover edge for the editor route.
 *
 * Extracted from App.tsx to remove the 6x copy-paste pattern.
 */

import React from 'react';
import { IconChevronLeft, IconChevronRight } from '@tabler/icons-react';
import { Box } from '../ui/Box';
import { Flex } from '../ui/Flex';

interface AppViewPanelProps {
  children: React.ReactNode;
  /** Whether the left sidebar is currently open (controls icon direction). */
  isLeftSidebarOpen: boolean;
  /** Callback for clicking the left hover edge. */
  onToggleSidebar: () => void;
  /** If true, renders a right hover edge (used on Editor route). */
  showRightEdge?: boolean;
  /** Whether the right sidebar is currently open (controls icon direction). */
  isRightSidebarOpen?: boolean;
  /** Callback for clicking the right hover edge. */
  onToggleRightSidebar?: () => void;
}

export function AppViewPanel({
  children,
  isLeftSidebarOpen,
  onToggleSidebar,
  showRightEdge,
  isRightSidebarOpen,
  onToggleRightSidebar,
}: AppViewPanelProps) {
  return (
    <Box className="flex-1 min-h-0 flex flex-col z-10 relative group/view mr-2 mb-2">
      <Box className="flex-1 min-h-0 bg-background rounded-xl overflow-hidden border shadow-sm flex flex-col relative">
        {children}
      </Box>

      {/* Left hover edge — toggle sidebar */}
      <Box
        className="absolute left-0 top-0 bottom-0 w-4 hover:w-6 z-20 flex items-center justify-start opacity-0 hover:opacity-100 transition-all cursor-pointer active:scale-95"
        onClick={onToggleSidebar}
      >
        <Flex align="center" justify="center" className="h-6 w-6 rounded-full shadow-md -ml-3 bg-background border border-border text-muted-foreground hover:text-foreground">
          {isLeftSidebarOpen ? <IconChevronLeft size="14" /> : <IconChevronRight size="14" />}
        </Flex>
      </Box>

      {/* Right hover edge — toggle right sidebar (editor only) */}
      {showRightEdge && (
        <Box
          className="absolute right-0 top-0 bottom-0 w-4 hover:w-6 z-20 flex items-center justify-end opacity-0 hover:opacity-100 transition-all cursor-pointer active:scale-95"
          onClick={onToggleRightSidebar}
        >
          <Flex align="center" justify="center" className="h-6 w-6 rounded-full shadow-md -mr-3 bg-background border border-border text-muted-foreground hover:text-foreground">
            {isRightSidebarOpen ? <IconChevronRight size="14" /> : <IconChevronLeft size="14" />}
          </Flex>
        </Box>
      )}
    </Box>
  );
}
