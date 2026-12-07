import { IconSquareCheck, IconDotsVertical } from '@tabler/icons-react';
import React from 'react';
import { useShallow } from 'zustand/react/shallow';
import {
  DropdownMenu,
  DropdownMenuPortal,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  DropdownMenuSubContent,
  DropdownMenuCheckboxItem,
  DropdownMenuSeparator,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
} from '@/components/ui/dropdown-menu';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { useTasksStore, type SortOption } from '@notoplus/tasks';
import { OptionIcon } from '@/components/icons/OptionIcon';
import { SortIcon } from '@/components/icons/SortIcon';
import { FilterOptionsSubMenu } from './TaskToolbarFilterMenu';

export interface TaskToolbarProps {
  hideProjectFilter?: boolean;
  hideLunarAndGroupOptions?: boolean;
  hideTimeSortOptions?: boolean;
  hideKanbanView?: boolean;
  hideOverdueFilter?: boolean;
  extraViewOptions?: React.ReactNode;
  buttonVariant?: 'ghost' | 'outline';
  isSelectingMode?: boolean;
  onToggleSelectMode?: () => void;
}

export function TaskToolbar({
  hideProjectFilter,
  hideLunarAndGroupOptions,
  hideTimeSortOptions,
  hideKanbanView,
  hideOverdueFilter,
  extraViewOptions,
  buttonVariant = 'ghost',
  isSelectingMode,
  onToggleSelectMode,
}: TaskToolbarProps = {}) {
  const {
    showCompleted,
    setShowCompleted,
    showSubtasksInList,
    setShowSubtasksInList,
    showTagsInList,
    setShowTagsInList,
    showProjectsInList,
    setShowProjectsInList,
    showDescriptionsInList,
    setShowDescriptionsInList,
    isKanbanView,
    setIsKanbanView,
    showLunarCalendar,
    setShowLunarCalendar,
    groupByTimeBlock,
    setGroupByTimeBlock,
    filterProjectIds,
    setFilterProjectIds,
    filterPriority,
    setFilterPriority,
    filterOverdue,
    setFilterOverdue,
    filterTags,
    setFilterTags,
    sortBy,
    setSortBy,
    projects,
    tasks,
  } = useTasksStore(
    useShallow((s) => ({
      showCompleted: s.showCompleted,
      setShowCompleted: s.setShowCompleted,
      showSubtasksInList: s.showSubtasksInList,
      setShowSubtasksInList: s.setShowSubtasksInList,
      showTagsInList: s.showTagsInList,
      setShowTagsInList: s.setShowTagsInList,
      showProjectsInList: s.showProjectsInList,
      setShowProjectsInList: s.setShowProjectsInList,
      showDescriptionsInList: s.showDescriptionsInList,
      setShowDescriptionsInList: s.setShowDescriptionsInList,
      isKanbanView: s.isKanbanView,
      setIsKanbanView: s.setIsKanbanView,
      showLunarCalendar: s.showLunarCalendar,
      setShowLunarCalendar: s.setShowLunarCalendar,
      groupByTimeBlock: s.groupByTimeBlock,
      setGroupByTimeBlock: s.setGroupByTimeBlock,
      filterProjectIds: s.filterProjectIds,
      setFilterProjectIds: s.setFilterProjectIds,
      filterPriority: s.filterPriority,
      setFilterPriority: s.setFilterPriority,
      filterOverdue: s.filterOverdue,
      setFilterOverdue: s.setFilterOverdue,
      filterTags: s.filterTags,
      setFilterTags: s.setFilterTags,
      sortBy: s.sortBy,
      setSortBy: s.setSortBy,
      projects: s.projects,
      tasks: s.tasks,
    })),
  );

  const allTags = React.useMemo(() => {
    const tagSet = new Set<string>();
    tasks.forEach((t) => t.tags?.forEach((tag) => tagSet.add(tag)));
    return Array.from(tagSet).sort();
  }, [tasks]);

  return (
    <Flex align="center" gap="sm">
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button
            variant={buttonVariant}
            size="icon"
            className="data-[state=open]:bg-accent p-0 text-muted-foreground hover:text-foreground hover:bg-accent active:scale-95"
            title="More Options"
          >
            <IconDotsVertical strokeWidth={1.5} className="w-5 h-5" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-56">
          {onToggleSelectMode && (
            <>
              <DropdownMenuItem onClick={onToggleSelectMode}>
                <IconSquareCheck strokeWidth={1.5} className="mr-2 h-4 w-4" />
                {isSelectingMode ? 'Disable Multi-Select' : 'Multi-Select'}
              </DropdownMenuItem>
              <DropdownMenuSeparator />
            </>
          )}

          <DropdownMenuSub>
            <DropdownMenuSubTrigger>
              <OptionIcon className="mr-2 h-4 w-4" />
              View Options
            </DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent className="w-56">
                <DropdownMenuCheckboxItem checked={showCompleted} onCheckedChange={setShowCompleted}>
                  Show completed
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                  checked={showSubtasksInList}
                  onCheckedChange={setShowSubtasksInList}
                >
                  Show subtasks
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                  checked={showTagsInList}
                  onCheckedChange={setShowTagsInList}
                >
                  Show tags
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                  checked={showDescriptionsInList}
                  onCheckedChange={setShowDescriptionsInList}
                >
                  Show descriptions
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                  checked={showProjectsInList}
                  onCheckedChange={setShowProjectsInList}
                >
                  Show projects
                </DropdownMenuCheckboxItem>
                {!hideKanbanView && (
                  <DropdownMenuCheckboxItem checked={isKanbanView} onCheckedChange={setIsKanbanView}>
                    Kanban View
                  </DropdownMenuCheckboxItem>
                )}
                {extraViewOptions}
                {!hideLunarAndGroupOptions && (
                  <>
                    <DropdownMenuSeparator />
                    <DropdownMenuCheckboxItem
                      checked={showLunarCalendar}
                      onCheckedChange={setShowLunarCalendar}
                    >
                      Show lunar calendar
                    </DropdownMenuCheckboxItem>
                    <DropdownMenuCheckboxItem
                      checked={groupByTimeBlock}
                      onCheckedChange={setGroupByTimeBlock}
                    >
                      Group by time block
                    </DropdownMenuCheckboxItem>
                  </>
                )}
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>

          <DropdownMenuSub>
            <DropdownMenuSubTrigger>
              <SortIcon className="mr-2 h-4 w-4" />
              Sort By
            </DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent className="w-56">
                <DropdownMenuRadioGroup
                  value={sortBy}
                  onValueChange={(val) => setSortBy(val as SortOption)}
                >
                  <DropdownMenuRadioItem value="default">Default</DropdownMenuRadioItem>
                  {!hideTimeSortOptions && (
                    <>
                      <DropdownMenuRadioItem value="time-asc">
                        Time (Morning - Night)
                      </DropdownMenuRadioItem>
                      <DropdownMenuRadioItem value="time-desc">
                        Time (Night - Morning)
                      </DropdownMenuRadioItem>
                    </>
                  )}
                  <DropdownMenuRadioItem value="name-asc">Name (A-Z)</DropdownMenuRadioItem>
                  <DropdownMenuRadioItem value="name-desc">Name (Z-A)</DropdownMenuRadioItem>
                  <DropdownMenuRadioItem value="priority-desc">
                    Priority (High-Low)
                  </DropdownMenuRadioItem>
                  <DropdownMenuRadioItem value="priority-asc">
                    Priority (Low-High)
                  </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>

          <FilterOptionsSubMenu
            hideOverdueFilter={hideOverdueFilter}
            hideProjectFilter={hideProjectFilter}
            filterOverdue={filterOverdue}
            setFilterOverdue={setFilterOverdue}
            filterPriority={filterPriority}
            setFilterPriority={setFilterPriority}
            filterTags={filterTags}
            setFilterTags={setFilterTags}
            filterProjectIds={filterProjectIds}
            setFilterProjectIds={setFilterProjectIds}
            allTags={allTags}
            projects={projects}
          />
        </DropdownMenuContent>
      </DropdownMenu>
    </Flex>
  );
}
