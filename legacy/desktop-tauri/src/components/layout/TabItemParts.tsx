import type React from 'react';
import {
  IconCircleX,
  IconFolderMinus,
  IconFolderPlus,
  IconPin,
  IconPinnedOff,
  IconPlus,
  IconSquareX,
  IconX,
} from '@tabler/icons-react';
import { TAB_ENTER_ANIMATION_MS, TAB_GROUP_ANIMATION_MS } from '@/constants/timeout';
import type { AppTab, TabGroup } from '@/stores/useNotesStore';
import { Box } from '@/components/ui/Box';
import {
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
} from '@/components/ui/context-menu';
import { Flex } from '@/components/ui/Flex';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Text } from '@/components/ui/Text';
import { getFlareTextColor, getGroupColorClasses } from './tabBarUtils';

export function ActiveTabDecorations({ group }: { group: TabGroup | null | undefined }) {
  const isHexColor = Boolean(group?.color.startsWith('#'));
  const borderCls = group && !isHexColor ? getGroupColorClasses(group.color).border : '';
  const flareColor = getFlareTextColor(group?.color);
  const hexColorStyle = isHexColor && group ? { color: group.color } : undefined;

  return (
    <>
      {group && (
        <Box
          className={`tab-outline ${borderCls}`}
          style={isHexColor ? { borderColor: group.color } : undefined}
        />
      )}
      <Box className={`tab-flare-left ${flareColor}`} style={hexColorStyle} />
      <Box className={`tab-flare-right ${flareColor}`} style={hexColorStyle} />
    </>
  );
}

export function TabCloseOrPinButton({
  tab,
  closeTab,
  unpinTab,
}: {
  tab: AppTab;
  closeTab: (tabId: string) => void;
  unpinTab: (tabId: string) => void;
}) {
  const hoverCls = tab.isPinned
    ? 'hover:bg-muted text-muted-foreground'
    : 'hover:bg-destructive hover:text-destructive-foreground text-muted-foreground';

  return (
    <Flex
      align="center"
      justify="center"
      className={`ml-1 shrink-0 h-6 w-6 rounded-md opacity-0 group-hover:opacity-100 transition-all ${hoverCls} active:scale-95`}
      onPointerDown={(e) => e.stopPropagation()}
      onClick={(e) => {
        e.stopPropagation();
        if (!tab.isPinned) closeTab(tab.id);
      }}
    >
      {tab.isPinned ? (
        <Popover>
          <PopoverTrigger asChild>
            <Box className="data-open:bg-accent data-popup-open:bg-accent w-full h-full flex items-center justify-center">
              <IconPin size="14" />
            </Box>
          </PopoverTrigger>
          <PopoverContent className="w-32" sideOffset={5} side="bottom">
            <Flex
              align="center"
              className="p-2 text-sm rounded-sm cursor-pointer hover:bg-accent text-foreground active:scale-95"
              onClick={() => unpinTab(tab.id)}
            >
              <IconPinnedOff size="14" className="mr-2" />
              Unpin tab
            </Flex>
          </PopoverContent>
        </Popover>
      ) : (
        <IconX size="14" />
      )}
    </Flex>
  );
}

export interface TabContextMenuActionsProps {
  tab: AppTab;
  groups: TabGroup[];
  closeTab: (tabId: string) => void;
  closeOtherTabs: (keepTabId: string) => void;
  closeAllTabs: () => void;
  pinTab: (tabId: string) => void;
  unpinTab: (tabId: string) => void;
  createGroup: (name: string, color: string) => string;
  addTabToGroup: (tabId: string, groupId: string) => void;
  removeTabFromGroup: (tabId: string) => void;
  setNewGroupId: React.Dispatch<React.SetStateAction<string | null>>;
}

export function TabContextMenuContent({
  tab,
  groups,
  closeTab,
  closeOtherTabs,
  closeAllTabs,
  pinTab,
  unpinTab,
  createGroup,
  addTabToGroup,
  removeTabFromGroup,
  setNewGroupId,
}: TabContextMenuActionsProps) {
  const handleCreateGroup = () => {
    setTimeout(() => {
      const createdId = createGroup('New Group', 'bg-neutral-500');
      addTabToGroup(tab.id, createdId);
      setTimeout(() => setNewGroupId(createdId), TAB_ENTER_ANIMATION_MS);
    }, TAB_GROUP_ANIMATION_MS);
  };

  return (
    <ContextMenuContent className="w-56">
      <ContextMenuItem onClick={() => closeTab(tab.id)}>
        <IconX />
        <Text as="span">Close tab</Text>
      </ContextMenuItem>
      <ContextMenuItem onClick={() => closeOtherTabs(tab.id)}>
        <IconCircleX />
        <Text as="span">Close other tabs</Text>
      </ContextMenuItem>
      <ContextMenuItem onClick={() => closeAllTabs()}>
        <IconSquareX />
        <Text as="span">Close all tabs</Text>
      </ContextMenuItem>
      <ContextMenuSeparator />

      <ContextMenuSub>
        <ContextMenuSubTrigger>
          <IconFolderPlus />
          <Text as="span">Add to group</Text>
        </ContextMenuSubTrigger>
        <ContextMenuSubContent className="w-48">
          <ContextMenuItem onClick={handleCreateGroup}>
            <IconPlus />
            <Text as="span">New Group</Text>
          </ContextMenuItem>
          {groups.length > 0 && <ContextMenuSeparator />}
          {groups.map((g) => (
            <ContextMenuItem key={g.id} onClick={() => addTabToGroup(tab.id, g.id)}>
              <Box className={`w-3 h-3 rounded-full shrink-0 ${g.color}`} />
              <Text as="span" className="truncate">
                {g.name}
              </Text>
            </ContextMenuItem>
          ))}
        </ContextMenuSubContent>
      </ContextMenuSub>

      {tab.groupId && (
        <ContextMenuItem onClick={() => removeTabFromGroup(tab.id)}>
          <IconFolderMinus />
          <Text as="span">Remove from group</Text>
        </ContextMenuItem>
      )}
      <ContextMenuSeparator />
      <ContextMenuItem onClick={() => (tab.isPinned ? unpinTab(tab.id) : pinTab(tab.id))}>
        {tab.isPinned ? <IconPinnedOff /> : <IconPin />}
        <Text as="span">{tab.isPinned ? 'Unpin tab' : 'Pin tab'}</Text>
      </ContextMenuItem>
    </ContextMenuContent>
  );
}
