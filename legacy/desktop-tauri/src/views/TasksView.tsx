import { IconCircleCheck } from '@tabler/icons-react';
import React, { Suspense, useEffect } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { useTasksStore } from '@notoplus/tasks';
import { useNotesStore } from '@/stores/useNotesStore';
import { TasksSidebar } from '@/components/tasks/TasksSidebar';
import { TimelineView } from '@/components/tasks/TimelineView';
import { BoardView } from '@/components/tasks/board/BoardView';
import { UnplannedView } from '@/components/tasks/UnplannedView';
import { OverdueView } from '@/components/tasks/OverdueView';
import { RecurringTasksView } from '@/views/RecurringTasksView';
import { TagsView } from '@/components/tasks/workspace/TagsView';
import { WidgetView } from '@/components/tasks/workspace/WidgetView';
import { TaskQuickAddPopover } from '@/components/tasks/TaskQuickAddPopover';
import { TaskFloatingAddButton } from '@/components/tasks/TaskFloatingAddButton';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { useTranslation } from '@/i18n';

const LazyStatisticsView = React.lazy(() =>
  import('@/components/tasks/workspace/StatisticsView').then((m) => ({
    default: m.StatisticsView,
  })),
);

function ActiveTasksTabContent({
  activeTab,
  loadingText,
  createLabel,
}: {
  activeTab: string;
  loadingText: string;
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
    case 'widgets':
      return <WidgetView />;
    case 'statistics':
      return (
        <Suspense
          fallback={
            <Flex className="flex-1 text-muted-foreground" align="center" justify="center">
              <Text>{loadingText}</Text>
            </Flex>
          }
        >
          <LazyStatisticsView />
        </Suspense>
      );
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

export function TasksView() {
  const { t } = useTranslation();
  const { activeTasksTab, loadTasks, isInitialized, editingBaseTaskId, setEditingBaseTaskId } =
    useTasksStore(
      useShallow((s) => ({
        activeTasksTab: s.activeTasksTab,
        loadTasks: s.loadTasks,
        isInitialized: s.isInitialized,
        editingBaseTaskId: s.editingBaseTaskId,
        setEditingBaseTaskId: s.setEditingBaseTaskId,
      })),
    );
  const setCurrentView = useNotesStore((s) => s.setCurrentView);

  useEffect(() => {
    setCurrentView('tasks');
  }, [setCurrentView]);

  useEffect(() => {
    if (!isInitialized) {
      void loadTasks();
    }
  }, [isInitialized, loadTasks]);

  return (
    <Flex className="h-full w-full bg-background overflow-hidden">
      <TasksSidebar />
      <Flex className="flex-1 min-w-0 min-h-0 h-full bg-background relative" direction="col">
        <ActiveTasksTabContent
          activeTab={activeTasksTab}
          loadingText={t.common.loading}
          createLabel={t.common.create}
        />
        <TaskFloatingAddButton />
      </Flex>
      <TaskQuickAddPopover
        isOpen={Boolean(editingBaseTaskId)}
        taskId={editingBaseTaskId}
        onClose={() => setEditingBaseTaskId(null)}
      />
    </Flex>
  );
}
