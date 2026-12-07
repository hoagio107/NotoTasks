import React from 'react';
import { IconChevronDown, IconMinus, IconPlus, IconSquare, IconX } from '@tabler/icons-react';
import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors } from '@dnd-kit/core';
import type { DragEndEvent } from '@dnd-kit/core';
import { SortableContext, horizontalListSortingStrategy } from '@dnd-kit/sortable';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { AnimatePresence } from 'framer-motion';
import { useShallow } from 'zustand/react/shallow';
import { useNotesStore } from '@/stores/useNotesStore';
import { AppImage } from '@/components/ui/AppImage';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { SearchTabsPopover } from './SearchTabsPopover';
import { SortableGroupItem, SortableTabItem } from './TabBarItems';
import { buildRootSortableIds, getTabTitle, groupConsecutiveTabs } from './tabBarUtils';

function resolveTauriWindow(): ReturnType<typeof getCurrentWindow> | null {
  if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) {
    return null;
  }
  try {
    return getCurrentWindow();
  } catch (err) {
    console.warn('[TabBar] Tauri window unavailable:', err);
    return null;
  }
}

const appWindow = resolveTauriWindow();

const WINDOW_CONTROLS = [
  { id: 'minimize', icon: IconMinus, size: 16, action: () => appWindow?.minimize(), hoverClass: 'hover:bg-accent' },
  { id: 'maximize', icon: IconSquare, size: 12, action: () => appWindow?.toggleMaximize(), hoverClass: 'hover:bg-accent' },
  {
    id: 'close',
    icon: IconX,
    size: 16,
    action: () => appWindow?.close(),
    hoverClass: 'hover:bg-destructive hover:text-destructive-foreground',
  },
];

export function TabBar() {
  const [newGroupId, setNewGroupId] = React.useState<string | null>(null);
  const {
    tabs,
    activeTabId,
    switchTab,
    closeTab,
    closeOtherTabs,
    closeAllTabs,
    openNewHomeTab,
    index,
    groups,
    pinTab,
    unpinTab,
    createGroup,
    addTabToGroup,
    removeTabFromGroup,
    toggleGroupCollapse,
  } = useNotesStore(
    useShallow((s) => ({
      tabs: s.tabs,
      activeTabId: s.activeTabId,
      switchTab: s.switchTab,
      closeTab: s.closeTab,
      closeOtherTabs: s.closeOtherTabs,
      closeAllTabs: s.closeAllTabs,
      openNewHomeTab: s.openNewHomeTab,
      index: s.index,
      groups: s.groups,
      pinTab: s.pinTab,
      unpinTab: s.unpinTab,
      createGroup: s.createGroup,
      addTabToGroup: s.addTabToGroup,
      removeTabFromGroup: s.removeTabFromGroup,
      toggleGroupCollapse: s.toggleGroupCollapse,
    })),
  );

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor),
  );

  const handleDragEnd = (event: DragEndEvent) => {
    const { active, over } = event;
    if (!over || active.id === over.id) return;

    const activeId = String(active.id);
    if (activeId.startsWith('group-')) {
      useNotesStore.getState().moveGroup(activeId.replace('group-', ''), String(over.id));
    } else {
      useNotesStore.getState().moveTab(activeId, String(over.id));
    }
  };

  const groupedTabs = React.useMemo(() => groupConsecutiveTabs(tabs), [tabs]);
  const rootItems = React.useMemo(() => buildRootSortableIds(tabs), [tabs]);

  return (
    <Box
      data-tauri-drag-region
      className="app-titlebar relative z-40 bg-neutral-200 dark:bg-neutral-800 h-10 shrink-0 flex items-end"
    >
      <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
        <SortableContext items={rootItems} strategy={horizontalListSortingStrategy}>
          <Flex data-tauri-drag-region gap="xs" className="h-full flex-1 pr-32 items-end pl-1" align="end">
            <SearchTabsPopover>
              <Flex
                align="center"
                justify="center"
                className="group h-8 w-8 mb-1 shrink-0 rounded-md hover:bg-muted cursor-pointer text-muted-foreground transition-colors relative"
              >
                <AppImage
                  src="/logo.svg"
                  alt="Logo"
                  className="w-4 h-4 opacity-100 group-hover:opacity-0 transition-opacity absolute"
                />
                <IconChevronDown size="16" className="opacity-0 group-hover:opacity-100 transition-opacity absolute" />
              </Flex>
            </SearchTabsPopover>

            {groupedTabs.map((groupData, gIdx) => {
              const rawGroup = groupData.groupId ? groups.find((g) => g.id === groupData.groupId) : null;
              const hasActiveTab = groupData.tabs.some((t) => t.id === activeTabId);
              const group = rawGroup
                ? { ...rawGroup, isCollapsed: Boolean(rawGroup.isCollapsed && !hasActiveTab) }
                : null;

              const tabNodes = groupData.tabs.map((tab, idx) => (
                <SortableTabItem
                  key={tab.id}
                  tab={tab}
                  idx={idx}
                  group={group}
                  groupData={groupData}
                  activeTabId={activeTabId}
                  tabTitle={getTabTitle(tab, index)}
                  switchTab={switchTab}
                  closeTab={closeTab}
                  closeOtherTabs={closeOtherTabs}
                  closeAllTabs={closeAllTabs}
                  pinTab={pinTab}
                  unpinTab={unpinTab}
                  groups={groups}
                  createGroup={createGroup}
                  addTabToGroup={addTabToGroup}
                  removeTabFromGroup={removeTabFromGroup}
                  setNewGroupId={setNewGroupId}
                />
              ));

              if (group) {
                return (
                  <SortableGroupItem
                    key={group.id}
                    group={group}
                    groupData={groupData}
                    tabs={tabs}
                    newGroupId={newGroupId}
                    setNewGroupId={setNewGroupId}
                    hasActiveTab={hasActiveTab}
                    switchTab={switchTab}
                    openNewHomeTab={openNewHomeTab}
                    toggleGroupCollapse={toggleGroupCollapse}
                  >
                    {tabNodes}
                  </SortableGroupItem>
                );
              }

              return (
                <AnimatePresence initial={false} key={`nogroup-${groupData.groupId || gIdx}`}>
                  {tabNodes}
                </AnimatePresence>
              );
            })}

            <Flex
              align="center"
              justify="center"
              className="h-8 w-8 mb-1 text-muted-foreground hover:bg-muted cursor-pointer transition-colors rounded-md active:scale-95"
              onClick={() => openNewHomeTab()}
            >
              <IconPlus size="16" />
            </Flex>
          </Flex>
        </SortableContext>
      </DndContext>

      <Flex className="absolute top-0 right-0 h-10 z-30" align="center">
        {WINDOW_CONTROLS.map((ctrl) => {
          const Icon = ctrl.icon;
          return (
            <Flex
              key={ctrl.id}
              align="center"
              justify="center"
              className={`h-full w-12 cursor-pointer text-muted-foreground transition-colors ${ctrl.hoverClass}`}
              onClick={ctrl.action}
            >
              <Icon size={ctrl.size} />
            </Flex>
          );
        })}
      </Flex>
    </Box>
  );
}
