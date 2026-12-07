import React, { useMemo } from 'react';
import { useTasksStore, type Project } from '@notoplus/tasks';
import {
  Box,
  EmptyState,
  Fab,
  Screen,
  SegmentedControl,
} from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { MobileBulkActionBar } from '@/components/tasks/MobileBulkActionBar';
import { MobileTaskToolbar } from '@/components/tasks/MobileTaskToolbar';
import { TaskScreenModals } from '@/components/tasks/TaskScreenModals';
import {
  VirtualizedTaskSections,
  type TaskListSectionDescriptor,
} from '@/components/tasks/TimeBlockSection';
import { useBulkTaskSelection } from '@/hooks/useBulkTaskSelection';
import {
  useSubtasksByParentId,
  useTaskFilterSort,
  type TaskFilterScope,
} from '@/hooks/useTaskFilterSort';
import { useTaskScreenActions } from '@/hooks/useTaskScreenActions';
import { useAppStrings } from '@/i18n';
import { ProjectKanbanBoard } from './ProjectKanbanBoard';

export interface ActiveProjectWorkspaceProps {
  project: Project;
  onBack: () => void;
  onEditProject: () => void;
}

export const ActiveProjectWorkspace: React.FC<ActiveProjectWorkspaceProps> = ({
  project,
  onBack,
  onEditProject,
}) => {
  const t = useAppStrings();
  const tasks = useTasksStore((s) => s.tasks);
  const isKanbanView = useTasksStore((s) => s.isKanbanView);
  const setIsKanbanView = useTasksStore((s) => s.setIsKanbanView);
  const subtasksByParentId = useSubtasksByParentId(tasks);

  const filterScope: TaskFilterScope = `project:${project.id}`;
  const projectRootTasks = useMemo(
    () => tasks.filter((item) => !item.cancelled && !item.parentId && item.projectId === project.id),
    [tasks, project.id],
  );

  const { filteredTasks, showCompleted } = useTaskFilterSort(projectRootTasks, {
    scope: filterScope,
    showCompleted: true,
  });

  const pendingTasks = useMemo(
    () => filteredTasks.filter((item) => !item.completed),
    [filteredTasks],
  );
  const completedTasks = useMemo(
    () => (showCompleted ? filteredTasks.filter((item) => item.completed) : []),
    [filteredTasks, showCompleted],
  );
  const visibleTasks = useMemo(
    () => [...pendingTasks, ...completedTasks],
    [pendingTasks, completedTasks],
  );

  const sections: TaskListSectionDescriptor[] = useMemo(
    () => [
      { id: 'pending', title: project.name, dotTone: 'info', tasks: pendingTasks, showDateLabel: true },
      {
        id: 'completed',
        title: t.today.completedSection(completedTasks.length),
        dotTone: 'success',
        titleTone: 'muted',
        tasks: completedTasks,
        defaultCollapsed: true,
      },
    ],
    [project.name, pendingTasks, completedTasks, t.today],
  );

  const bulk = useBulkTaskSelection(visibleTasks);
  const actions = useTaskScreenActions({
    onStartMultiSelect: bulk.enterSelectionMode,
    onMoveTaskOrder: (id, dir) => void bulk.moveTaskRelative(id, dir),
  });

  const completedTotal = projectRootTasks.filter((item) => item.completed).length;

  return (
    <Screen>
      <WorkspaceSubHeader
        title={project.name}
        subtitle={t.projects.progressLabel(completedTotal, projectRootTasks.length)}
        onBack={onBack}
        rightNode={
          <MobileTaskToolbar
            scope={filterScope}
            hideProjectFilter
            onEnterSelectMode={() => bulk.enterSelectionMode()}
            pageActions={[
              {
                id: 'edit-project',
                label: t.projects.editProject,
                icon: 'edit',
                onPress: onEditProject,
              },
            ]}
          />
        }
      />

      <Box className="px-4 py-1.5">
        <SegmentedControl
          value={isKanbanView ? 'kanban' : 'list'}
          onChange={(mode) => setIsKanbanView(mode === 'kanban')}
          options={[
            { id: 'list', label: t.projects.listView, icon: 'list' },
            { id: 'kanban', label: t.projects.kanbanView, icon: 'columns' },
          ]}
        />
      </Box>

      {isKanbanView ? (
        <Box isFlex>
          <ProjectKanbanBoard
            tasks={visibleTasks}
            subtasksByParentId={subtasksByParentId}
            projectId={project.id}
            onPressTask={(item) => actions.openEditModal(item.id)}
            onToggleTask={actions.handleToggleTask}
            onLongPressTask={actions.openContextMenu}
            onCreateColumnTask={(priority) =>
              actions.openCreateModal(undefined, { projectId: project.id, priority })
            }
          />
        </Box>
      ) : visibleTasks.length === 0 ? (
        <EmptyState icon="folder" title={t.today.emptyTitle} subtitle={t.today.emptySubtitle} />
      ) : (
        <VirtualizedTaskSections
          sections={sections}
          subtasksByParentId={subtasksByParentId}
          isSelectionMode={bulk.isSelectionMode}
          selectedIds={bulk.selectedIds}
          onToggleSelectTask={bulk.toggleSelectTask}
          onPressTask={(item) => actions.openEditModal(item.id)}
          onToggleTask={actions.handleToggleTask}
          onLongPressTask={actions.openContextMenu}
        />
      )}

      {!isKanbanView ? <MobileBulkActionBar controller={bulk} /> : null}
      {!bulk.isSelectionMode ? (
        <Fab
          accessibilityLabel={t.today.addTaskA11y}
          onPress={() => actions.openCreateModal(undefined, { projectId: project.id })}
        />
      ) : null}
      <TaskScreenModals actions={actions} />
    </Screen>
  );
};
