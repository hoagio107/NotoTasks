import { IconFileDescription, IconHome, IconClock, IconX, IconChevronUp, IconFolder, IconChevronsRight } from '@tabler/icons-react';




import React, { useState } from 'react';
import { useNotesStore, type AppTab } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';
import { Flex } from '../ui/Flex';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';
import { Popover, PopoverContent, PopoverTrigger } from '../ui/popover';
import { Command, CommandInput, CommandList, CommandEmpty, CommandGroup, CommandItem, CommandSeparator } from '../ui/command';
import { cn } from '@/lib/utils';

interface SearchTabsPopoverProps {
  children: React.ReactNode;
}

export function SearchTabsPopover({ children }: SearchTabsPopoverProps) {
  const { tabs, recentlyClosedTabs, switchTab, restoreTab, closeTab, index, savedGroups, openSavedGroup, groups, activeTabId } = useNotesStore(
    useShallow(s => ({
      tabs: s.tabs,
      recentlyClosedTabs: s.recentlyClosedTabs,
      switchTab: s.switchTab,
      restoreTab: s.restoreTab,
      closeTab: s.closeTab,
      index: s.index,
      savedGroups: s.savedGroups,
      openSavedGroup: s.openSavedGroup,
      groups: s.groups,
      activeTabId: s.activeTabId,
    }))
  );
  const [search, setSearch] = useState('');
  const [isOpen, setIsOpen] = useState(false);
  const [isGroupsCollapsed, setIsGroupsCollapsed] = useState(false);
  const [isOpenTabsCollapsed, setIsOpenTabsCollapsed] = useState(false);
  const [isClosedTabsCollapsed, setIsClosedTabsCollapsed] = useState(false);
  const [selectedValue, setSelectedValue] = useState("");

  const getTabTitle = (tab: AppTab) => {
    if (tab.type === 'all-docs') return 'Home';
    if (tab.type === 'tasks') return 'Tasks';
    if (tab.noteId && index) {
      const note = index.notes.find(n => n.id === tab.noteId);
      const template = index.templates?.find(n => n.id === tab.noteId);
      if (note) return note.title || 'Untitled Note';
      if (template) return template.title || 'Untitled Template';
    }
    return 'Note';
  };

  const TabBreadcrumb = ({ tab }: { tab: AppTab }) => {
    if (tab.type === 'all-docs') {
      return (
        <Flex align="center" gap="xs" className="text-muted-foreground">
          <IconHome size="12" />
          <IconChevronsRight size="12" />
          <Text size="xs">Home</Text>
        </Flex>
      );
    }
    if (tab.type === 'tasks') {
      return (
        <Flex align="center" gap="xs" className="text-muted-foreground">
          <IconHome size="12" />
          <IconChevronsRight size="12" />
          <Text size="xs">Tasks</Text>
        </Flex>
      );
    }
    if (tab.noteId && index) {
      const note = index.notes.find(n => n.id === tab.noteId);
      if (note?.notebookId) {
        const parts = note.notebookId.split('/').filter(Boolean);
        const name = parts[parts.length - 1] || 'Root';
        return (
          <Flex align="center" gap="xs" className="text-muted-foreground">
            <IconHome size="12" />
            <IconChevronsRight size="12" />
            {parts.length > 1 && (
              <>
                <IconFolder size="12" />
                <IconChevronsRight size="12" />
              </>
            )}
            <Text size="xs" className="truncate search-tab-name">{name}</Text>
          </Flex>
        );
      }
    }
    return null;
  };

  const formatTimeAgo = (ms?: number) => {
    if (!ms) return '';
    const seconds = Math.floor((Date.now() - ms) / 1000);
    if (seconds < 60) return `${seconds}s ago`;
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes}m ago`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours}h ago`;
    return `${Math.floor(hours / 24)}d ago`;
  };

  const filteredTabs = tabs.filter(tab => getTabTitle(tab).toLowerCase().includes(search.toLowerCase()));
  const filteredClosedTabs = recentlyClosedTabs.filter(tab => getTabTitle(tab).toLowerCase().includes(search.toLowerCase()));
  const filteredGroups = savedGroups.filter(g => g.name.toLowerCase().includes(search.toLowerCase()));

  return (
    <Popover open={isOpen} onOpenChange={setIsOpen}>
      {React.isValidElement(children) ? (
        <PopoverTrigger render={children} />
      ) : (
        <PopoverTrigger>{children}</PopoverTrigger>
      )}
      <PopoverContent align="start" sideOffset={8} className="w-80 overflow-hidden">
        <Command shouldFilter={false} className="w-full rounded-none" value={selectedValue} onValueChange={setSelectedValue}>
          <CommandInput 
            placeholder="Search Tabs" 
            value={search}
            onValueChange={setSearch}
          />
          <CommandList className="max-h-80" onMouseLeave={() => setSelectedValue("")}>
            {filteredGroups.length === 0 && filteredTabs.length === 0 && filteredClosedTabs.length === 0 && (
              <CommandEmpty>No tabs or groups found</CommandEmpty>
            )}

            {filteredGroups.length > 0 && (
              <>
                <CommandGroup heading={
                  <Flex align="center" justify="between">
                    <span>Group Tabs</span>
                    <Box onClick={(e) => { e.preventDefault(); e.stopPropagation(); setIsGroupsCollapsed(!isGroupsCollapsed) }} className="cursor-pointer hover:bg-muted p-0.5 rounded transition-colors active:scale-95">
                      <IconChevronUp size="12" className={`transition-transform ${isGroupsCollapsed ? 'rotate-180' : ''}`} />
                    </Box>
                  </Flex>
                }>
                  {!isGroupsCollapsed && (
                    <Flex wrap="wrap" gap="xs" className="px-2 pt-1 pb-2">
                      {filteredGroups.map(group => (
                        <Box 
                          key={group.id}
                          className={`px-2 py-0.5 rounded-md cursor-pointer ${group.color} text-white hover:opacity-90 transition-opacity active:scale-95`}
                          onClick={() => {
                            openSavedGroup(group.id);
                            const firstTab = group.tabs[0];
                            if (firstTab) switchTab(firstTab.id);
                            setIsOpen(false);
                          }}
                        >
                          <Text size="xs">{group.name}</Text>
                        </Box>
                      ))}
                    </Flex>
                  )}
                </CommandGroup>
                <CommandSeparator />
              </>
            )}

            {filteredTabs.length > 0 && (
              <CommandGroup heading={
                <Flex align="center" justify="between">
                  <span>Open Tabs</span>
                  <Box onClick={(e) => { e.preventDefault(); e.stopPropagation(); setIsOpenTabsCollapsed(!isOpenTabsCollapsed) }} className="cursor-pointer hover:bg-muted p-0.5 rounded transition-colors active:scale-95">
                    <IconChevronUp size="12" className={`transition-transform ${isOpenTabsCollapsed ? 'rotate-180' : ''}`} />
                  </Box>
                </Flex>
              }>
                {!isOpenTabsCollapsed && filteredTabs.map(tab => {
                  const group = tab.groupId ? groups.find(g => g.id === tab.groupId) : null;
                  return (
                    <CommandItem 
                      key={tab.id}
                      value={tab.id}
                      onSelect={() => {
                        switchTab(tab.id);
                        setIsOpen(false);
                      }}
                      className={cn(
                        "cursor-pointer mx-1 group/tab-item",
                        tab.id === activeTabId && "bg-accent text-accent-foreground font-medium hover:bg-neutral-200 dark:hover:bg-neutral-800 data-[selected=true]:bg-neutral-200 dark:data-[selected=true]:bg-neutral-800"
                      )}
                    >
                      <Flex align="center" justify="center" className={`w-6 h-6 rounded ${tab.id === activeTabId ? 'bg-accent' : 'bg-muted'} shrink-0`}>
                        {tab.type === 'all-docs' ? <IconHome size="14" /> : <IconFileDescription size="14" />}
                      </Flex>
                      <Box className="flex-1 min-w-0">
                        <Text size="sm" className="truncate text-foreground">{getTabTitle(tab)}</Text>
                        {group && (
                          <Flex align="center" gap="xs" className="mt-0.5">
                            <Box className={`w-1.5 h-1.5 rounded-full shrink-0 ${group.color}`} />
                            <Text size="xs" className="truncate text-muted-foreground">
                              {group.name}
                            </Text>
                          </Flex>
                        )}
                      </Box>
                      <Flex 
                        align="center" 
                        justify="center" 
                        className="ml-auto opacity-0 group-hover/tab-item:opacity-100 h-5 w-5 rounded hover:bg-muted/80 transition-all cursor-pointer shrink-0 active:scale-95"
                        onClick={(e) => {
                          e.stopPropagation();
                          closeTab(tab.id);
                        }}
                      >
                        <IconX size="12" />
                      </Flex>
                    </CommandItem>
                  )
                })}
              </CommandGroup>
            )}

            {filteredClosedTabs.length > 0 && (
              <CommandGroup heading={
                <Flex align="center" justify="between">
                  <span>Recently Closed Tabs</span>
                  <Box onClick={(e) => { e.preventDefault(); e.stopPropagation(); setIsClosedTabsCollapsed(!isClosedTabsCollapsed) }} className="cursor-pointer hover:bg-muted p-0.5 rounded transition-colors active:scale-95">
                    <IconChevronUp size="12" className={`transition-transform ${isClosedTabsCollapsed ? 'rotate-180' : ''}`} />
                  </Box>
                </Flex>
              }>
                {!isClosedTabsCollapsed && filteredClosedTabs.slice(0, 10).map(tab => (
                  <CommandItem 
                    key={tab.id}
                    value={tab.id}
                    onSelect={() => {
                      restoreTab(tab);
                      setIsOpen(false);
                    }}
                    className="cursor-pointer mx-1"
                  >
                    <Flex align="center" justify="center" className="w-6 h-6 rounded bg-muted shrink-0">
                      <IconClock size="14" className="" />
                    </Flex>
                    <Box className="flex-1 min-w-0">
                      <Text size="sm" className="truncate text-foreground">{getTabTitle(tab)}</Text>
                      <Box className="mt-0.5">
                        <TabBreadcrumb tab={tab} />
                      </Box>
                    </Box>
                    <Text size="xs" className="ml-auto text-muted-foreground shrink-0 pl-2">
                      {formatTimeAgo(tab.closedAt)}
                    </Text>
                  </CommandItem>
                ))}
              </CommandGroup>
            )}
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
