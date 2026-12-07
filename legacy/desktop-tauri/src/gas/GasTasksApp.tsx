import React, { useEffect, useState } from 'react';
import { IconCircleCheck, IconLoader2 } from '@tabler/icons-react';
import { DndProvider } from 'react-dnd';
import { HTML5Backend } from 'react-dnd-html5-backend';
import { useShallow } from 'zustand/react/shallow';
import { useTasksStore } from '@notoplus/tasks';
import { ConfirmModal } from '@/components/modals/ConfirmModal';
import { BoardView } from '@/components/tasks/board/BoardView';
import { OverdueView } from '@/components/tasks/OverdueView';
import { TaskFloatingAddButton } from '@/components/tasks/TaskFloatingAddButton';
import { TaskQuickAddPopover } from '@/components/tasks/TaskQuickAddPopover';
import { TasksSidebar } from '@/components/tasks/TasksSidebar';
import { TimelineView } from '@/components/tasks/TimelineView';
import { UnplannedView } from '@/components/tasks/UnplannedView';
import { StatisticsView } from '@/components/tasks/workspace/StatisticsView';
import { TagsView } from '@/components/tasks/workspace/TagsView';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { SidebarProvider } from '@/components/ui/sidebar';
import { Toaster } from '@/components/ui/sonner';
import { Text } from '@/components/ui/Text';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useTranslation } from '@/i18n';
import { RecurringTasksView } from '@/views/RecurringTasksView';
import { GasMobileBottomNav } from './GasMobileBottomNav';
import { gasStorageAdapter } from './gasStorageAdapter';
import { GasTopBar } from './GasTopBar';

const THEME_STORAGE_KEY = 'nototasks-gas-theme';

function readInitialDarkMode(): boolean {
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === 'dark') return true;
    if (saved === 'light') return false;
  } catch (err) {
    console.warn('[GasTasksApp] Could not read theme preference:', err);
  }
  return window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false;
}

function ActiveTasksPanel({
  activeTab,
  createLabel,
}: {
  activeTab: string;
  createLabel: string;
}) {
  switch (activeTab) {
    case 'timeline':
      return <TimelineView />;
    case 'board':
      return <BoardView />;
    case 'unplanned':
      return <UnplannedView />;
    case 'overdue':
      return <OverdueView />;
    case 'recurring':
      return <RecurringTasksView />;
    case 'tags':
      return <TagsView />;
    case 'statistics':
      return <StatisticsView />;
    default:
      return (
        <Flex
          className="flex-1 text-muted-foreground gap-4"
          direction="col"
          align="center"
          justify="center"
        >
          <IconCircleCheck strokeWidth={1.5} className="h-16 w-16 opacity-20" />
          <Text>Your tasks for {activeTab} will appear here.</Text>
          <Button
            variant="outline"
            onClick={() => window.dispatchEvent(new CustomEvent('open-task-floating-add'))}
          >
            {createLabel}
          </Button>
        </Flex>
      );
  }
}

export function GasTasksApp() {
  const { t } = useTranslation();
  const {
    activeTasksTab,
    isInitialized,
    initStore,
    editingBaseTaskId,
    setEditingBaseTaskId,
  } = useTasksStore(
    useShallow((s) => ({
      activeTasksTab: s.activeTasksTab,
      isInitialized: s.isInitialized,
      initStore: s.initStore,
      editingBaseTaskId: s.editingBaseTaskId,
      setEditingBaseTaskId: s.setEditingBaseTaskId,
    })),
  );

  const [isDarkMode, setIsDarkMode] = useState<boolean>(readInitialDarkMode);

  useEffect(() => {
    void initStore(gasStorageAdapter);
  }, [initStore]);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', isDarkMode);
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, isDarkMode ? 'dark' : 'light');
    } catch (err) {
      console.warn('[GasTasksApp] Could not save theme preference:', err);
    }
  }, [isDarkMode]);

  return (
    <TooltipProvider>
      <DndProvider backend={HTML5Backend}>
        <SidebarProvider className="h-screen w-screen overflow-hidden bg-background text-foreground flex-col">
          <GasTopBar
            isDarkMode={isDarkMode}
            onToggleDarkMode={() => setIsDarkMode((prev) => !prev)}
          />

          {!isInitialized ? (
            <Flex className="flex-1 bg-background" direction="col" align="center" justify="center" gap="sm">
              <IconLoader2 className="w-6 h-6 animate-spin text-primary" />
              <Text size="sm" variant="muted">
                {t.common.loading}
              </Text>
            </Flex>
          ) : (
            <>
              <Flex className="flex-1 min-h-0 w-full bg-background overflow-hidden">
                <div className="hidden md:flex h-full shrink-0">
                  <TasksSidebar hideWidgets />
                </div>
                <Flex
                  className="flex-1 min-w-0 min-h-0 h-full bg-background relative"
                  direction="col"
                >
                  <ActiveTasksPanel activeTab={activeTasksTab} createLabel={t.common.create} />
                  <TaskFloatingAddButton />
                </Flex>
                <TaskQuickAddPopover
                  isOpen={Boolean(editingBaseTaskId)}
                  taskId={editingBaseTaskId}
                  onClose={() => setEditingBaseTaskId(null)}
                />
              </Flex>
              <GasMobileBottomNav />
            </>
          )}

          <ConfirmModal />
        </SidebarProvider>
      </DndProvider>
      <Toaster />
    </TooltipProvider>
  );
}
