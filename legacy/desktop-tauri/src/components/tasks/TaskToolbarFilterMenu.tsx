import { IconCheck, IconFlagFilled } from '@tabler/icons-react';
import React from 'react';
import { cn } from '@/lib/utils';
import {
  DropdownMenuPortal,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  DropdownMenuSubContent,
  DropdownMenuCheckboxItem,
  DropdownMenuSeparator,
  DropdownMenuItem,
} from '@/components/ui/dropdown-menu';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import type { Project } from '@notoplus/tasks';
import { FilterIcon } from '@/components/icons/FilterIcon';

const PRIORITY_COLORS: Record<string, string> = {
  none: 'text-muted-foreground',
  low: 'text-green-500',
  medium: 'text-yellow-500',
  high: 'text-destructive',
  urgent: 'text-purple-500',
};

const PRIORITIES = ['none', 'low', 'medium', 'high', 'urgent'];
const ACTIVE_ALL_CLASS = 'text-foreground-primary font-medium';
const MUTED_ALL_CLASS = 'text-muted-foreground';

function toggleArrayItem(list: string[], item: string, shouldInclude: boolean): string[] {
  return shouldInclude ? [...list, item] : list.filter((val) => val !== item);
}

export interface FilterSubMenuProps {
  hideOverdueFilter?: boolean;
  hideProjectFilter?: boolean;
  filterOverdue: boolean;
  setFilterOverdue: (val: boolean) => void;
  filterPriority: string[];
  setFilterPriority: (val: string[]) => void;
  filterTags: string[];
  setFilterTags: (val: string[]) => void;
  filterProjectIds: string[];
  setFilterProjectIds: (val: string[]) => void;
  allTags: string[];
  projects: Project[];
}

export function FilterOptionsSubMenu({
  hideOverdueFilter,
  hideProjectFilter,
  filterOverdue,
  setFilterOverdue,
  filterPriority,
  setFilterPriority,
  filterTags,
  setFilterTags,
  filterProjectIds,
  setFilterProjectIds,
  allTags,
  projects,
}: FilterSubMenuProps) {
  return (
    <DropdownMenuSub>
      <DropdownMenuSubTrigger>
        <FilterIcon className="mr-2 h-4 w-4" />
        Filter By
      </DropdownMenuSubTrigger>
      <DropdownMenuPortal>
        <DropdownMenuSubContent className="w-48">
          {!hideOverdueFilter && (
            <>
              <DropdownMenuItem
                onClick={(e) => {
                  e.preventDefault();
                  setFilterOverdue(!filterOverdue);
                }}
                className="flex justify-between items-center w-full cursor-pointer"
              >
                <Text>Overdue Tasks</Text>
                {filterOverdue && <IconCheck className="w-4 h-4 ml-2" />}
              </DropdownMenuItem>
              <DropdownMenuSeparator />
            </>
          )}

          <DropdownMenuSub>
            <DropdownMenuSubTrigger>By Priority</DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent className="w-48">
                <DropdownMenuItem
                  onClick={(e) => {
                    e.preventDefault();
                    setFilterPriority([]);
                  }}
                  className={filterPriority.length === 0 ? ACTIVE_ALL_CLASS : MUTED_ALL_CLASS}
                >
                  All Priorities
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                {PRIORITIES.map((p) => (
                  <DropdownMenuCheckboxItem
                    key={p}
                    checked={filterPriority.includes(p)}
                    onSelect={(e) => e.preventDefault()}
                    onCheckedChange={(checked) =>
                      setFilterPriority(toggleArrayItem(filterPriority, p, Boolean(checked)))
                    }
                    className="capitalize"
                  >
                    <Flex align="center" gap="sm">
                      <IconFlagFilled className={cn('w-4 h-4', PRIORITY_COLORS[p])} />
                      <span>{p}</span>
                    </Flex>
                  </DropdownMenuCheckboxItem>
                ))}
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>

          <DropdownMenuSub>
            <DropdownMenuSubTrigger>By Tags</DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent className="w-48">
                <DropdownMenuItem
                  onClick={(e) => {
                    e.preventDefault();
                    setFilterTags([]);
                  }}
                  className={filterTags.length === 0 ? ACTIVE_ALL_CLASS : MUTED_ALL_CLASS}
                >
                  All Tags
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                {allTags.length > 0 ? (
                  allTags.map((tag) => (
                    <DropdownMenuCheckboxItem
                      key={tag}
                      checked={filterTags.includes(tag)}
                      onSelect={(e) => e.preventDefault()}
                      onCheckedChange={(checked) =>
                        setFilterTags(toggleArrayItem(filterTags, tag, Boolean(checked)))
                      }
                    >
                      {tag}
                    </DropdownMenuCheckboxItem>
                  ))
                ) : (
                  <DropdownMenuItem disabled>No tags found</DropdownMenuItem>
                )}
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>

          {!hideProjectFilter && (
            <DropdownMenuSub>
              <DropdownMenuSubTrigger>By Project</DropdownMenuSubTrigger>
              <DropdownMenuPortal>
                <DropdownMenuSubContent className="w-48">
                  <DropdownMenuItem
                    onClick={(e) => {
                      e.preventDefault();
                      setFilterProjectIds([]);
                    }}
                    className={filterProjectIds.length === 0 ? ACTIVE_ALL_CLASS : MUTED_ALL_CLASS}
                  >
                    All Projects
                  </DropdownMenuItem>
                  <DropdownMenuSeparator />
                  {projects.length > 0 ? (
                    projects.map((p) => (
                      <DropdownMenuCheckboxItem
                        key={p.id}
                        checked={filterProjectIds.includes(p.id)}
                        onSelect={(e) => e.preventDefault()}
                        onCheckedChange={(checked) =>
                          setFilterProjectIds(
                            toggleArrayItem(filterProjectIds, p.id, Boolean(checked)),
                          )
                        }
                      >
                        {p.name}
                      </DropdownMenuCheckboxItem>
                    ))
                  ) : (
                    <DropdownMenuItem disabled>No projects found</DropdownMenuItem>
                  )}
                </DropdownMenuSubContent>
              </DropdownMenuPortal>
            </DropdownMenuSub>
          )}
        </DropdownMenuSubContent>
      </DropdownMenuPortal>
    </DropdownMenuSub>
  );
}
