import React, { useMemo, useState } from 'react';
import { useTasksStore, type Project } from '@notoplus/tasks';
import { AppScrollView, AppText, Divider, EmptyState, Fab, IconButton, MoreMenuButton, Row, Screen, Stack, Surface, TopSearchDrawer } from '@/components/ui';
import { ActiveProjectWorkspace } from '@/components/projects/ActiveProjectWorkspace';
import { ArchivedProjectsSheet } from '@/components/projects/ArchivedProjectsSheet';
import { MobileProjectFormModal } from '@/components/projects/MobileProjectFormModal';
import { ProjectListCard, computeProjectTaskCounts } from '@/components/projects/ProjectListCard';
import { useAppStrings } from '@/i18n';

interface ProjectsHeaderProps {
  hasSearchQuery: boolean;
  archivedCount: number;
  onOpenSearch: () => void;
  onCreateProject: () => void;
  onOpenArchived: () => void;
}

const ProjectsHeader: React.FC<ProjectsHeaderProps> = ({
  hasSearchQuery,
  archivedCount,
  onOpenSearch,
  onCreateProject,
  onOpenArchived,
}) => {
  const t = useAppStrings();
  return (
    <Surface variant="transparent" radius="none" className="px-4 pt-3 pb-1.5">
      <Row justify="between">
        <AppText variant="title" weight="bold" isFlex>{t.projects.title}</AppText>
        <Row gap="xs">
          <IconButton
            icon="search"
            size="sm"
            iconSize="sm"
            variant={hasSearchQuery ? 'softPrimary' : 'ghost'}
            hasDot={hasSearchQuery}
            accessibilityLabel={t.common.searchPlaceholder}
            onPress={onOpenSearch}
          />
          <MoreMenuButton
            menuTitle={t.common.actionsTitle}
            accessibilityLabel={t.common.moreOptionsA11y}
            size="sm"
            iconSize="sm"
            variant="ghost"
            options={[
              { id: 'new-project', label: t.projects.newProject, icon: 'folder-plus', tone: 'primary', onPress: onCreateProject },
              { id: 'archived-projects', label: t.projects.archivedButton(archivedCount), icon: 'archive', onPress: onOpenArchived },
            ]}
          />
        </Row>
      </Row>
    </Surface>
  );
};

export const ProjectsScreen: React.FC = () => {
  const t = useAppStrings();
  const projects = useTasksStore((s) => s.projects);
  const tasks = useTasksStore((s) => s.tasks);
  const boardActiveProjectId = useTasksStore((s) => s.boardActiveProjectId);
  const setBoardActiveProjectId = useTasksStore((s) => s.setBoardActiveProjectId);
  const addProject = useTasksStore((s) => s.addProject);
  const updateProject = useTasksStore((s) => s.updateProject);
  const archiveProject = useTasksStore((s) => s.archiveProject);
  const deleteProject = useTasksStore((s) => s.deleteProject);
  const reorderProjects = useTasksStore((s) => s.reorderProjects);

  const [searchTerm, setSearchTerm] = useState('');
  const [isSearchOpen, setIsSearchOpen] = useState(false);
  const [isFormVisible, setIsFormVisible] = useState(false);
  const [editingProject, setEditingProject] = useState<Project | null>(null);
  const [isArchivedSheetVisible, setIsArchivedSheetVisible] = useState(false);

  const activeProjects = useMemo(() => projects.filter((p) => p.status !== 'archived'), [projects]);
  const archivedProjects = useMemo(() => projects.filter((p) => p.status === 'archived'), [projects]);
  const selectedProject = useMemo(
    () => activeProjects.find((p) => p.id === boardActiveProjectId) ?? null,
    [activeProjects, boardActiveProjectId],
  );
  const filteredProjects = useMemo(() => {
    const q = searchTerm.trim().toLowerCase();
    return q ? activeProjects.filter((p) => p.name.toLowerCase().includes(q)) : activeProjects;
  }, [activeProjects, searchTerm]);
  const countsByProject = useMemo(() => computeProjectTaskCounts(tasks), [tasks]);

  const openCreateForm = () => {
    setEditingProject(null);
    setIsFormVisible(true);
  };

  const handleSubmitForm = async (payload: { name: string; colorClass: string; icon: string }) => {
    if (editingProject) await updateProject(editingProject.id, payload);
    else await addProject(payload.name, payload.colorClass, payload.icon);
  };

  if (selectedProject) {
    return (
      <>
        <ActiveProjectWorkspace
          project={selectedProject}
          onBack={() => setBoardActiveProjectId(undefined)}
          onEditProject={() => {
            setEditingProject(selectedProject);
            setIsFormVisible(true);
          }}
        />
        <MobileProjectFormModal
          isVisible={isFormVisible}
          editingProject={editingProject}
          onClose={() => setIsFormVisible(false)}
          onSubmit={handleSubmitForm}
        />
      </>
    );
  }

  return (
    <Screen>
      <ProjectsHeader
        hasSearchQuery={Boolean(searchTerm.trim())}
        archivedCount={archivedProjects.length}
        onOpenSearch={() => setIsSearchOpen(true)}
        onCreateProject={openCreateForm}
        onOpenArchived={() => setIsArchivedSheetVisible(true)}
      />
      <TopSearchDrawer
        isVisible={isSearchOpen}
        value={searchTerm}
        placeholder={t.projects.searchPlaceholder}
        closeAccessibilityLabel={t.common.close}
        onChangeText={setSearchTerm}
        onClose={() => setIsSearchOpen(false)}
      />

      {filteredProjects.length === 0 ? (
        <EmptyState
          icon="folder-plus"
          title={t.projects.emptyActiveTitle}
          subtitle={t.projects.emptyActiveSubtitle}
          actionLabel={t.projects.newProject}
          onAction={openCreateForm}
        />
      ) : (
        <AppScrollView className="pt-1" contentContainerClassName="pb-24">
          <Stack>
            {filteredProjects.map((project, idx) => {
              const counts = countsByProject.get(project.id) ?? { completed: 0, total: 0 };
              const fullIdx = projects.findIndex((p) => p.id === project.id);
              const isUnfiltered = !searchTerm.trim();
              return (
                <React.Fragment key={project.id}>
                  {idx > 0 ? <Divider inset="md" /> : null}
                  <ProjectListCard
                    project={project}
                    completedCount={counts.completed}
                    totalCount={counts.total}
                    canMoveUp={idx > 0 && isUnfiltered}
                    canMoveDown={idx < filteredProjects.length - 1 && isUnfiltered}
                    onOpenProject={() => setBoardActiveProjectId(project.id)}
                    onEditProject={() => { setEditingProject(project); setIsFormVisible(true); }}
                    onMoveUp={() => void reorderProjects(project.id, Math.max(0, fullIdx - 1))}
                    onMoveDown={() => void reorderProjects(project.id, Math.min(projects.length - 1, fullIdx + 1))}
                    onArchiveProject={(shouldComplete) => void archiveProject(project.id, shouldComplete)}
                    onDeleteProject={() => void deleteProject(project.id)}
                  />
                </React.Fragment>
              );
            })}
          </Stack>
        </AppScrollView>
      )}

      <Fab accessibilityLabel={t.projects.newProject} onPress={openCreateForm} />
      <MobileProjectFormModal isVisible={isFormVisible} editingProject={editingProject} onClose={() => setIsFormVisible(false)} onSubmit={handleSubmitForm} />
      <ArchivedProjectsSheet
        isVisible={isArchivedSheetVisible}
        archivedProjects={archivedProjects}
        onClose={() => setIsArchivedSheetVisible(false)}
        onUnarchive={(id) => void updateProject(id, { status: 'active' })}
        onDelete={(id) => void deleteProject(id)}
      />
    </Screen>
  );
};
