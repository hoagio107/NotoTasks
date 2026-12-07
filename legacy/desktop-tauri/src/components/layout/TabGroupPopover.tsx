import { IconCirclePlus, IconX, IconExternalLink, IconTrash } from '@tabler/icons-react';




import React, { useState, useEffect, useRef } from 'react';
import { useNotesStore } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';

import { Flex } from '../ui/Flex';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';
import { Popover, PopoverContent } from '../ui/popover';
import { Input } from '../ui/input';
import { ColorPicker } from '../ui/color-picker';



interface TabGroupPopoverProps {
  children: React.ReactNode;
  group: { id: string; name: string; color: string; isCollapsed?: boolean };
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
}

const COLORS = [
  'bg-neutral-500', 'bg-red-500', 'bg-orange-500', 'bg-yellow-500', 
  'bg-green-500', 'bg-cyan-500', 'bg-purple-500', 'bg-pink-500'
];

export function TabGroupPopover({ children, group, defaultOpen = false, onOpenChange }: TabGroupPopoverProps) {
  const { updateGroup, deleteGroup, closeGroup, destroyGroup, switchTab } = useNotesStore(
    useShallow(s => ({
      updateGroup: s.updateGroup,
      deleteGroup: s.deleteGroup,
      closeGroup: s.closeGroup,
      destroyGroup: s.destroyGroup,
      switchTab: s.switchTab,
    }))
  );
  const [name, setName] = useState(group.name);
  const [isOpen, setIsOpen] = useState(defaultOpen || false);
  const inputRef = useRef<HTMLInputElement>(null);
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);

  useEffect(() => {
    setName(group.name);
  }, [group.name]);

  useEffect(() => {
    if (defaultOpen) {
      setIsOpen(true);
    }
  }, [defaultOpen]);

  useEffect(() => {
    if (isOpen) {
      // Focus input when popover opens
      requestAnimationFrame(() => {
        inputRef.current?.focus();
      });
    }
  }, [isOpen]);

  const handleNameChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setName(e.target.value);
    updateGroup(group.id, { name: e.target.value });
  };

  const handleColorSelect = (color: string) => {
    updateGroup(group.id, { color });
  };

  const handleUngroup = () => {
    deleteGroup(group.id);
    setIsOpen(false);
    onOpenChange?.(false);
  };

  const handleCloseGroup = () => {
    closeGroup(group.id);
    setIsOpen(false);
    onOpenChange?.(false);
  };

  const handleDestroyGroup = () => {
    destroyGroup(group.id);
    setIsOpen(false);
    onOpenChange?.(false);
  };

  const handleNewTabInGroup = () => {
    const newTabId = crypto.randomUUID();
    const { tabs, syncGroupsToDb } = useNotesStore.getState();
    const newTab = { id: newTabId, type: 'all-docs' as const, isPinned: false, groupId: group.id };
    useNotesStore.setState({ tabs: [...tabs, newTab] });
    syncGroupsToDb();
    switchTab(newTabId);
    setIsOpen(false);
    onOpenChange?.(false);
  };

  const handleOpenChange = (open: boolean) => {
    setIsOpen(open);
    onOpenChange?.(open);
  };

  return (
    <Popover open={isOpen} onOpenChange={handleOpenChange}>
      <Box 
        ref={setAnchor}
        className="flex h-full items-end"
        onContextMenu={(e) => { 
          e.preventDefault(); 
          setIsOpen(true); 
        }}
      >
        {children}
      </Box>
      <PopoverContent 
        anchor={anchor}
        align="start" 
        sideOffset={8} 
        className="w-64 p-1"
      >
        <Box className="flex flex-col">
          {/* Group Name Input & Colors */}
          <Box className="px-1.5 pt-1.5 pb-2.5 flex flex-col gap-3">
          <Box className="w-full">
            <Input 
              ref={inputRef}
              value={name}
              onChange={handleNameChange}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  handleOpenChange(false);
                }
              }}
              placeholder="Name this group"
              className="w-full h-9 border-border rounded-md"
            />
          </Box>
          
          {/* Colors */}
          <Flex gap="xs" className="flex-wrap">
            {COLORS.map(c => {
              const isSelected = group.color === c;
              return (
                <Box 
                  key={c}
                  onClick={() => handleColorSelect(c)}
                  className={`w-5 h-5 rounded-full cursor-pointer hover:opacity-80 transition-opacity flex items-center justify-center ${c} active:scale-95`}
                >
                  {isSelected && (
                    <Box className="w-2 h-2 rounded-full bg-background opacity-90" />
                  )}
                </Box>
              );
            })}
            
            {/* Custom Color Picker */}
            <ColorPicker
              value={group.color.startsWith('#') ? group.color : '#888888'}
              onChange={handleColorSelect}
              trigger={
                <Box className="w-5 h-5 rounded-full cursor-pointer hover:opacity-80 transition-opacity flex items-center justify-center overflow-hidden border border-border relative active:scale-95">
                  <div
                    className="w-full h-full rounded-full flex items-center justify-center"
                    style={{
                      background: group.color.startsWith('#')
                        ? group.color
                        : 'conic-gradient(from 90deg, red, yellow, lime, aqua, blue, magenta, red)'
                    }}
                  >
                    {group.color.startsWith('#') && (
                      <Box className="w-2 h-2 rounded-full bg-background opacity-90" />
                    )}
                  </div>
                </Box>
              }
            />
          </Flex>
          </Box>

          {/* Actions Buttons */}
          <Box className="-mx-1 my-1 h-px bg-border" />
          <Flex direction="col" gap="none">
            <Box 
              className="relative flex cursor-pointer select-none items-center gap-2 rounded-sm px-2 py-1.5 text-sm text-foreground outline-hidden hover:bg-accent hover:text-accent-foreground transition-colors active:scale-95"
              onClick={handleNewTabInGroup}
            >
              <IconCirclePlus className="size-4 shrink-0" />
              <Text as="span">New tab in group</Text>
            </Box>
            <Box 
              className="relative flex cursor-pointer select-none items-center gap-2 rounded-sm px-2 py-1.5 text-sm text-foreground outline-hidden hover:bg-accent hover:text-accent-foreground transition-colors active:scale-95"
              onClick={handleCloseGroup}
            >
              <IconX className="size-4 shrink-0" />
              <Text as="span">Close group</Text>
            </Box>
          </Flex>

          <Box className="-mx-1 my-1 h-px bg-border" />
          <Flex direction="col" gap="none">
            <Box 
              className="relative flex cursor-pointer select-none items-center gap-2 rounded-sm px-2 py-1.5 text-sm text-foreground outline-hidden hover:bg-accent hover:text-accent-foreground transition-colors active:scale-95"
              onClick={handleUngroup}
            >
              <IconExternalLink className="size-4 shrink-0" />
              <Text as="span">Ungroup</Text>
            </Box>
            <Box 
              className="relative flex cursor-pointer select-none items-center gap-2 rounded-sm px-2 py-1.5 text-sm text-foreground outline-hidden hover:bg-destructive/10 hover:text-destructive transition-colors active:scale-95"
              onClick={handleDestroyGroup}
            >
              <IconTrash className="size-4 shrink-0 transition-colors" />
              <Text as="span">Delete group & close tabs</Text>
            </Box>
          </Flex>
        </Box>
      </PopoverContent>
    </Popover>
  );
}
