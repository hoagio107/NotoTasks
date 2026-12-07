import React, { useMemo, useState } from 'react';
import {
  IconAlertCircle,
  IconChartPie,
  IconDots,
  IconInbox,
  IconRepeat,
  IconSearch,
  IconTags,
  IconX,
} from '@tabler/icons-react';
import { useShallow } from 'zustand/react/shallow';
import { startOfDay, useTasksStore } from '@notoplus/tasks';
import { ProjectsIcon } from '@/components/icons/ProjectsIcon';
import { TimelineIcon } from '@/components/icons/TimelineIcon';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Input } from '@/components/ui/input';
import { Text } from '@/components/ui/Text';
import { useTranslation } from '@/i18n';
import { cn } from '@/lib/utils';

type TasksTab = Parameters<ReturnType<typeof useTasksStore.getState>['setActiveTasksTab']>[0];

interface BottomNavTabItem {
  tab: TasksTab;
  label: string;
  icon: React.ReactNode;
  count?: number;
  isDestructive?: boolean;
}

export function GasMobileBottomNav() {
  const { t, locale } = useTranslation();
  const {
    tasks,
    activeTasksTab,
    setActiveTasksTab,
    setSelectedTaskId,
    setBoardActiveProjectId,
    searchQuery,
    setSearchQuery,
  } = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      activeTasksTab: s.activeTasksTab,
      setActiveTasksTab: s.setActiveTasksTab,
      setSelectedTaskId: s.setSelectedTaskId,
      setBoardActiveProjectId: s.setBoardActiveProjectId,
      searchQuery: s.searchQuery,
      setSearchQuery: s.setSearchQuery,
    })),
  );

  const [isMoreOpen, setIsMoreOpen] = useState(false);

  const counts = useMemo(() => {
    const todayMs = startOfDay(new Date());
    const now = Date.now();
    let today = 0;
    let unplanned = 0;
    let overdue = 0;

    for (const task of tasks) {
      if (task.completed || task.cancelled || task.parentId) continue;
      if (!task.scheduledDate) {
        unplanned += 1;
      } else {
        const startMs = startOfDay(task.scheduledDate);
        const endMs = startOfDay(task.dueDate ?? task.scheduledDate);
        if (todayMs >= startMs && todayMs <= endMs) today += 1;
      }
      if (task.dueDate && task.dueDate < now) overdue += 1;
    }
    return { today, unplanned, overdue };
  }, [tasks]);

  const handleSelectTab = (tab: TasksTab) => {
    if (tab === 'board' && activeTasksTab === 'board') {
      setBoardActiveProjectId(undefined);
    }
    setActiveTasksTab(tab);
    setSelectedTaskId(null);
    setIsMoreOpen(false);
  };

  const primaryTabs: BottomNavTabItem[] = [
    { tab: 'timeline', label: t.tasks.timeline, icon: <TimelineIcon className="w-5 h-5" />, count: counts.today },
    { tab: 'board', label: t.tasks.board, icon: <ProjectsIcon className="w-5 h-5" /> },
    { tab: 'unplanned', label: t.tasks.unplanned, icon: <IconInbox className="w-5 h-5" />, count: counts.unplanned },
    {
      tab: 'overdue',
      label: t.tasks.overdue,
      icon: <IconAlertCircle className="w-5 h-5" />,
      count: counts.overdue,
      isDestructive: true,
    },
  ];

  const extraTabs: BottomNavTabItem[] = [
    { tab: 'tags', label: t.tasks.tags, icon: <IconTags className="w-5 h-5" /> },
    { tab: 'recurring', label: t.tasks.recurring, icon: <IconRepeat className="w-5 h-5" /> },
    { tab: 'statistics', label: t.tasks.statistics, icon: <IconChartPie className="w-5 h-5" /> },
  ];

  const isExtraActive = extraTabs.some((item) => item.tab === activeTasksTab);

  return (
    <>
      {isMoreOpen && (
        <Box
          className="fixed inset-0 z-50 bg-black/40 backdrop-blur-xs md:hidden flex flex-col justify-end"
          onClick={() => setIsMoreOpen(false)}
        >
          <Box
            className="w-full rounded-t-2xl border-t border-border bg-background p-4 pb-6 shadow-2xl space-y-4"
            onClick={(e) => e.stopPropagation()}
          >
            <Flex align="center" justify="between">
              <Text size="sm" weight="semibold">
                {locale === 'vi' ? 'Không gian & Tìm kiếm' : 'Workspace & Search'}
              </Text>
              <Button variant="ghost" size="icon" className="h-8 w-8" onClick={() => setIsMoreOpen(false)}>
                <IconX className="w-4 h-4" />
              </Button>
            </Flex>

            <Flex align="center" className="relative w-full">
              <IconSearch className="absolute left-3 w-4 h-4 text-muted-foreground" />
              <Input
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder={t.common.search}
                className="pl-9 bg-muted/40 h-10"
              />
            </Flex>

            <div className="grid grid-cols-3 gap-2">
              {extraTabs.map((item) => {
                const isActive = activeTasksTab === item.tab;
                return (
                  <button
                    key={item.tab}
                    type="button"
                    onClick={() => handleSelectTab(item.tab)}
                    className={cn(
                      'flex flex-col items-center justify-center gap-1.5 rounded-xl border p-3 text-xs font-medium transition-colors cursor-pointer',
                      isActive
                        ? 'border-primary bg-primary/10 text-primary'
                        : 'border-border bg-card text-foreground hover:bg-muted/50',
                    )}
                  >
                    {item.icon}
                    <span className="truncate max-w-full">{item.label}</span>
                  </button>
                );
              })}
            </div>
          </Box>
        </Box>
      )}

      <nav className="md:hidden shrink-0 h-14 w-full border-t border-border bg-background/95 backdrop-blur-md grid grid-cols-5 items-center px-1 z-30">
        {primaryTabs.map((item) => {
          const isActive = activeTasksTab === item.tab;
          return (
            <button
              key={item.tab}
              type="button"
              onClick={() => handleSelectTab(item.tab)}
              className={cn(
                'relative flex flex-col items-center justify-center gap-0.5 h-full rounded-lg transition-colors cursor-pointer',
                isActive ? 'text-primary' : 'text-muted-foreground',
              )}
            >
              <Box className="relative">
                {item.icon}
                {item.count !== undefined && item.count > 0 && (
                  <span
                    className={cn(
                      'absolute -top-1.5 -right-2.5 min-w-4 h-4 px-1 rounded-full text-[10px] font-bold flex items-center justify-center leading-none',
                      item.isDestructive
                        ? 'bg-destructive text-destructive-foreground'
                        : 'bg-primary text-primary-foreground',
                    )}
                  >
                    {item.count > 99 ? '99+' : item.count}
                  </span>
                )}
              </Box>
              <span className="text-[10px] font-medium truncate max-w-16">{item.label}</span>
            </button>
          );
        })}

        <button
          type="button"
          onClick={() => setIsMoreOpen(true)}
          className={cn(
            'relative flex flex-col items-center justify-center gap-0.5 h-full rounded-lg transition-colors cursor-pointer',
            isExtraActive || Boolean(searchQuery.trim()) ? 'text-primary' : 'text-muted-foreground',
          )}
        >
          <IconDots className="w-5 h-5" />
          <span className="text-[10px] font-medium">{locale === 'vi' ? 'Thêm' : 'More'}</span>
        </button>
      </nav>
    </>
  );
}
