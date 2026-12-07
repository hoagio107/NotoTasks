import {
  IconLayoutSidebarLeftCollapse,
  IconLayoutSidebarLeftExpand,
  IconSearch,
  IconPlus,
} from '@tabler/icons-react';
import React, { useMemo, useState } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { cn } from '@/lib/utils';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useTasksStore, type Project } from '@notoplus/tasks';
import { useDialogStore } from '@/stores/useDialogStore';
import { BoardProjectCard, BoardArchivedProjectsSection } from './BoardProjectCard';

export interface BoardProjectListProps {
  activeProjectId?: string;
  setActiveProjectId: (id: string | undefined) => void;
  onAddProject: () => void;
  onEditProject: (project: Project) => void;
  onCloseSidebar?: () => void;
  isCollapsed?: boolean;
  onOpenSidebar?: () => void;
}

export function BoardProjectList({
  activeProjectId,
  setActiveProjectId,
  onAddProject,
  onEditProject,
  onCloseSidebar,
  isCollapsed,
  onOpenSidebar,
}: BoardProjectListProps) {
  const { projects, tasks, updateProject, deleteProject, updateTaskMetadata, reorderProjects } =
    useTasksStore(
      useShallow((s) => ({
        projects: s.projects,
        tasks: s.tasks,
        updateProject: s.updateProject,
        deleteProject: s.deleteProject,
        updateTaskMetadata: s.updateTaskMetadata,
        reorderProjects: s.reorderProjects,
      })),
    );

  const [draggedProjectId, setDraggedProjectId] = useState<string | null>(null);
  const [dragOverProjectId, setDragOverProjectId] = useState<string | null>(null);
  const [searchProject, setSearchProject] = useState('');
  const [isArchivedExpanded, setIsArchivedExpanded] = useState(false);

  const projectsWithStats = useMemo(() => {
    return projects.filter(Boolean).map((proj) => {
      const projTasks = tasks.filter((t) => t.projectId === proj.id);
      return {
        ...proj,
        totalCount: projTasks.length,
        completedCount: projTasks.filter((t) => t.completed).length,
      };
    });
  }, [projects, tasks]);

  const queryLower = searchProject.toLowerCase();

  const activeProjects = useMemo(
    () =>
      projectsWithStats.filter(
        (p) => p.status !== 'archived' && (!queryLower || p.name.toLowerCase().includes(queryLower)),
      ),
    [projectsWithStats, queryLower],
  );

  const archivedProjects = useMemo(
    () =>
      projectsWithStats.filter(
        (p) => p.status === 'archived' && (!queryLower || p.name.toLowerCase().includes(queryLower)),
      ),
    [projectsWithStats, queryLower],
  );

  const isArchivedActive = useMemo(() => {
    const activeProj = projects.find((p) => p.id === activeProjectId);
    return activeProj?.status === 'archived';
  }, [projects, activeProjectId]);

  const handleProjectMenuSelect = async (
    action: 'edit' | 'archive' | 'delete',
    project: Project,
  ) => {
    if (action === 'edit') {
      onEditProject(project);
      return;
    }
    if (action === 'archive') {
      await updateProject(project.id, { status: 'archived' });
      const projectTasks = tasks.filter((t) => t.projectId === project.id && !t.completed);
      for (const t of projectTasks) {
        await updateTaskMetadata(t.id, { completed: true });
      }
      if (activeProjectId === project.id) setActiveProjectId(undefined);
      return;
    }
    const shouldDelete = await useDialogStore
      .getState()
      .confirm(`Are you sure you want to delete project "${project.name}" and all its tasks?`, {
        title: 'Delete Project',
        confirmText: 'Delete',
        cancelText: 'Cancel',
      });
    if (shouldDelete) {
      await deleteProject(project.id);
      if (activeProjectId === project.id) setActiveProjectId(undefined);
    }
  };

  const handleDragStart = (id: string, e: React.DragEvent) => {
    setDraggedProjectId(id);
    if (e.dataTransfer) {
      e.dataTransfer.effectAllowed = 'move';
    }
  };

  const handleDragOver = (id: string, e: React.DragEvent) => {
    e.preventDefault();
    if (draggedProjectId && draggedProjectId !== id) {
      setDragOverProjectId(id);
    }
  };

  const handleDrop = async (targetProjectId: string) => {
    setDragOverProjectId(null);
    if (!draggedProjectId || draggedProjectId === targetProjectId) return;
    const targetIndex = projects.findIndex((p) => p.id === targetProjectId);
    if (targetIndex !== -1) {
      await reorderProjects(draggedProjectId, targetIndex);
    }
    setDraggedProjectId(null);
  };

  const handleDragEnd = () => {
    setDraggedProjectId(null);
    setDragOverProjectId(null);
  };

  return (
    <Box
      className={cn(
        'h-full shrink-0 border-r border-border flex flex-col bg-background transition-all',
        isCollapsed ? 'w-16' : 'w-full md:w-80',
      )}
    >
      <Flex
        className={cn('py-4 pb-2', isCollapsed ? 'px-2 justify-center' : 'px-4 justify-between')}
        align="center"
      >
        {!isCollapsed && <Text className="text-foreground text-md font-bold">Projects</Text>}
        {isCollapsed ? (
          <Button
            variant="ghost"
            size="icon"
            className="w-8 h-8 p-0 !text-foreground"
            title="Open Sidebar"
            onClick={onOpenSidebar}
          >
            <IconLayoutSidebarLeftExpand className="w-5 h-5" />
          </Button>
        ) : (
          <Button
            variant="ghost"
            size="icon"
            className="w-8 h-8 p-0 !text-foreground"
            title="Close Sidebar"
            onClick={onCloseSidebar}
          >
            <IconLayoutSidebarLeftCollapse className="w-5 h-5" />
          </Button>
        )}
      </Flex>

      <Flex
        className={cn(
          'pb-4 border-b border-transparent',
          isCollapsed ? 'px-2 flex-col gap-2 justify-center' : 'px-4 justify-between',
        )}
        align="center"
        gap="sm"
      >
        {!isCollapsed ? (
          <Flex align="center" className="relative flex-1">
            <IconSearch className="absolute left-3 w-4 h-4" />
            <Input
              value={searchProject}
              onChange={(e) => setSearchProject(e.target.value)}
              placeholder="Search projects..."
              className="pl-9 bg-background h-9"
            />
          </Flex>
        ) : (
          <Button
            variant="ghost"
            size="icon"
            className="w-8 h-8 p-0 !text-foreground"
            title="Search"
          >
            <IconSearch className="w-5 h-5" />
          </Button>
        )}
        <Button
          variant={isCollapsed ? 'ghost' : 'secondary'}
          size="icon"
          className={cn(isCollapsed ? 'w-8 h-8 p-0' : 'h-9 w-9 shrink-0', '!text-foreground')}
          title="Add Project"
          onClick={onAddProject}
        >
          <IconPlus className="w-5 h-5" />
        </Button>
      </Flex>

      <Box className="flex-1 overflow-y-auto px-0 pb-2 custom-scrollbar">
        {activeProjects.map((project) => (
          <BoardProjectCard
            key={project.id}
            project={project}
            isActive={activeProjectId === project.id}
            isCollapsed={isCollapsed}
            isDragged={draggedProjectId === project.id}
            isDragOver={dragOverProjectId === project.id}
            onSelect={() => setActiveProjectId(project.id)}
            onMenuSelect={handleProjectMenuSelect}
            onDragStart={(e) => handleDragStart(project.id, e)}
            onDragOver={(e) => handleDragOver(project.id, e)}
            onDragLeave={() => setDragOverProjectId(null)}
            onDrop={(e) => {
              e.preventDefault();
              void handleDrop(project.id);
            }}
            onDragEnd={handleDragEnd}
          />
        ))}
      </Box>

      <BoardArchivedProjectsSection
        archivedProjects={archivedProjects}
        activeProjectId={activeProjectId}
        isArchivedActive={isArchivedActive}
        isCollapsed={isCollapsed}
        isExpanded={isArchivedExpanded}
        onToggleExpanded={() => setIsArchivedExpanded(!isArchivedExpanded)}
        onSelectProject={setActiveProjectId}
      />
    </Box>
  );
}
