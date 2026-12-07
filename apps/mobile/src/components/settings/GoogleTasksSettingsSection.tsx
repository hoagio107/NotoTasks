import React, { useEffect, useState } from 'react';
import type { GoogleTaskListMapping } from '@notoplus/core';
import { useTasksStore, type Project } from '@notoplus/tasks';
import {
  AppButton,
  AppIcon,
  AppSpinner,
  AppSwitch,
  AppText,
  BottomSheetModal,
  Chip,
  Divider,
  ListItem,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useMobileLocale } from '@/i18n';
import {
  createProjectForMobileGoogleList,
  grantMobileGoogleTasksAccess,
  refreshMobileGoogleTaskLists,
  syncMobileGoogleTasksNow,
  updateMobileGoogleTaskListMapping,
  useMobileGoogleTasksStore,
} from '@/services/MobileGoogleTasksSync';

interface DestinationPickerModalProps {
  activeMapping: GoogleTaskListMapping | null;
  projects: Project[];
  onClose: () => void;
}

const DestinationPickerModal: React.FC<DestinationPickerModalProps> = ({
  activeMapping,
  projects,
  onClose,
}) => {
  const { t } = useMobileLocale();
  const isInboxSelected = activeMapping?.targetType !== 'project' || !activeMapping.projectId;

  const handleSelectInbox = () => {
    if (!activeMapping) return;
    void updateMobileGoogleTaskListMapping(activeMapping.googleTaskListId, {
      targetType: 'inbox',
      projectId: undefined,
    });
    onClose();
  };

  const handleSelectProject = (projectId: string) => {
    if (!activeMapping) return;
    void updateMobileGoogleTaskListMapping(activeMapping.googleTaskListId, {
      targetType: 'project',
      projectId,
    });
    onClose();
  };

  const handleAutoCreate = () => {
    if (!activeMapping) return;
    void createProjectForMobileGoogleList(
      activeMapping.googleTaskListId,
      activeMapping.googleTaskListTitle,
    );
    onClose();
  };

  return (
    <BottomSheetModal
      isVisible={Boolean(activeMapping)}
      onClose={onClose}
      title={t.settings.googleTasksSelectDestinationTitle}
      isScrollable
    >
      <Stack className="py-1">
        <ListItem
          title={t.settings.googleTasksTargetInbox}
          leftIcon="inbox"
          leftIconTone={isInboxSelected ? 'primary' : 'muted'}
          rightNode={isInboxSelected ? <AppIcon name="check" size="sm" tone="primary" /> : null}
          onPress={handleSelectInbox}
        />
        {projects.map((proj) => {
          const isSelected =
            activeMapping?.targetType === 'project' && activeMapping.projectId === proj.id;
          return (
            <React.Fragment key={proj.id}>
              <Divider inset="md" />
              <ListItem
                title={proj.name}
                leftIcon="folder"
                leftIconTone={isSelected ? 'primary' : 'muted'}
                rightNode={
                  isSelected ? <AppIcon name="check" size="sm" tone="primary" /> : null
                }
                onPress={() => handleSelectProject(proj.id)}
              />
            </React.Fragment>
          );
        })}
        {activeMapping ? (
          <>
            <Divider inset="md" />
            <ListItem
              title={t.settings.googleTasksAutoCreateProject(activeMapping.googleTaskListTitle)}
              leftIcon="folder-plus"
              leftIconTone="primary"
              onPress={handleAutoCreate}
            />
          </>
        ) : null}
      </Stack>
    </BottomSheetModal>
  );
};

export const GoogleTasksSettingsSection: React.FC = () => {
  const { intlLocale, t } = useMobileLocale();
  const projects = useTasksStore((s) => s.projects);
  const mappings = useMobileGoogleTasksStore((s) => s.mappings);
  const isLoadingLists = useMobileGoogleTasksStore((s) => s.isLoadingLists);
  const isSyncing = useMobileGoogleTasksStore((s) => s.isSyncing);
  const lastSyncedAt = useMobileGoogleTasksStore((s) => s.lastSyncedAt);
  const isScopeRequired = useMobileGoogleTasksStore((s) => s.isScopeRequired);
  const syncError = useMobileGoogleTasksStore((s) => s.syncError);

  const [pickerListId, setPickerListId] = useState<string | null>(null);

  useEffect(() => {
    void refreshMobileGoogleTaskLists();
  }, []);

  const activeProjects = projects.filter((p) => p.status !== 'archived');
  const activeMapping = mappings.find((m) => m.googleTaskListId === pickerListId) ?? null;
  const hasEnabled = mappings.some((m) => m.isEnabled);
  const isBusy = isLoadingLists || isSyncing;

  const resolveDestName = (mapping: GoogleTaskListMapping): string => {
    if (mapping.targetType === 'project' && mapping.projectId) {
      const found = activeProjects.find((p) => p.id === mapping.projectId);
      if (found) return found.name;
    }
    return t.settings.googleTasksTargetInbox;
  };

  return (
    <Stack gap="sm">
      <Stack className="px-4 pt-1 gap-1">
        <AppText variant="label" tone="muted" isUppercase>
          {t.settings.googleTasksSection}
        </AppText>
        <AppText variant="caption" tone="muted">
          {t.settings.googleTasksSubtitle}
        </AppText>
      </Stack>

      {isScopeRequired ? (
        <Stack className="px-4">
          <Surface variant="destructiveSoft" radius="md" padding="sm">
            <Stack gap="sm">
              <AppText variant="caption" tone="destructive">
                {t.settings.googleTasksScopeWarning}
              </AppText>
              <AppButton
                label={t.settings.googleTasksGrantButton}
                size="xs"
                variant="destructive"
                onPress={() => void grantMobileGoogleTasksAccess()}
              />
            </Stack>
          </Surface>
        </Stack>
      ) : null}

      {isLoadingLists && mappings.length === 0 ? (
        <Row align="center" justify="center" className="py-2">
          <AppSpinner />
        </Row>
      ) : null}

      {!isLoadingLists && !isScopeRequired && mappings.length === 0 ? (
        <AppText variant="caption" tone="muted" className="px-4">
          {t.settings.googleTasksEmptyLists}
        </AppText>
      ) : null}

      <Stack>
        {mappings.map((mapping, idx) => (
          <React.Fragment key={mapping.googleTaskListId}>
            {idx > 0 ? <Divider inset="md" /> : null}
            <Stack className="px-4 py-2.5 gap-1.5">
              <Row align="center" justify="between" gap="sm">
                <Row align="center" gap="xs" className="flex-1">
                  <AppIcon
                    name="list-todo"
                    size="sm"
                    tone={mapping.isEnabled ? 'primary' : 'muted'}
                  />
                  <AppText variant="body" weight="medium" className="flex-1" numberOfLines={1}>
                    {mapping.googleTaskListTitle}
                  </AppText>
                </Row>
                <AppSwitch
                  value={mapping.isEnabled}
                  isDisabled={isBusy}
                  onValueChange={(next) =>
                    void updateMobileGoogleTaskListMapping(mapping.googleTaskListId, {
                      isEnabled: next,
                    })
                  }
                />
              </Row>
              {mapping.isEnabled ? (
                <Row align="center" justify="between">
                  <Chip
                    label={t.settings.googleTasksSavingToLabel(resolveDestName(mapping))}
                    icon={mapping.targetType === 'project' ? 'folder' : 'inbox'}
                    isSelected
                    onPress={() => setPickerListId(mapping.googleTaskListId)}
                  />
                </Row>
              ) : null}
            </Stack>
          </React.Fragment>
        ))}
      </Stack>

      <Stack className="px-4 gap-2">
        <AppButton
          label={t.settings.googleTasksSyncNow}
          icon="refresh-cw"
          variant="softPrimary"
          size="sm"
          isLoading={isBusy}
          isDisabled={isBusy || !hasEnabled}
          onPress={async () => {
            await refreshMobileGoogleTaskLists();
            await syncMobileGoogleTasksNow({ forceFullSync: true });
          }}
        />

        {lastSyncedAt ? (
          <AppText variant="caption" tone="muted">
            {t.settings.lastSyncedLabel(new Date(lastSyncedAt).toLocaleTimeString(intlLocale))}
          </AppText>
        ) : null}

        {syncError ? (
          <AppText variant="caption" tone="destructive">
            {syncError}
          </AppText>
        ) : null}
      </Stack>

      <DestinationPickerModal
        activeMapping={activeMapping}
        projects={activeProjects}
        onClose={() => setPickerListId(null)}
      />
    </Stack>
  );
};
