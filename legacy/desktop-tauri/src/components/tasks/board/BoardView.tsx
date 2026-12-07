import { IconArrowLeft, IconInbox } from '@tabler/icons-react';
import React, { useState, useEffect } from 'react';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { cn } from '@/lib/utils';

import { useShallow } from 'zustand/react/shallow';
import { useTasksStore } from '@notoplus/tasks';

import { BoardProjectList } from './BoardProjectList';
import { BoardActiveProject } from './BoardActiveProject';
import { BoardArchivedProjects } from './BoardArchivedProjects';
import { TaskProjectCreateModal } from '../TaskProjectCreateModal';
import { TaskDetailPanel } from '../TaskDetailPanel';
import type { Project } from '@notoplus/tasks';


export function BoardView() {
  const {
    projects,
    addProject,
    updateProject,
    boardActiveProjectId,
    setBoardActiveProjectId,
    selectedTaskId,
  } = useTasksStore(
    useShallow((s) => ({
      projects: s.projects,
      addProject: s.addProject,
      updateProject: s.updateProject,
      boardActiveProjectId: s.boardActiveProjectId,
      setBoardActiveProjectId: s.setBoardActiveProjectId,
      selectedTaskId: s.selectedTaskId,
    })),
  );
  const [isAddProjectModalOpen, setIsAddProjectModalOpen] = useState(false);
  const [editingProject, setEditingProject] = useState<Project | null>(null);
  const [isProjectListOpen, setIsProjectListOpen] = useState(true);

  // Auto-select first project if none selected
  useEffect(() => {
    if (!boardActiveProjectId && projects.length > 0) {
      const activeProjs = projects.filter(p => p.status !== 'archived');
      if (activeProjs.length > 0) {
        setBoardActiveProjectId(activeProjs[0].id);
      }
    }
  }, [projects, boardActiveProjectId, setBoardActiveProjectId]);

  // Auto-collapse sidebar when a task is selected
  useEffect(() => {
    if (selectedTaskId) {
      setIsProjectListOpen(false);
    }
  }, [selectedTaskId]);

  const openEditProjectModal = (project: Project) => {
    setEditingProject(project);
    setIsAddProjectModalOpen(true);
  };

  const handleSaveProject = async (payload: { id?: string; name: string; colorClass: string; icon?: string }) => {
    if (payload.id) {
      await updateProject(payload.id, {
        name: payload.name,
        colorClass: payload.colorClass,
        icon: payload.icon
      });
    } else {
      const newProject = await addProject(payload.name, payload.colorClass, payload.icon);
      if (newProject) {
        setBoardActiveProjectId(newProject.id);
      }
    }
    setIsAddProjectModalOpen(false);
    setEditingProject(null);
  };

  return (
    <Flex className="flex-1 overflow-hidden h-full bg-background relative min-w-0 min-h-0">
      {/* Left Column: Projects */}
      <Box
        className={cn(
          'h-full shrink-0',
          boardActiveProjectId ? 'hidden md:flex' : 'flex w-full md:w-auto',
        )}
      >
        <BoardProjectList
          activeProjectId={boardActiveProjectId}
          setActiveProjectId={setBoardActiveProjectId}
          onAddProject={() => setIsAddProjectModalOpen(true)}
          onEditProject={openEditProjectModal}
          isCollapsed={!isProjectListOpen}
          onOpenSidebar={() => setIsProjectListOpen(true)}
          onCloseSidebar={() => setIsProjectListOpen(false)}
        />
      </Box>

      {/* Right Content Wrapper */}
      <Flex
        direction="col"
        className={cn(
          'overflow-hidden h-full relative flex-1 min-w-0 min-h-0',
          !boardActiveProjectId && 'hidden md:flex',
        )}
      >
        {boardActiveProjectId && (
          <Flex
            align="center"
            className="md:hidden shrink-0 px-3 py-1.5 border-b border-border bg-background"
          >
            <Button
              variant="ghost"
              size="sm"
              className="h-8 px-2 gap-1.5 text-xs"
              onClick={() => setBoardActiveProjectId(undefined)}
            >
              <IconArrowLeft className="w-4 h-4" />
              <span>Projects</span>
            </Button>
          </Flex>
        )}

        {/* Active Project Tasks */}
        {boardActiveProjectId && boardActiveProjectId !== 'archived' && (
          <BoardActiveProject activeProjectId={boardActiveProjectId} />
        )}

        {/* Archived Projects View */}
        {boardActiveProjectId === 'archived' && <BoardArchivedProjects isActive />}

        {/* Empty State if no project selected */}
        {!boardActiveProjectId && (
          <Empty className="flex-1 border-none bg-transparent">
            <EmptyHeader>
              <EmptyMedia variant="page">
                <IconInbox className="opacity-50" />
              </EmptyMedia>
              <EmptyTitle>No Project Selected</EmptyTitle>
              <EmptyDescription>
                Select a project to view its tasks or create a new one.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}
      </Flex>

      {/* Right Column: Task Detail Panel */}
      {selectedTaskId && (
        <Flex
          direction="col"
          className="fixed inset-0 z-50 bg-background md:static md:inset-auto md:z-10 md:w-2/5 md:flex-none h-full overflow-hidden md:border-l border-border"
        >
          <TaskDetailPanel />
        </Flex>
      )}

      {/* Modals */}
      <TaskProjectCreateModal 
        isOpen={isAddProjectModalOpen}
        onClose={() => {
          setIsAddProjectModalOpen(false);
          setEditingProject(null);
        }}
        project={editingProject}
        onSave={handleSaveProject}
      />
    </Flex>
  );
}


