import {
  IconChevronDown,
  IconDots,
  IconLayoutGrid,
  IconCalendar,
  IconFolder,
  IconHelp,
  IconAlertCircle,
  IconHash,
} from '@tabler/icons-react';
import React from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { Project, Task } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  DropdownMenuSubContent,
  DropdownMenuPortal,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/utils';
import { WidgetTaskItem } from './WidgetTaskItem';
import {
  getWidgetViewTitleContent,
  type WidgetConfigState,
  type WidgetTaskGroup,
} from './taskWidgetUtils';

const MENU_ITEM_CLASS = 'hover:bg-muted cursor-pointer active:scale-95';
const MENU_ICON_CLASS = 'w-4 h-4 mr-2 opacity-70';
const GROUP_HEADER_CLASS =
  'px-4 py-3 border-b border-border/50 cursor-pointer bg-muted/50 hover:bg-muted active:bg-accent transition-colors';

interface TaskWidgetHeaderProps {
  viewMode: WidgetConfigState['viewMode'];
  viewProjectId?: string;
  projects: Project[];
  onSetViewMode: (mode: WidgetConfigState['viewMode'], projectId?: string) => void;
  onOpenConfig: (e: React.MouseEvent) => void;
}

export function TaskWidgetHeader({
  viewMode,
  viewProjectId,
  projects,
  onSetViewMode,
  onOpenConfig,
}: TaskWidgetHeaderProps) {
  const { text, icon } = getWidgetViewTitleContent(viewMode, viewProjectId, projects);

  return (
    <Flex
      data-tauri-drag-region="true"
      className="w-full h-12 shrink-0 select-none cursor-move pl-5 pr-2 mb-2"
      align="center"
      justify="between"
      onMouseDown={(e) => {
        if (e.button === 0) getCurrentWindow().startDragging();
      }}
    >
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Flex
            data-tauri-drag-region="false"
            align="center"
            gap="sm"
            className="cursor-pointer hover:bg-muted/50 data-[state=open]:bg-muted/50 px-2 py-1 -ml-2 rounded-md transition-colors active:scale-95"
            onMouseDown={(e) => e.stopPropagation()}
          >
            <Flex data-tauri-drag-region="false" align="center">
              {icon}
              <Text data-tauri-drag-region="false" size="lg" weight="bold" className="text-foreground drop-shadow-sm">
                {text}
              </Text>
            </Flex>
            <IconChevronDown data-tauri-drag-region="false" className="w-4 h-4 opacity-70" />
          </Flex>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="start"
          className="w-48 text-foreground hover:bg-accent active:scale-95"
          onMouseDown={(e) => e.stopPropagation()}
          onPointerDown={(e) => e.stopPropagation()}
        >
          <DropdownMenuItem onSelect={() => onSetViewMode('timeline')} onClick={() => onSetViewMode('timeline')} className={MENU_ITEM_CLASS}>
            <IconLayoutGrid className={MENU_ICON_CLASS} />
            Timeline
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => onSetViewMode('calendar')} onClick={() => onSetViewMode('calendar')} className={MENU_ITEM_CLASS}>
            <IconCalendar className={MENU_ICON_CLASS} />
            Diary
          </DropdownMenuItem>
          <DropdownMenuSub>
            <DropdownMenuSubTrigger className="hover:bg-muted cursor-pointer data-[state=open]:bg-accent data-[state=open]:text-accent-foreground active:scale-95">
              <IconFolder className={MENU_ICON_CLASS} />
              Project
            </DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent
                className="w-48 bg-background border-border text-foreground hover:bg-accent active:scale-95"
                onMouseDown={(e) => e.stopPropagation()}
                onPointerDown={(e) => e.stopPropagation()}
              >
                {projects.map((p) => (
                  <DropdownMenuItem
                    key={p.id}
                    onSelect={() => onSetViewMode('project', p.id)}
                    onClick={() => onSetViewMode('project', p.id)}
                    className={MENU_ITEM_CLASS}
                  >
                    <IconHash className={MENU_ICON_CLASS} />
                    {p.name}
                  </DropdownMenuItem>
                ))}
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>
          <DropdownMenuSeparator className="bg-muted" />
          <DropdownMenuItem onSelect={() => onSetViewMode('unplanned')} onClick={() => onSetViewMode('unplanned')} className={MENU_ITEM_CLASS}>
            <IconHelp className={MENU_ICON_CLASS} />
            Unplanned
          </DropdownMenuItem>
          <DropdownMenuItem
            onSelect={() => onSetViewMode('overdue')}
            onClick={() => onSetViewMode('overdue')}
            className={cn(MENU_ITEM_CLASS, 'text-destructive')}
          >
            <IconAlertCircle className={MENU_ICON_CLASS} />
            Overdue
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <Flex gap="xs">
        <Button
          data-tauri-drag-region="false"
          variant="ghost"
          size="icon"
          className="w-8 h-8 text-muted-foreground hover:text-foreground hover:bg-muted"
          onMouseDown={(e) => {
            e.stopPropagation();
            onOpenConfig(e);
          }}
        >
          <IconDots data-tauri-drag-region="false" className="w-4 h-4 pointer-events-none" />
        </Button>
      </Flex>
    </Flex>
  );
}

interface WidgetGroupedTaskListProps {
  widgetId: string;
  allTasks: Task[];
  pendingGroups: WidgetTaskGroup[];
  sortedCompletedTasks: Task[];
  shouldShowCompletedSection: boolean;
  collapsedGroups: Record<string, boolean>;
  isCompletedExpanded: boolean;
  isMultiSelectMode: boolean;
  selectedTaskIds: Set<string>;
  hideProjectBadge: boolean;
  onToggleGroup: (groupId: string) => void;
  onToggleCompletedExpanded: () => void;
  onToggleSelect: (taskId: string) => void;
  onClearSelectedTask: () => void;
}

export function WidgetGroupedTaskList({
  widgetId,
  allTasks,
  pendingGroups,
  sortedCompletedTasks,
  shouldShowCompletedSection,
  collapsedGroups,
  isCompletedExpanded,
  isMultiSelectMode,
  selectedTaskIds,
  hideProjectBadge,
  onToggleGroup,
  onToggleCompletedExpanded,
  onToggleSelect,
  onClearSelectedTask,
}: WidgetGroupedTaskListProps) {
  return (
    <Box
      className="flex-1 overflow-y-auto overflow-x-hidden pl-4 pr-2 no-scrollbar"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClearSelectedTask();
      }}
    >
      {pendingGroups.map((group) => {
        const isCollapsed = Boolean(collapsedGroups[group.id]);
        const completedInGroup = group.tasks.filter((t) => t.completed).length;
        return (
          <Box key={group.id} className="rounded-xl border border-border bg-background overflow-hidden mb-4 last:mb-0">
            {group.name && (
              <Flex align="center" justify="between" className={GROUP_HEADER_CLASS} onClick={() => onToggleGroup(group.id)}>
                <Flex align="center" className="gap-2">
                  <Text className="text-sm font-semibold">{group.name}</Text>
                  <Text className="text-sm text-muted-foreground font-medium">
                    · {completedInGroup}/{group.tasks.length}
                  </Text>
                </Flex>
                <Flex align="center" className="gap-3 text-muted-foreground">
                  <IconChevronDown className={cn('w-4 h-4 transition-transform', isCollapsed && '-rotate-90')} />
                </Flex>
              </Flex>
            )}
            {!isCollapsed && (
              <Flex direction="col" className="bg-background pb-1">
                {group.tasks.map((task, idx) => (
                  <WidgetTaskItem
                    key={task.id}
                    task={task}
                    allTasks={allTasks}
                    isGrouped
                    isLastItem={idx === group.tasks.length - 1}
                    widgetId={widgetId}
                    isMultiSelectMode={isMultiSelectMode}
                    isSelected={selectedTaskIds.has(task.id)}
                    onToggleSelect={onToggleSelect}
                    hideProjectBadge={hideProjectBadge}
                  />
                ))}
              </Flex>
            )}
          </Box>
        );
      })}

      {shouldShowCompletedSection && (
        <Box className="rounded-xl border border-border bg-background overflow-hidden mb-4 mt-6">
          <Flex align="center" justify="between" className={GROUP_HEADER_CLASS} onClick={onToggleCompletedExpanded}>
            <Flex align="center" className="gap-2">
              <Text className="text-sm font-semibold">Completed</Text>
              <Text className="text-sm text-muted-foreground font-medium">· {sortedCompletedTasks.length}</Text>
            </Flex>
            <Flex align="center" className="gap-3 text-muted-foreground">
              <IconChevronDown className={cn('w-4 h-4 transition-transform', !isCompletedExpanded && '-rotate-90')} />
            </Flex>
          </Flex>
          {isCompletedExpanded && (
            <Flex direction="col" className="bg-background pb-1">
              {sortedCompletedTasks.map((task, idx) => (
                <WidgetTaskItem
                  key={task.id}
                  task={task}
                  allTasks={allTasks}
                  isGrouped
                  isLastItem={idx === sortedCompletedTasks.length - 1}
                  widgetId={widgetId}
                  isMultiSelectMode={isMultiSelectMode}
                  isSelected={selectedTaskIds.has(task.id)}
                  onToggleSelect={onToggleSelect}
                  hideProjectBadge={hideProjectBadge}
                />
              ))}
            </Flex>
          )}
        </Box>
      )}
    </Box>
  );
}
