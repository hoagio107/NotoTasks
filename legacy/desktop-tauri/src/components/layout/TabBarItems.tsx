import type React from 'react';
import { IconFileText, IconHome } from '@tabler/icons-react';
import { SortableContext, horizontalListSortingStrategy, useSortable } from '@dnd-kit/sortable';
import { AnimatePresence } from 'framer-motion';
import type { AppTab, TabGroup } from '@/stores/useNotesStore';
import { Box } from '@/components/ui/Box';
import { ContextMenu, ContextMenuTrigger } from '@/components/ui/context-menu';
import { DndTransformWrapper } from '@/components/ui/dnd-transform-wrapper';
import { Flex } from '@/components/ui/Flex';
import { MotionDndWrapper } from '@/components/ui/motion-dnd-wrapper';
import { Text } from '@/components/ui/Text';
import { TabGroupPopover } from './TabGroupPopover';
import {
  ActiveTabDecorations,
  TabCloseOrPinButton,
  TabContextMenuContent,
  type TabContextMenuActionsProps,
} from './TabItemParts';
import type { GroupedTabsEntry } from './tabBarUtils';

export interface SortableGroupItemProps {
  group: TabGroup;
  groupData: GroupedTabsEntry;
  tabs: AppTab[];
  newGroupId: string | null;
  setNewGroupId: React.Dispatch<React.SetStateAction<string | null>>;
  hasActiveTab: boolean;
  switchTab: (tabId: string) => void | Promise<void>;
  openNewHomeTab: () => void;
  toggleGroupCollapse: (groupId: string) => void;
  children: React.ReactNode;
}

export function SortableGroupItem({
  group,
  groupData,
  tabs,
  newGroupId,
  setNewGroupId,
  hasActiveTab,
  switchTab,
  openNewHomeTab,
  toggleGroupCollapse,
  children,
}: SortableGroupItemProps) {
  const { attributes, listeners, setNodeRef, transform, transition } = useSortable({
    id: `group-${group.id}`,
    data: { type: 'group' },
  });
  const isHexColor = group.color.startsWith('#');
  const bgStyle = isHexColor ? { backgroundColor: group.color } : undefined;
  const bgClass = isHexColor ? '' : group.color;

  const handleGroupClick = () => {
    if (newGroupId) return;
    if (hasActiveTab && !group.isCollapsed) {
      const nextTab = tabs.find((t) => t.groupId !== group.id);
      if (nextTab) void switchTab(nextTab.id);
      else openNewHomeTab();
    }
    toggleGroupCollapse(group.id);
  };

  return (
    <DndTransformWrapper
      ref={setNodeRef}
      transform={transform}
      transition={transition}
      className="flex items-end relative group-container mr-1 h-full pb-0 z-20"
    >
      <TabGroupPopover
        group={group}
        defaultOpen={newGroupId === group.id}
        onOpenChange={(isOpen) => {
          if (!isOpen && newGroupId === group.id) setNewGroupId(null);
        }}
      >
        <Flex
          {...attributes}
          {...listeners}
          align="center"
          justify="center"
          className={`cursor-pointer h-6 px-2 mx-1 mt-auto mb-1.5 rounded-md ${bgClass} text-white hover:opacity-90 transition-opacity active:scale-95`}
          style={bgStyle}
          onClick={handleGroupClick}
        >
          <Text size="xs" weight="medium" className="whitespace-nowrap truncate max-w-32">
            {group.name}
          </Text>
        </Flex>
      </TabGroupPopover>

      {!group.isCollapsed && <Box className={`tab-group-line ${bgClass}`} style={bgStyle} />}

      <SortableContext items={groupData.tabs.map((t) => t.id)} strategy={horizontalListSortingStrategy}>
        <AnimatePresence initial={false}>{!group.isCollapsed && children}</AnimatePresence>
      </SortableContext>
    </DndTransformWrapper>
  );
}

export interface SortableTabItemProps extends TabContextMenuActionsProps {
  idx: number;
  group: TabGroup | null | undefined;
  groupData: GroupedTabsEntry;
  activeTabId: string;
  tabTitle: string;
  switchTab: (tabId: string) => void | Promise<void>;
}

export function SortableTabItem(props: SortableTabItemProps) {
  const { tab, idx, group, groupData, activeTabId, tabTitle, switchTab, closeTab, unpinTab } = props;
  const { attributes, listeners, setNodeRef, transform, transition } = useSortable({
    id: tab.id,
    data: { type: 'tab', tab },
  });
  const isActive = activeTabId === tab.id;
  const shouldShowSeparator = idx > 0 && !isActive && activeTabId !== groupData.tabs[idx - 1].id;
  const tabClass = isActive
    ? 'bg-sidebar text-sidebar-foreground z-10'
    : 'bg-transparent text-muted-foreground hover:bg-muted/50';

  return (
    <MotionDndWrapper
      ref={setNodeRef}
      dndTransform={transform}
      dndTransition={transition}
      {...attributes}
      {...listeners}
      initial={{ width: 0, opacity: 0, overflow: 'hidden' }}
      animate={{ width: 'auto', opacity: 1, overflow: 'visible' }}
      exit={{ width: 0, opacity: 0, overflow: 'hidden' }}
      framerTransition={{ duration: 0.15, ease: 'easeOut' }}
      className="flex h-full items-end"
    >
      <ContextMenu>
        <ContextMenuTrigger
          render={
            <Flex
              align="center"
              className={`group h-9 max-w-xs min-w-32 pl-3 pr-1.5 rounded-t-md text-sm cursor-pointer relative transition-colors duration-150 ${tabClass}`}
              onClick={() => void switchTab(tab.id)}
              onAuxClick={(e) => {
                if (e.button === 1) closeTab(tab.id);
              }}
            >
              {shouldShowSeparator && (
                <Box className="absolute -left-0.5 bottom-2 w-px h-4 bg-muted z-20 pointer-events-none" />
              )}
              {isActive && <ActiveTabDecorations group={group} />}
              <Flex
                align="center"
                className={`shrink-0 mr-2 ${isActive ? 'text-foreground opacity-100' : 'opacity-70'}`}
              >
                {tab.type === 'all-docs' ? <IconHome size="14" /> : <IconFileText size="14" />}
              </Flex>
              <Text size="sm" weight="semibold" className="truncate flex-1">
                {tabTitle}
              </Text>
              <TabCloseOrPinButton tab={tab} closeTab={closeTab} unpinTab={unpinTab} />
            </Flex>
          }
        />
        <TabContextMenuContent {...props} />
      </ContextMenu>
    </MotionDndWrapper>
  );
}
