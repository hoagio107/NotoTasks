import { IconRepeat } from '@tabler/icons-react';
import React, { useMemo } from 'react';
import { useShallow } from 'zustand/react/shallow';
import {
  isRecurringSeriesEnded,
  partitionRecurringTasks,
  useTasksStore,
  type Task,
} from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { TimelineTaskItem } from '@/components/tasks/TimelineTaskItem';
import { TaskDetailPanel } from '@/components/tasks/TaskDetailPanel';
import { TaskToolbar } from '@/components/tasks/TaskToolbar';
import { ViewToolbar } from '@/components/ui/view-toolbar';
import { Switch } from '@/components/ui/switch';

const getPriorityWeight = (p?: string) => {
  switch (p) {
    case 'urgent':
      return 4;
    case 'high':
      return 3;
    case 'medium':
      return 2;
    case 'low':
      return 1;
    default:
      return 0;
  }
};

export function RecurringTasksView() {
  const {
    tasks,
    searchQuery,
    selectedTaskId,
    setSelectedTaskId,
    showCompleted,
    filterProjectIds,
    sortBy,
    filterPriority,
    filterTags,
  } = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      searchQuery: s.searchQuery,
      selectedTaskId: s.selectedTaskId,
      setSelectedTaskId: s.setSelectedTaskId,
      showCompleted: s.showCompleted,
      filterProjectIds: s.filterProjectIds,
      sortBy: s.sortBy,
      filterPriority: s.filterPriority,
      filterTags: s.filterTags,
    })),
  );

  const [shouldGroupByStatus, setShouldGroupByStatus] = React.useState(true);

  const recurringTasks = useMemo(() => {
    const now = Date.now();
    const { ongoing, finished } = partitionRecurringTasks(tasks, now);
    let filtered = showCompleted ? [...ongoing, ...finished] : [...ongoing];

    if (filterProjectIds.length > 0) {
      filtered = filtered.filter((t) => t.projectId && filterProjectIds.includes(t.projectId));
    }
    if (filterPriority && filterPriority.length > 0) {
      filtered = filtered.filter((t) => filterPriority.includes(t.priority ?? 'none'));
    }
    if (filterTags && filterTags.length > 0) {
      filtered = filtered.filter((t) => filterTags.some((tag) => t.tags?.includes(tag)));
    }
    if (searchQuery.trim()) {
      const q = searchQuery.toLowerCase();
      filtered = filtered.filter((t) => t.title.toLowerCase().includes(q));
    }

    return filtered.sort((a, b) => {
      if (sortBy === 'name-asc') {
        return a.title.localeCompare(b.title);
      } else if (sortBy === 'name-desc') {
        return b.title.localeCompare(a.title);
      } else if (sortBy === 'priority-desc') {
        return getPriorityWeight(b.priority) - getPriorityWeight(a.priority);
      } else if (sortBy === 'priority-asc') {
        return getPriorityWeight(a.priority) - getPriorityWeight(b.priority);
      } else if (sortBy === 'time-asc') {
        return (
          (a.scheduledDate ?? a.dueDate ?? a.createdAt) -
          (b.scheduledDate ?? b.dueDate ?? b.createdAt)
        );
      } else if (sortBy === 'time-desc') {
        return (
          (b.scheduledDate ?? b.dueDate ?? b.createdAt) -
          (a.scheduledDate ?? a.dueDate ?? a.createdAt)
        );
      }
      return b.createdAt - a.createdAt;
    });
  }, [
    tasks,
    searchQuery,
    showCompleted,
    filterProjectIds,
    sortBy,
    filterPriority,
    filterTags,
  ]);

  const { ongoingTasks, finishedTasks } = useMemo(() => {
    if (!shouldGroupByStatus) return { ongoingTasks: recurringTasks, finishedTasks: [] };
    const now = Date.now();
    const ongoing: Task[] = [];
    const finished: Task[] = [];
    recurringTasks.forEach((t) => {
      if (isRecurringSeriesEnded(t, now)) finished.push(t);
      else ongoing.push(t);
    });
    return { ongoingTasks: ongoing, finishedTasks: finished };
  }, [recurringTasks, shouldGroupByStatus]);

  return (
    <Flex className="h-full w-full bg-background overflow-hidden">
      <Flex className="flex-1 h-full min-w-0" direction="col">
        <ViewToolbar
          className="border-none px-8"
          title={
            <Flex align="center" gap="md">
              <IconRepeat className="w-5 h-5" />
              <Text variant="h3" weight="bold">
                Recurring Tasks
              </Text>
              <Flex
                align="center"
                justify="center"
                className="min-w-6 h-6 px-1.5 ml-1 rounded-md bg-background border border-border shadow-sm text-xs font-medium text-foreground"
              >
                {recurringTasks.length}
              </Flex>
            </Flex>
          }
        >
          <TaskToolbar
            buttonVariant="outline"
            hideKanbanView
            hideOverdueFilter
            hideLunarAndGroupOptions
            hideTimeSortOptions
            extraViewOptions={
              <Flex align="center" justify="between" className="h-7 px-2 w-full">
                <Text size="sm">Group by status</Text>
                <Switch checked={shouldGroupByStatus} onCheckedChange={setShouldGroupByStatus} />
              </Flex>
            }
          />
        </ViewToolbar>
        <Box className="w-full h-px bg-border shrink-0" />

        <Box
          className="flex-1 overflow-y-auto px-8 py-6"
          onClick={(e) => {
            if (e.target === e.currentTarget) {
              setSelectedTaskId(null);
            }
          }}
        >
          {recurringTasks.length === 0 ? (
            <Empty className="py-20 mt-10 border-none bg-transparent">
              <EmptyHeader>
                <EmptyMedia variant="page">
                  <IconRepeat className="opacity-50" />
                </EmptyMedia>
                <EmptyTitle>No recurring tasks found</EmptyTitle>
                <EmptyDescription>Tasks that repeat on a schedule will appear here.</EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : shouldGroupByStatus ? (
            <Box className="space-y-6">
              {ongoingTasks.length > 0 && (
                <Box>
                  <Text className="text-sm font-medium text-muted-foreground mb-3 uppercase tracking-wider">
                    On Going
                  </Text>
                  <Flex direction="col" gap="sm">
                    {ongoingTasks.map((task, idx) => (
                      <TimelineTaskItem
                        key={task.id}
                        task={task}
                        allTasks={tasks}
                        isLastItem={idx === ongoingTasks.length - 1}
                      />
                    ))}
                  </Flex>
                </Box>
              )}
              {finishedTasks.length > 0 && (
                <Box>
                  <Text className="text-sm font-medium text-muted-foreground mb-3 uppercase tracking-wider">
                    Completed
                  </Text>
                  <Flex direction="col" gap="sm">
                    {finishedTasks.map((task, idx) => (
                      <TimelineTaskItem
                        key={task.id}
                        task={task}
                        allTasks={tasks}
                        isLastItem={idx === finishedTasks.length - 1}
                      />
                    ))}
                  </Flex>
                </Box>
              )}
            </Box>
          ) : (
            <Flex direction="col" gap="sm">
              {recurringTasks.map((task, idx) => (
                <TimelineTaskItem
                  key={task.id}
                  task={task}
                  allTasks={tasks}
                  isLastItem={idx === recurringTasks.length - 1}
                />
              ))}
            </Flex>
          )}
        </Box>
      </Flex>

      {selectedTaskId && (
        <Flex
          direction="col"
          className="fixed inset-0 z-50 bg-background md:static md:inset-auto md:z-10 md:border-l border-border md:w-2/5 md:flex-none h-full overflow-hidden"
        >
          <TaskDetailPanel taskId={selectedTaskId} onClose={() => setSelectedTaskId(null)} />
        </Flex>
      )}
    </Flex>
  );
}
