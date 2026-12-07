import {
  IconInbox,
  IconLayoutSidebarLeftCollapse,
  IconLayoutSidebarLeftExpand,
  IconRepeat,
  IconTags,
  IconChartPie,
  IconLayoutGrid,
  IconSearch,
  IconAlertCircle,
} from '@tabler/icons-react';
import React, { useMemo } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { startOfDay, useTasksStore, type Task } from '@notoplus/tasks';
import { cn } from '@/lib/utils';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuItem,
  SidebarMenuButton,
} from '@/components/ui/sidebar';
import { Collapsible, CollapsibleTrigger, CollapsibleContent } from '@/components/ui/collapsible';
import { SecondarySidebar, SecondarySidebarContent } from '@/components/ui/secondary-sidebar';
import { TimelineIcon } from '@/components/icons/TimelineIcon';
import { ProjectsIcon } from '@/components/icons/ProjectsIcon';
import { useTranslation } from '@/i18n';

const BADGE_BASE_CLASS =
  'pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 flex items-center justify-center text-[11px] font-medium peer-hover/menu-button:font-bold transition-all duration-200';

function countTimelineTodayTasks(tasks: Task[], showSubtasksInList: boolean): number {
  const todayMs = startOfDay(new Date());
  return tasks.filter((task) => {
    if (task.completed || task.cancelled || !task.scheduledDate) return false;
    if (!showSubtasksInList && task.parentId) return false;
    const startMs = startOfDay(task.scheduledDate);
    const endMs = startOfDay(task.dueDate ?? task.scheduledDate);
    return todayMs >= startMs && todayMs <= endMs;
  }).length;
}

interface SidebarNavItemProps {
  tab: string;
  activeTab: string;
  label: string;
  icon: React.ReactNode;
  isCollapsed: boolean;
  showCollapsedTitle?: boolean;
  count?: number;
  isDestructiveBadge?: boolean;
  onSelect: (tab: string) => void;
}

function SidebarNavItem({
  tab,
  activeTab,
  label,
  icon,
  isCollapsed,
  showCollapsedTitle,
  count,
  isDestructiveBadge,
  onSelect,
}: SidebarNavItemProps) {
  return (
    <SidebarMenuItem>
      <SidebarMenuButton
        isActive={activeTab === tab}
        onClick={() => onSelect(tab)}
        title={isCollapsed && showCollapsedTitle ? label : undefined}
        className={isCollapsed ? 'justify-center' : ''}
      >
        {icon}
        {!isCollapsed && <span>{label}</span>}
      </SidebarMenuButton>
      {!isCollapsed && count !== undefined && count > 0 && (
        <div
          className={cn(
            BADGE_BASE_CLASS,
            isDestructiveBadge
              ? 'text-destructive'
              : 'text-sidebar-foreground/40 peer-hover/menu-button:text-foreground',
          )}
        >
          {count}
        </div>
      )}
    </SidebarMenuItem>
  );
}

export function TasksSidebar({ hideWidgets = false }: { hideWidgets?: boolean } = {}) {
  const { t } = useTranslation();
  const {
    tasks,
    searchQuery,
    setSearchQuery,
    activeTasksTab,
    setActiveTasksTab,
    setSelectedTaskId,
    showSubtasksInList,
  } = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      searchQuery: s.searchQuery,
      setSearchQuery: s.setSearchQuery,
      activeTasksTab: s.activeTasksTab,
      setActiveTasksTab: s.setActiveTasksTab,
      setSelectedTaskId: s.setSelectedTaskId,
      showSubtasksInList: s.showSubtasksInList,
    })),
  );

  const handleTabChange = (tab: string) => {
    setActiveTasksTab(tab as Parameters<typeof setActiveTasksTab>[0]);
    setSelectedTaskId(null);
  };

  const [isCollapsed, setIsCollapsed] = React.useState(false);
  const [isWorkspaceExpanded, setIsWorkspaceExpanded] = React.useState(false);

  const timelineCount = useMemo(
    () => countTimelineTodayTasks(tasks, showSubtasksInList),
    [tasks, showSubtasksInList],
  );

  const unplannedCount = useMemo(
    () =>
      tasks.filter(
        (task) => !task.completed && !task.cancelled && !task.scheduledDate && !task.parentId,
      ).length,
    [tasks],
  );

  const overdueCount = useMemo(() => {
    const now = Date.now();
    return tasks.filter(
      (task) =>
        !task.completed && !task.cancelled && !task.parentId && task.dueDate && task.dueDate < now,
    ).length;
  }, [tasks]);

  const primaryItems = [
    { tab: 'timeline', label: t.tasks.timeline, icon: <TimelineIcon />, count: timelineCount },
    { tab: 'board', label: t.tasks.board, icon: <ProjectsIcon /> },
    { tab: 'unplanned', label: t.tasks.unplanned, icon: <IconInbox />, count: unplannedCount },
    {
      tab: 'overdue',
      label: t.tasks.overdue,
      icon: <IconAlertCircle />,
      count: overdueCount,
      isDestructiveBadge: true,
    },
  ];

  const workspaceItems = [
    { tab: 'tags', label: t.tasks.tags, icon: <IconTags /> },
    { tab: 'recurring', label: t.tasks.recurring, icon: <IconRepeat /> },
    { tab: 'statistics', label: t.tasks.statistics, icon: <IconChartPie /> },
    ...(!hideWidgets ? [{ tab: 'widgets', label: t.tasks.widgets, icon: <IconLayoutGrid /> }] : []),
  ];

  return (
    <SecondarySidebar collapsed={isCollapsed}>
      <Flex
        className={cn('h-14 shrink-0', isCollapsed ? 'px-3' : 'px-4')}
        align="center"
        justify={isCollapsed ? 'start' : 'between'}
      >
        {!isCollapsed && (
          <Text variant="h4" className="font-bold">
            {t.sidebar.tasks}
          </Text>
        )}
        <Button
          variant="ghost"
          size="icon"
          className={cn('w-8 h-8', isCollapsed && 'ml-0')}
          onClick={() => setIsCollapsed(!isCollapsed)}
          title="Toggle Sidebar"
        >
          {isCollapsed ? (
            <IconLayoutSidebarLeftExpand className="w-5 h-5" />
          ) : (
            <IconLayoutSidebarLeftCollapse className="w-5 h-5" />
          )}
        </Button>
      </Flex>

      <SecondarySidebarContent collapsed={isCollapsed} className="pt-1">
        {!isCollapsed ? (
          <Box className="mb-2">
            <Flex align="center" className="relative flex-1">
              <IconSearch className="absolute left-3 w-4 h-4" />
              <Input
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder={t.common.search}
                className="pl-9 bg-background h-9"
              />
            </Flex>
          </Box>
        ) : (
          <Flex className="mb-4" justify="center">
            <Button
              variant="ghost"
              size="icon"
              className="w-8 h-8 p-0 !text-foreground"
              title={t.common.search}
            >
              <IconSearch className="w-5 h-5" />
            </Button>
          </Flex>
        )}

        <SidebarGroup className="p-0">
          <SidebarGroupContent>
            <SidebarMenu>
              {primaryItems.map((item) => (
                <SidebarNavItem
                  key={item.tab}
                  tab={item.tab}
                  activeTab={activeTasksTab}
                  label={item.label}
                  icon={item.icon}
                  isCollapsed={isCollapsed}
                  showCollapsedTitle
                  count={item.count}
                  isDestructiveBadge={item.isDestructiveBadge}
                  onSelect={handleTabChange}
                />
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SecondarySidebarContent>

      <Box
        className={cn(
          'border-t border-border py-2 shrink-0 bg-background',
          isCollapsed ? 'px-2' : 'px-4',
        )}
      >
        <SidebarGroup className="p-0">
          <Collapsible
            open={isCollapsed || isWorkspaceExpanded}
            onOpenChange={setIsWorkspaceExpanded}
            className="group/collapsible"
          >
            {!isCollapsed && (
              <CollapsibleTrigger asChild>
                <SidebarGroupLabel className="cursor-pointer hover:text-sidebar-foreground w-full transition-colors">
                  <span className="flex-1 text-left">Workspace</span>
                </SidebarGroupLabel>
              </CollapsibleTrigger>
            )}

            <CollapsibleContent className="overflow-hidden data-closed:animate-collapsible-up data-open:animate-collapsible-down data-popup-open:animate-collapsible-down">
              <SidebarGroupContent>
                <SidebarMenu>
                  {workspaceItems.map((item) => (
                    <SidebarNavItem
                      key={item.tab}
                      tab={item.tab}
                      activeTab={activeTasksTab}
                      label={item.label}
                      icon={item.icon}
                      isCollapsed={isCollapsed}
                      onSelect={handleTabChange}
                    />
                  ))}
                </SidebarMenu>
              </SidebarGroupContent>
            </CollapsibleContent>
          </Collapsible>
        </SidebarGroup>
      </Box>
    </SecondarySidebar>
  );
}
