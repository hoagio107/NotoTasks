import {
  IconDotsVertical,
  IconGripVertical,
  IconFolder,
  IconPencil,
  IconArchive,
  IconTrash,
  IconChevronUp,
  IconChevronDown,
} from '@tabler/icons-react';
import React from 'react';
import type { Project } from '@notoplus/tasks';
import { cn } from '@/lib/utils';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { ColorBox } from '@/components/ui/ColorBox';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
} from '@/components/ui/dropdown-menu';
import { ProjectIcon } from '../ProjectIcon';
import { getActiveProjectCardStyle, getProjectProgressTrackStyle } from './boardUtils';

export interface ProjectWithStats extends Project {
  totalCount: number;
  completedCount: number;
}

function renderProjectCardIcon(project: Project, sizeClass: string) {
  return (
    <ProjectIcon
      icon={project.icon}
      colorClass={project.colorClass}
      sizeClass={sizeClass}
    />
  );
}

interface BoardProjectCardProps {
  project: ProjectWithStats;
  isActive: boolean;
  isCollapsed?: boolean;
  isDragged: boolean;
  isDragOver: boolean;
  onSelect: () => void;
  onMenuSelect: (action: 'edit' | 'archive' | 'delete', project: Project) => void;
  onDragStart: (e: React.DragEvent) => void;
  onDragOver: (e: React.DragEvent) => void;
  onDragLeave: () => void;
  onDrop: (e: React.DragEvent) => void;
  onDragEnd: () => void;
}

export function BoardProjectCard({
  project,
  isActive,
  isCollapsed,
  isDragged,
  isDragOver,
  onSelect,
  onMenuSelect,
  onDragStart,
  onDragOver,
  onDragLeave,
  onDrop,
  onDragEnd,
}: BoardProjectCardProps) {
  const progressPct =
    project.totalCount > 0 ? (project.completedCount / project.totalCount) * 100 : 0;
  const trackStyle = getProjectProgressTrackStyle(project);

  return (
    <ColorBox
      className={cn(
        'group relative flex flex-col justify-center transition-all cursor-pointer overflow-hidden mb-4 border rounded-xl border-border bg-background',
        isCollapsed ? 'min-h-12 py-2 px-1 mx-2 items-center' : 'min-h-20 p-3 mx-4',
        isActive
          ? 'bg-muted/40 border-ring ring-2 ring-inset ring-ring/60 shadow-sm z-10'
          : 'hover:bg-accent',
        isDragged && 'opacity-50 grayscale',
        isDragOver && 'border-t-2 border-t-brand shadow-md z-10',
      )}
      customStyle={getActiveProjectCardStyle(project, isActive)}
      draggable
      onClick={onSelect}
      onDragStart={onDragStart}
      onDragEnter={(e) => e.preventDefault()}
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={onDrop}
      onDragEnd={onDragEnd}
    >
      {isCollapsed ? (
        <Flex align="center" justify="center" className="h-full w-full gap-1.5">
          <Flex className="shrink-0">{renderProjectCardIcon(project, 'w-6 h-6')}</Flex>
          <ColorBox
            className="w-1 h-full min-h-6 rounded-full overflow-hidden relative shrink-0"
            customStyle={trackStyle}
          >
            <ColorBox
              className="absolute bottom-0 left-0 right-0 rounded-full transition-all duration-slower"
              customStyle={{ height: `${progressPct}%` }}
              bgColor={project.colorClass}
            />
          </ColorBox>
        </Flex>
      ) : (
        <Flex className="w-full h-full relative" align="center" gap="sm">
          <Flex className="shrink-0" align="center">
            <IconGripVertical
              strokeWidth={1.5}
              className="w-4 h-4 opacity-0 group-hover:opacity-100 transition-opacity cursor-grab active:cursor-grabbing"
            />
          </Flex>

          <Flex direction="col" className="flex-1 min-w-0" justify="center">
            <Flex className="w-full" align="center" justify="between">
              <Flex className="flex-1 min-w-0 pr-6" align="center" gap="md">
                <Flex className="shrink-0">{renderProjectCardIcon(project, 'w-8 h-8')}</Flex>
                <Flex className="min-w-0 flex-1" direction="col" align="start" justify="center">
                  <Text
                    className={cn(
                      'truncate w-full text-left leading-tight',
                      isActive ? 'font-semibold' : 'font-medium',
                    )}
                    size="base"
                  >
                    {project.name}
                  </Text>
                  <Text className="text-left w-full leading-tight" size="xs" variant="muted">
                    {project.completedCount}/{project.totalCount} completed
                  </Text>
                </Flex>
              </Flex>
            </Flex>

            <ColorBox
              className="w-full mt-3 h-1 rounded-full overflow-hidden relative shrink-0"
              customStyle={trackStyle}
            >
              <ColorBox
                className="absolute bottom-0 left-0 top-0 rounded-full transition-all duration-slower"
                customStyle={{ width: `${progressPct}%` }}
                bgColor={project.colorClass}
              />
            </ColorBox>
          </Flex>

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
            <DropdownMenuContent align="start" className="w-40">
              <DropdownMenuItem
                onClick={(e) => {
                  e.stopPropagation();
                  onMenuSelect('edit', project);
                }}
                className="cursor-pointer"
              >
                <IconPencil strokeWidth={1.5} className="w-4 h-4 mr-4" /> Edit
              </DropdownMenuItem>
              <DropdownMenuItem
                onClick={(e) => {
                  e.stopPropagation();
                  onMenuSelect('archive', project);
                }}
                className="cursor-pointer"
              >
                <IconArchive strokeWidth={1.5} className="w-4 h-4 mr-4" /> Archive
              </DropdownMenuItem>
              <DropdownMenuItem
                onClick={(e) => {
                  e.stopPropagation();
                  onMenuSelect('delete', project);
                }}
                className="cursor-pointer text-destructive focus:text-destructive focus:bg-destructive/20 hover:bg-accent active:scale-95"
              >
                <IconTrash strokeWidth={1.5} className="w-4 h-4 mr-4" /> Delete
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </Flex>
      )}
    </ColorBox>
  );
}

interface BoardArchivedProjectsSectionProps {
  archivedProjects: ProjectWithStats[];
  activeProjectId?: string;
  isArchivedActive: boolean;
  isCollapsed?: boolean;
  isExpanded: boolean;
  onToggleExpanded: () => void;
  onSelectProject: (id: string) => void;
}

export function BoardArchivedProjectsSection({
  archivedProjects,
  activeProjectId,
  isArchivedActive,
  isCollapsed,
  isExpanded,
  onToggleExpanded,
  onSelectProject,
}: BoardArchivedProjectsSectionProps) {
  if (archivedProjects.length === 0) return null;

  return (
    <Box className="border-t border-border p-2 shrink-0 bg-background">
      <Button
        variant={activeProjectId === 'archived' || isArchivedActive ? 'secondary' : 'ghost'}
        className={cn(
          'h-9 group relative !text-foreground w-full',
          isCollapsed ? 'justify-center px-0' : 'justify-start',
        )}
        onClick={() => onSelectProject('archived')}
        title={isCollapsed ? 'Archived Projects' : undefined}
      >
        <IconFolder strokeWidth={1.5} className={cn('w-5 h-5 shrink-0', !isCollapsed && 'mr-3')} />
        {!isCollapsed && (
          <>
            <Text size="sm" weight="medium" className="flex-1 text-left">
              Archived
            </Text>
            <Box
              className="ml-auto w-6 h-5 relative cursor-pointer flex items-center justify-center shrink-0"
              onClick={(e) => {
                e.stopPropagation();
                onToggleExpanded();
              }}
              title="Toggle Archived Projects"
            >
              <Text
                className="absolute inset-0 flex items-center justify-center bg-muted px-2 py-0.5 rounded-full text-xs font-medium transition-opacity duration-200 group-hover:opacity-0"
                variant="muted"
              >
                {archivedProjects.length}
              </Text>
              <Box className="absolute inset-0 flex items-center justify-center bg-muted rounded-full opacity-0 transition-opacity duration-200 group-hover:opacity-100">
                {isExpanded ? <IconChevronUp className="w-4 h-4" /> : <IconChevronDown className="w-4 h-4" />}
              </Box>
            </Box>
          </>
        )}
      </Button>

      {isExpanded && !isCollapsed && (
        <Box className="mt-2 space-y-1">
          {archivedProjects.map((project) => (
            <Button
              key={project.id}
              variant={activeProjectId === project.id ? 'secondary' : 'ghost'}
              className="w-full h-8 justify-start pl-8 pr-2"
              onClick={() => onSelectProject(project.id)}
              title={project.name}
            >
              <ColorBox
                className="w-2 h-2 rounded-full mr-3 shrink-0"
                bgColor={project.colorClass || 'bg-background'}
              />
              <Text size="sm" className="truncate">
                {project.name}
              </Text>
            </Button>
          ))}
        </Box>
      )}
    </Box>
  );
}
