import React, { useEffect, useMemo, useState } from 'react';
import { useTasksStore, type Project } from '@notoplus/tasks';
import {
  AppInput,
  AppText,
  BottomSheetModal,
  Box,
  ColorPalettePicker,
  ColorSwatch,
  Divider,
  EmptyState,
  ListItem,
  ModalActionFooter,
  Stack,
} from '@/components/ui';
import { COLOR_SWATCH_PALETTE, resolveProjectColor } from '@/constants/theme';
import { useMobileLocale } from '@/i18n';

export interface MobileProjectPickerModalProps {
  isVisible: boolean;
  onClose: () => void;
  selectedProjectId?: string;
  onSelect: (projectId: string | undefined) => void;
}

interface ProjectListViewProps {
  searchTerm: string;
  query: string;
  hasExactMatch: boolean;
  filteredProjects: Project[];
  selectedProjectId?: string;
  onSearchChange: (val: string) => void;
  onSelect: (id: string | undefined) => void;
  onOpenCreate: (initialName: string) => void;
}

const ProjectListView: React.FC<ProjectListViewProps> = ({
  searchTerm,
  query,
  hasExactMatch,
  filteredProjects,
  selectedProjectId,
  onSearchChange,
  onSelect,
  onOpenCreate,
}) => {
  const { t } = useMobileLocale();
  const canQuickCreate = Boolean(query && !hasExactMatch);

  return (
    <Stack>
      <Box className="px-4 py-3">
        <AppInput
          value={searchTerm}
          onChangeText={onSearchChange}
          placeholder={t.projectPicker.searchPlaceholder}
          variant="filled"
          leadingIcon="search"
          onClear={() => onSearchChange('')}
          onSubmitEditing={canQuickCreate ? () => onOpenCreate(searchTerm) : undefined}
        />
      </Box>
      <Divider />
      <Stack className="py-1">
        {!query ? (
          <ListItem
            title={t.projectPicker.noProject}
            leftIcon="inbox"
            leftIconTone="muted"
            isSelected={!selectedProjectId}
            onPress={() => onSelect(undefined)}
          />
        ) : null}
        {filteredProjects.map((project, idx) => (
          <React.Fragment key={project.id}>
            {!query || idx > 0 ? <Divider inset="md" /> : null}
            <ListItem
              title={project.name}
              leftNode={
                <ColorSwatch customColor={resolveProjectColor(project.colorClass)} size="md" />
              }
              isSelected={selectedProjectId === project.id}
              onPress={() => onSelect(project.id)}
            />
          </React.Fragment>
        ))}
        {canQuickCreate ? (
          <>
            {filteredProjects.length > 0 ? <Divider inset="md" /> : null}
            <ListItem
              title={t.projectPicker.createAction(searchTerm.trim())}
              leftIcon="folder-plus"
              leftIconTone="primary"
              onPress={() => onOpenCreate(searchTerm)}
            />
          </>
        ) : null}
        {!query ? (
          <>
            <Divider inset="md" />
            <ListItem
              title={t.projectPicker.quickCreate}
              leftIcon="folder-plus"
              leftIconTone="primary"
              onPress={() => onOpenCreate('')}
            />
          </>
        ) : null}
        {filteredProjects.length === 0 && !canQuickCreate ? (
          <EmptyState icon="folder" title={t.projectPicker.emptySearch} />
        ) : null}
      </Stack>
    </Stack>
  );
};

interface ProjectCreateViewProps {
  draftName: string;
  draftColor: string;
  onNameChange: (val: string) => void;
  onColorChange: (val: string) => void;
  onSubmit: () => void;
}

const ProjectCreateView: React.FC<ProjectCreateViewProps> = ({
  draftName,
  draftColor,
  onNameChange,
  onColorChange,
  onSubmit,
}) => {
  const { t } = useMobileLocale();
  return (
    <Stack gap="md" className="p-4">
      <AppInput
        value={draftName}
        onChangeText={onNameChange}
        placeholder={t.projectPicker.searchPlaceholder}
        variant="filled"
        isAutoFocus
        onSubmitEditing={onSubmit}
      />
      <Stack gap="xs">
        <AppText variant="label" tone="muted">
          {t.tagPicker.colorLabel}
        </AppText>
        <ColorPalettePicker
          colors={COLOR_SWATCH_PALETTE}
          selectedColor={draftColor}
          onSelectColor={onColorChange}
        />
      </Stack>
    </Stack>
  );
};

export const MobileProjectPickerModal: React.FC<MobileProjectPickerModalProps> = ({
  isVisible,
  onClose,
  selectedProjectId,
  onSelect,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const projects = useTasksStore((s) => s.projects);
  const addProject = useTasksStore((s) => s.addProject);
  const [view, setView] = useState<'list' | 'create'>('list');
  const [searchTerm, setSearchTerm] = useState('');
  const [draftName, setDraftName] = useState('');
  const [draftColor, setDraftColor] = useState<string>(COLOR_SWATCH_PALETTE[0]);

  useEffect(() => {
    if (!isVisible) return;
    setView('list');
    setSearchTerm('');
    setDraftName('');
    setDraftColor(COLOR_SWATCH_PALETTE[0]);
  }, [isVisible]);

  const sortedProjects = useMemo(
    () =>
      projects
        .filter((p) => p.status !== 'archived')
        .sort((a, b) => a.name.localeCompare(b.name, intlLocale)),
    [projects, intlLocale],
  );

  const query = searchTerm.trim().toLowerCase();
  const filteredProjects = useMemo(
    () =>
      query
        ? sortedProjects.filter((p) => p.name.toLowerCase().includes(query))
        : sortedProjects,
    [sortedProjects, query],
  );
  const hasExactMatch = useMemo(
    () => sortedProjects.some((p) => p.name.toLowerCase() === query),
    [sortedProjects, query],
  );

  const handleSelect = (projectId: string | undefined) => {
    onSelect(projectId);
    onClose();
  };

  const handleOpenCreate = (initialName: string) => {
    setDraftName(initialName.trim());
    setDraftColor(COLOR_SWATCH_PALETTE[0]);
    setView('create');
  };

  const handleSaveCreate = async () => {
    const trimmed = draftName.trim();
    if (!trimmed) return;
    const created = await addProject(trimmed, draftColor, 'folder');
    if (created) handleSelect(created.id);
  };

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={view === 'create' ? t.projectPicker.quickCreate : t.projectPicker.title}
      isScrollable
      heightPreset={view === 'create' ? 'auto' : 'tall'}
      footer={
        view === 'create' ? (
          <ModalActionFooter
            cancelLabel={t.common.cancel}
            confirmLabel={t.common.create}
            isConfirmDisabled={!draftName.trim()}
            onCancel={() => setView('list')}
            onConfirm={() => void handleSaveCreate()}
          />
        ) : undefined
      }
    >
      {view === 'list' ? (
        <ProjectListView
          searchTerm={searchTerm}
          query={query}
          hasExactMatch={hasExactMatch}
          filteredProjects={filteredProjects}
          selectedProjectId={selectedProjectId}
          onSearchChange={setSearchTerm}
          onSelect={handleSelect}
          onOpenCreate={handleOpenCreate}
        />
      ) : (
        <ProjectCreateView
          draftName={draftName}
          draftColor={draftColor}
          onNameChange={setDraftName}
          onColorChange={setDraftColor}
          onSubmit={() => void handleSaveCreate()}
        />
      )}
    </BottomSheetModal>
  );
};
