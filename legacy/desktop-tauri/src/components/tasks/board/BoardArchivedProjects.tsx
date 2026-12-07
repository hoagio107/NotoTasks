import { IconFolder, IconDotsVertical, IconArchive, IconTrash, IconSearch } from '@tabler/icons-react';




import React, { useMemo, useState } from 'react';
import { cn } from '@/lib/utils';

import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { ColorBox } from '@/components/ui/ColorBox';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
} from '@/components/ui/dropdown-menu';

import { useShallow } from 'zustand/react/shallow';
import { useTasksStore } from '@notoplus/tasks';
import type { Project } from '@notoplus/tasks';
import { useDialogStore } from '@/stores/useDialogStore';
import { ProjectIcon } from '../ProjectIcon';

import { OptionIcon } from '@/components/icons/OptionIcon';
import { SortIcon } from '@/components/icons/SortIcon';
import { FilterIcon } from '@/components/icons/FilterIcon';

export interface BoardArchivedProjectsProps {
  isActive: boolean;
}

export function BoardArchivedProjects({ isActive }: BoardArchivedProjectsProps) {
  const { projects, tasks, updateProject, deleteProject } = useTasksStore(
    useShallow((s) => ({
      projects: s.projects,
      tasks: s.tasks,
      updateProject: s.updateProject,
      deleteProject: s.deleteProject,
    })),
  );

  const [searchQuery, setSearchQuery] = useState('');
  const [sortBy, setSortBy] = useState('name-asc');

  const archivedProjects = useMemo(() => {
    let filtered = projects.filter(p => p.status === 'archived').map(proj => {
      const projTasks = tasks.filter(t => t.projectId === proj.id);
      const completedCount = projTasks.filter(t => t.completed).length;
      return {
        ...proj,
        totalCount: projTasks.length,
        completedCount
      };
    });

    if (searchQuery.trim()) {
      filtered = filtered.filter(p => p.name.toLowerCase().includes(searchQuery.trim().toLowerCase()));
    }

    filtered.sort((a, b) => {
      if (sortBy === 'name-asc') return a.name.localeCompare(b.name);
      if (sortBy === 'name-desc') return b.name.localeCompare(a.name);
      if (sortBy === 'progress-desc') {
        const pA = a.totalCount ? a.completedCount / a.totalCount : 0;
        const pB = b.totalCount ? b.completedCount / b.totalCount : 0;
        return pB - pA;
      }
      if (sortBy === 'progress-asc') {
        const pA = a.totalCount ? a.completedCount / a.totalCount : 0;
        const pB = b.totalCount ? b.completedCount / b.totalCount : 0;
        return pA - pB;
      }
      return 0;
    });

    return filtered;
  }, [projects, tasks, searchQuery, sortBy]);

  const handleProjectMenuSelect = async (action: string, project: Project) => {
    if (action === 'unarchive') {
      await updateProject(project.id, { status: 'active' });
    } else if (action === 'delete') {
      const confirmDelete = await useDialogStore.getState().confirm(`Are you sure you want to delete project "${project.name}" and all its tasks?`, {
        title: 'Delete Project',
        confirmText: 'Delete',
        cancelText: 'Cancel'
      });
      if (confirmDelete) {
        await deleteProject(project.id);
      }
    }
  };

  if (!isActive) return null;

  return (
    <Box className="flex-1 flex flex-col h-full overflow-hidden bg-background relative">
      <Flex direction="col" className="px-8 pt-6 pb-4 shrink-0" gap="md">
        <Flex align="center" justify="between">
          <Flex align="center" gap="md">
            <IconFolder strokeWidth={1.5} className="w-6 h-6" />
            <Text as="h2" className="text-display-xs font-bold text-foreground">Archived Projects</Text>
            <Text className="bg-muted px-2 py-0.5 rounded-md" size="sm" variant="muted" weight="medium">
              {archivedProjects.length}
            </Text>
          </Flex>
          
          <Flex align="center" gap="md">
            <Flex align="center" className="relative w-64">
              <IconSearch className="absolute left-3 w-4 h-4" />
              <Input
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Search projects..."
                className="pl-9 bg-background h-9"
              />
            </Flex>
            <Flex align="center" gap="sm">
              {/* View Options */}
              <Button variant="outline" size="sm" className="w-8 h-8 p-0 text-muted-foreground hover:text-foreground active:scale-95" disabled title="View options coming soon">
                <OptionIcon className="w-4 h-4" />
              </Button>

              {/* Filter Options */}
              <Button variant="outline" size="sm" className="w-8 h-8 p-0 text-muted-foreground hover:text-foreground active:scale-95" disabled title="Filter options coming soon">
                <FilterIcon className="w-4 h-4" />
              </Button>

              {/* Sort Options */}
              <DropdownMenu>
                <DropdownMenuTrigger asChild>
                  <Button variant="outline" size="sm" className="w-8 h-8 p-0 text-muted-foreground hover:text-foreground data-[state=open]:bg-muted active:scale-95" title="Sort Options">
                    <SortIcon className="w-4 h-4" />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                  <DropdownMenuItem onClick={() => setSortBy('name-asc')}>Name (A-Z)</DropdownMenuItem>
                  <DropdownMenuItem onClick={() => setSortBy('name-desc')}>Name (Z-A)</DropdownMenuItem>
                  <DropdownMenuItem onClick={() => setSortBy('progress-desc')}>Most Progress</DropdownMenuItem>
                  <DropdownMenuItem onClick={() => setSortBy('progress-asc')}>Least Progress</DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            </Flex>
          </Flex>
        </Flex>
      </Flex>
      
      <Box className="flex-1 overflow-y-auto custom-scrollbar px-8 pb-8 pt-4">
        {archivedProjects.length > 0 ? (
          <Box className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
            {archivedProjects.map(project => (
              <ColorBox
                key={project.id}
                className={cn(
                  'group relative flex flex-col justify-center transition-all overflow-hidden border rounded-xl min-h-20 p-3 bg-background border-border hover:bg-accent'
                )}
              >
                <Flex className="w-full h-full relative" align="center" gap="sm">
                  {/* Main content (right) */}
                  <Flex direction="col" className="flex-1 min-w-0" justify="center">
                    {/* Top Row: Icon and Text */}
                    <Flex className="w-full" align="center" justify="between">
                      <Flex className="flex-1 min-w-0 pr-6" align="center" gap="md">
                        {/* Icon */}
                        <Flex className="shrink-0">
                          <ProjectIcon
                            icon={project.icon}
                            colorClass={project.colorClass}
                            sizeClass="w-8 h-8"
                          />
                        </Flex>
                        
                        {/* Text content */}
                        <Flex className="min-w-0 flex-1" direction="col" align="start" justify="center">
                          <Text className="truncate w-full text-left leading-tight font-medium" size="base">
                            {project.name}
                          </Text>
                          <Text className="text-left w-full leading-tight" size="xs" variant="muted">
                            {project.completedCount}/{project.totalCount} completed
                          </Text>
                        </Flex>
                      </Flex>
                    </Flex>

                    {/* Horizontal Progress Bar */}
                    <ColorBox className="w-full mt-3 h-1 rounded-full overflow-hidden relative shrink-0" customStyle={{ backgroundColor: `color-mix(in srgb, ${project.colorClass || 'var(--color-primary)'} 25%, transparent)` }}>
                      <ColorBox className="absolute bottom-0 left-0 top-0 rounded-full transition-all duration-slower" customStyle={{ width: `${project.totalCount > 0 ? (project.completedCount / project.totalCount) * 100 : 0}%` }} bgColor={project.colorClass} />
                    </ColorBox>
                  </Flex>

                  {/* Options Menu */}
                  <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                      <Button
                        variant="ghost"
                        className="absolute top-0 right-0 opacity-0 group-hover:opacity-100 data-[state=open]:opacity-100 data-[state=open]:text-foreground transition-opacity w-auto h-auto !p-0 bg-transparent hover:bg-transparent active:scale-95"
                        title={`Options for ${project.name}`}
                        onClick={(e) => e.stopPropagation()}
                      >
                        <IconDotsVertical strokeWidth={1.5} className="w-5 h-5 hover: transition-colors" />
                      </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="w-40">
                      <DropdownMenuItem onClick={(e) => { e.stopPropagation(); handleProjectMenuSelect('unarchive', project); }} className="cursor-pointer">
                        <IconArchive strokeWidth={1.5} className="w-4 h-4 mr-4" />
                        Unarchive
                      </DropdownMenuItem>
                      <DropdownMenuItem onClick={(e) => { e.stopPropagation(); handleProjectMenuSelect('delete', project); }} className="cursor-pointer text-destructive focus:text-destructive focus:bg-destructive/20 hover:bg-accent active:scale-95">
                        <IconTrash strokeWidth={1.5} className="w-4 h-4 mr-4" />
                        Delete
                      </DropdownMenuItem>
                    </DropdownMenuContent>
                  </DropdownMenu>
                </Flex>
              </ColorBox>
            ))}
          </Box>
        ) : (
          <Box className="text-center text-muted-foreground py-20">
            <IconFolder strokeWidth={1.5} className="w-16 h-16 mb-4 opacity-50 mx-auto" />
            <Text as="p">No archived projects.</Text>
          </Box>
        )}
      </Box>
    </Box>
  );
}
