import React, { useMemo, useState } from 'react';
import type { Project } from '@notoplus/tasks';
import {
  AppButton,
  AppIcon,
  AppText,
  BottomSheetModal,
  ConfirmDialog,
  MoreMenuButton,
  PressableRow,
  ProgressBar,
  Row,
  Stack,
  type ActionMenuOption,
} from '@/components/ui';
import { resolveProjectColor } from '@/constants/theme';
import { useAppStrings } from '@/i18n';
import { resolveProjectIcon } from './MobileProjectFormModal';

export function computeProjectTaskCounts(
  tasks: ReadonlyArray<{
    cancelled?: boolean;
    parentId?: string;
    projectId?: string;
    completed: boolean;
  }>,
): Map<string, { completed: number; total: number }> {
  const map = new Map<string, { completed: number; total: number }>();
  for (const task of tasks) {
    if (task.cancelled || task.parentId || !task.projectId) continue;
    const cur = map.get(task.projectId) ?? { completed: 0, total: 0 };
    cur.total += 1;
    if (task.completed) cur.completed += 1;
    map.set(task.projectId, cur);
  }
  return map;
}

export interface ProjectListCardProps {
  project: Project;
  completedCount: number;
  totalCount: number;
  canMoveUp: boolean;
  canMoveDown: boolean;
  onOpenProject: () => void;
  onEditProject: () => void;
  onMoveUp: () => void;
  onMoveDown: () => void;
  onArchiveProject: (shouldCompletePendingTasks: boolean) => void;
  onDeleteProject: () => void;
}

export const ProjectListCard: React.FC<ProjectListCardProps> = ({
  project,
  completedCount,
  totalCount,
  canMoveUp,
  canMoveDown,
  onOpenProject,
  onEditProject,
  onMoveUp,
  onMoveDown,
  onArchiveProject,
  onDeleteProject,
}) => {
  const t = useAppStrings();
  const [isArchiveSheetVisible, setIsArchiveSheetVisible] = useState(false);
  const [isDeleteConfirmVisible, setIsDeleteConfirmVisible] = useState(false);

  const hexColor = resolveProjectColor(project.colorClass);
  const iconName = resolveProjectIcon(project.icon);
  const progress = totalCount > 0 ? completedCount / totalCount : 0;

  const menuOptions = useMemo<ActionMenuOption[]>(() => {
    const items: ActionMenuOption[] = [];
    if (canMoveUp) {
      items.push({ id: 'move-up', label: t.common.moveUp, icon: 'arrow-up', onPress: onMoveUp });
    }
    if (canMoveDown) {
      items.push({ id: 'move-down', label: t.common.moveDown, icon: 'arrow-down', onPress: onMoveDown });
    }
    items.push(
      { id: 'edit', label: t.common.edit, icon: 'edit', onPress: onEditProject },
      {
        id: 'archive',
        label: t.projects.archiveAction,
        icon: 'archive',
        onPress: () => setIsArchiveSheetVisible(true),
      },
      {
        id: 'delete',
        label: t.common.delete,
        icon: 'trash',
        isDestructive: true,
        onPress: () => setIsDeleteConfirmVisible(true),
      },
    );
    return items;
  }, [
    canMoveDown,
    canMoveUp,
    onEditProject,
    onMoveDown,
    onMoveUp,
    t.common.delete,
    t.common.edit,
    t.common.moveDown,
    t.common.moveUp,
    t.projects.archiveAction,
  ]);

  return (
    <>
      <Stack className="px-4 py-3 gap-2">
        <Row justify="between" gap="sm">
          <PressableRow onPress={onOpenProject} className="flex-1 py-0.5">
            <Row gap="sm" isFlex>
              <AppIcon name={iconName} size="md" customColor={hexColor} />
              <Stack isFlex className="gap-0.5">
                <AppText variant="subheading" weight="semibold" numberOfLines={1}>
                  {project.name}
                </AppText>
                <AppText variant="caption" tone="muted">
                  {t.projects.progressLabel(completedCount, totalCount)}
                </AppText>
              </Stack>
            </Row>
          </PressableRow>

          <MoreMenuButton
            options={menuOptions}
            menuTitle={project.name}
            accessibilityLabel={t.common.moreOptionsA11y}
            size="sm"
            iconSize="sm"
            variant="ghost"
          />
        </Row>

        <ProgressBar
          progress={progress}
          tone={progress >= 1 && totalCount > 0 ? 'success' : 'info'}
        />
      </Stack>

      <BottomSheetModal
        isVisible={isArchiveSheetVisible}
        onClose={() => setIsArchiveSheetVisible(false)}
        title={t.projects.archiveConfirmTitle}
      >
        <Stack gap="md" className="p-4">
          <AppText variant="body" tone="muted">
            {t.projects.archiveConfirmMessage}
          </AppText>
          <Stack gap="sm">
            <AppButton
              label={t.projects.archiveCompleteAll}
              variant="primary"
              icon="check-circle"
              onPress={() => {
                setIsArchiveSheetVisible(false);
                onArchiveProject(true);
              }}
            />
            <AppButton
              label={t.projects.archiveKeepTasks}
              variant="secondary"
              icon="archive"
              onPress={() => {
                setIsArchiveSheetVisible(false);
                onArchiveProject(false);
              }}
            />
          </Stack>
        </Stack>
      </BottomSheetModal>

      <ConfirmDialog
        isVisible={isDeleteConfirmVisible}
        title={t.projects.deleteConfirmTitle}
        message={t.projects.deleteConfirmMessage}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onCancel={() => setIsDeleteConfirmVisible(false)}
        onConfirm={() => {
          setIsDeleteConfirmVisible(false);
          onDeleteProject();
        }}
      />
    </>
  );
};
