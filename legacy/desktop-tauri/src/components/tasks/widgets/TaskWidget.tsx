import { IconPlus } from '@tabler/icons-react';
import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useShallow } from 'zustand/react/shallow';
import { useWidgetStore, DEFAULT_WIDGET_CONFIG } from '@notoplus/core';
import { useTasksStore } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { MultiSelectIcon } from '@/components/icons/MultiSelectIcon';
import { useWidgetExpandStore } from '@/hooks/useWidgetExpand';
import { cn } from '@/lib/utils';
import { TaskToolbar } from '../TaskToolbar';
import { WidgetTimelineView } from './WidgetViews';
import { WidgetTaskDetailPanel } from './WidgetTaskDetailPanel';
import { TaskWidgetHeader, WidgetGroupedTaskList } from './TaskWidgetParts';
import {
  filterWidgetTaskBuckets,
  groupWidgetTasks,
  openWidgetConfigWindow,
  sortWidgetTasks,
} from './taskWidgetUtils';

const CONTAINER_CLASS =
  'h-full py-3 px-1 bg-[color-mix(in_srgb,hsl(var(--background))_var(--widget-opacity,80%),transparent)] backdrop-blur-2xl rounded-md group/widget relative';

export function TaskWidget({ widgetId = 'default' }: { widgetId?: string }) {
  const {
    tasks,
    projects,
    selectedTaskId,
    selectTask,
    filterPriority,
    filterTags,
    sortBy: globalSortBy,
    showCompleted,
  } = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      projects: s.projects,
      selectedTaskId: s.selectedTaskId,
      selectTask: s.selectTask,
      filterPriority: s.filterPriority,
      filterTags: s.filterTags,
      sortBy: s.sortBy,
      showCompleted: s.showCompleted,
    })),
  );

  const store = useWidgetStore((s) => s.widgets[widgetId]) || DEFAULT_WIDGET_CONFIG;
  const updateWidgetConfig = useWidgetStore((s) => s.updateWidgetConfig);
  const { originalWidth, originalHeight } = useWidgetExpandStore(
    useShallow((s) => ({
      originalWidth: s.originalWidth,
      originalHeight: s.originalHeight,
    })),
  );

  const [isMultiSelectMode, setIsMultiSelectMode] = useState(false);
  const [selectedTaskIds, setSelectedTaskIds] = useState<Set<string>>(new Set());
  const [isCompletedExpanded, setIsCompletedExpanded] = useState(true);
  const [collapsedGroups, setCollapsedGroups] = useState<Record<string, boolean>>({});

  const handleToggleSelect = (id: string) => {
    setSelectedTaskIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const { filteredPending, filteredCompleted } = filterWidgetTaskBuckets({
    tasks,
    viewMode: store.viewMode,
    viewProjectId: store.viewProjectId,
    filterPriority,
    filterTags,
  });

  const pendingGroups = groupWidgetTasks(
    sortWidgetTasks(filteredPending, store.sortBy, globalSortBy),
    store.groupBy,
    projects,
  );
  const sortedCompletedTasks = sortWidgetTasks(filteredCompleted, store.sortBy, globalSortBy);
  const shouldShowCompletedSection = Boolean(
    showCompleted && !store.hideCompleted && sortedCompletedTasks.length > 0,
  );
  const isListMode = store.viewMode !== 'timeline' && store.viewMode !== 'calendar';

  return (
    <Flex
      direction="col"
      className={CONTAINER_CLASS}
      data-tauri-drag-region="true"
      style={{ width: originalWidth, height: originalHeight, flexShrink: 0 }}
    >
      <Box
        data-tauri-drag-region="true"
        className="absolute top-1.5 left-1/2 -translate-x-1/2 w-12 h-1 bg-muted-foreground/40 rounded-full opacity-0 group-hover/widget:opacity-100 transition-opacity cursor-move z-50"
      />

      <TaskWidgetHeader
        viewMode={store.viewMode}
        viewProjectId={store.viewProjectId}
        projects={projects}
        onSetViewMode={(mode, projectId) =>
          updateWidgetConfig(widgetId, { viewMode: mode, viewProjectId: projectId })
        }
        onOpenConfig={(e) => {
          void openWidgetConfigWindow(widgetId, e);
        }}
      />

      <Box className="flex-1 flex flex-col overflow-hidden">
        {store.viewMode === 'timeline' && (
          <WidgetTimelineView tasks={tasks} showCompleted={showCompleted} defaultMode="week" widgetId={widgetId} />
        )}
        {store.viewMode === 'calendar' && (
          <WidgetTimelineView tasks={tasks} showCompleted={showCompleted} defaultMode="month" widgetId={widgetId} />
        )}
        {isListMode && (
          <WidgetGroupedTaskList
            widgetId={widgetId}
            allTasks={tasks}
            pendingGroups={pendingGroups}
            sortedCompletedTasks={sortedCompletedTasks}
            shouldShowCompletedSection={shouldShowCompletedSection}
            collapsedGroups={collapsedGroups}
            isCompletedExpanded={isCompletedExpanded}
            isMultiSelectMode={isMultiSelectMode}
            selectedTaskIds={selectedTaskIds}
            hideProjectBadge={store.viewMode === 'project'}
            onToggleGroup={(id) => setCollapsedGroups((prev) => ({ ...prev, [id]: !prev[id] }))}
            onToggleCompletedExpanded={() => setIsCompletedExpanded((prev) => !prev)}
            onToggleSelect={handleToggleSelect}
            onClearSelectedTask={() => selectTask(null)}
          />
        )}
        {selectedTaskId && (
          <Box className="absolute inset-0 bg-background z-40 rounded-md overflow-hidden">
            <WidgetTaskDetailPanel taskId={selectedTaskId} onClose={() => selectTask(null)} />
          </Box>
        )}
      </Box>

      {isListMode && (
        <Box className="absolute bottom-4 left-4 opacity-0 group-hover/widget:opacity-100 transition-opacity z-50 bg-background/80 backdrop-blur-md rounded-lg shadow-lg border border-border flex items-center px-1 py-1 pointer-events-auto">
          <TaskToolbar hideProjectFilter hideLunarAndGroupOptions hideKanbanView buttonVariant="ghost" />
          {store.viewMode === 'overdue' && (
            <Button
              variant={isMultiSelectMode ? 'secondary' : 'ghost'}
              size="sm"
              className={cn(
                'w-8 h-8 p-0 ml-1',
                isMultiSelectMode
                  ? 'bg-background/10 text-foreground-primary'
                  : 'text-muted-foreground hover:text-foreground',
              )}
              onClick={() => {
                setIsMultiSelectMode(!isMultiSelectMode);
                setSelectedTaskIds(new Set());
              }}
              title="Multi Select"
            >
              <MultiSelectIcon className="w-4 h-4" />
            </Button>
          )}
        </Box>
      )}

      {!selectedTaskId && (
        <Button
          className="absolute bottom-4 right-4 w-12 h-12 rounded-full shadow-lg bg-primary text-primary-foreground hover:bg-primary/90 flex items-center justify-center z-50 transition-transform group-hover/widget:opacity-100 opacity-60 active:scale-95"
          onClick={async (e) => {
            e.stopPropagation();
            const win = getCurrentWindow();
            const scaleFactor = await win.scaleFactor();
            const physicalPos = await win.outerPosition();
            const logicalPos = physicalPos.toLogical(scaleFactor);
            await invoke('spawn_add_task_widget', {
              widgetId,
              x: logicalPos.x + 40,
              y: logicalPos.y + 100,
            });
          }}
        >
          <IconPlus className="w-6 h-6" />
        </Button>
      )}
    </Flex>
  );
}
