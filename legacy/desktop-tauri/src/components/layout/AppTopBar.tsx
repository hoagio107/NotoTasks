import { IconSearch, IconSun, IconMoon, IconHome, IconChevronRight, IconFolder } from '@tabler/icons-react';
import React, { useState, useRef, useEffect } from 'react';

import { Button } from '../ui/button';
import { Input } from '../ui/input';
import { AppTooltip } from '../ui/AppTooltip';
import { useNotesStore } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';
import { useCommandPaletteStore } from '@/stores/useCommandPaletteStore';
import { AppNotificationsMenu } from '../notifications/AppNotificationsMenu';
import { Flex } from '../ui/Flex';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';
// unused import removed

export function AppTopBar() {
  const { isDarkMode, toggleDarkMode, isLeftSidebarOpen, isRightSidebarOpen } = useNotesStore(
    useShallow(s => ({
      isDarkMode: s.isDarkMode,
      toggleDarkMode: s.toggleDarkMode,
      isLeftSidebarOpen: s.isLeftSidebarOpen,
      isRightSidebarOpen: s.isRightSidebarOpen,
    }))
  );
  const activeNote = useNotesStore(s => s.activeNote());
  const openPalette = useCommandPaletteStore((s) => s.open);

  const [isSearchActive, setIsSearchActive] = useState(false);
  const searchInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (isSearchActive && searchInputRef.current) {
      searchInputRef.current.focus();
    }
  }, [isSearchActive]);

  const parts = activeNote?.notebookId ? activeNote.notebookId.split('/').filter(Boolean) : [];

  return (
    <Flex as="header" className="pr-4 py-2 shrink-0 bg-muted h-16" align="center" justify="between">
      {/* Left */}
      <Flex className="flex-1 gap-2" align="center" justify="start">
        <Flex id="topbar-left" className="gap-4" align="center" />
      </Flex>
      
      {/* Center: Command Palette trigger */}
      <Flex 
        className="w-1/2 max-w-xl relative h-9 transition-transform duration-300 ease-in-out" 
        align="center" 
        justify="center"
        style={{ transform: `translateX(${(isLeftSidebarOpen ? 4 : 8) - (isRightSidebarOpen ? 148 : 0)}px)` }}
      >
        {/* Center Breadcrumbs (Always has border like a search bar) */}
        <Flex 
          className={`absolute inset-0 transition-opacity duration-300 pointer-events-none rounded-md border border-border bg-background pl-3 pr-10 ${isSearchActive ? 'opacity-0' : 'opacity-100'}`} 
          align="center" 
          justify="center"
        >
          {parts.length > 0 ? (
            <Flex className="text-sm text-muted-foreground" align="center" gap="xs">
              <IconHome size="14" className="opacity-70 shrink-0" />
              {parts.map((part) => (
                <React.Fragment key={part}>
                  <IconChevronRight size="14" className="opacity-50 shrink-0" />
                  <Flex align="center" gap="xs" className="shrink-0">
                    <IconFolder size="14" className="opacity-70 shrink-0" />
                    <Text className="opacity-70 truncate max-w-32">{part}</Text>
                  </Flex>
                </React.Fragment>
              ))}
            </Flex>
          ) : (
            <Text size="sm" className="text-muted-foreground opacity-70">
              All Notes
            </Text>
          )}
        </Flex>

        {/* Expanding Search Bar */}
        <Box
          className={`absolute right-0 h-full flex items-center transition-all duration-300 ease-in-out rounded-md border ${
            isSearchActive
              ? 'w-full bg-background border-border px-3 shadow-sm'
              : 'w-9 bg-transparent border-transparent hover:bg-muted justify-center cursor-pointer'
          }`}
          onClick={() => {
            if (!isSearchActive) setIsSearchActive(true);
          }}
        >
          {isSearchActive ? (
            <IconSearch strokeWidth={1.5} className="h-4 w-4 shrink-0 mr-2" />
          ) : (
            <AppTooltip content="Search (Ctrl + K)" side="bottom">
              <Box className="w-full h-full flex items-center justify-center">
                <IconSearch strokeWidth={1.5} className="h-4 w-4 shrink-0" />
              </Box>
            </AppTooltip>
          )}

          <Input
            ref={searchInputRef}
            className={`flex-1 bg-transparent border-none p-0 h-full shadow-none focus-visible:ring-0 transition-all duration-300 ${
              isSearchActive ? 'opacity-100 w-full' : 'opacity-0 w-0 pointer-events-none'
            }`}
            placeholder="Search notes..."
            onBlur={(e) => {
              if (!e.target.value) setIsSearchActive(false);
            }}
            onKeyDown={(e) => {
              if (e.key === 'Enter') {
                openPalette();
                setIsSearchActive(false);
                if (searchInputRef.current) searchInputRef.current.value = '';
              }
            }}
          />
        </Box>
        <Flex id="topbar-center" className="w-full hidden" justify="center" />
      </Flex>
      
      {/* Right: Theme, Notifications */}
      <Flex className="flex-1 gap-2" align="center" justify="end">
        <Flex id="topbar-right" className="gap-4" align="center" />
        
        <Button 
          size="icon" 
          variant="ghost" 
          className="h-9 w-9 active:scale-95"
          onClick={toggleDarkMode}
        >
          {isDarkMode ? <IconSun className="h-5 w-5" /> : <IconMoon className="h-5 w-5" />}
        </Button>
        
        <AppNotificationsMenu />
      </Flex>
    </Flex>
  );
}
