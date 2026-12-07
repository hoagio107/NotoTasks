import React, { useState } from 'react';
import type { Project } from '@notoplus/tasks';
import {
  BottomSheetModal,
  ColorSwatch,
  ConfirmDialog,
  Divider,
  EmptyState,
  IconButton,
  ListItem,
  Row,
  Stack,
} from '@/components/ui';
import { resolveProjectColor } from '@/constants/theme';
import { useAppStrings } from '@/i18n';

export interface ArchivedProjectsSheetProps {
  isVisible: boolean;
  archivedProjects: Project[];
  onClose: () => void;
  onUnarchive: (projectId: string) => void;
  onDelete: (projectId: string) => void;
}

export const ArchivedProjectsSheet: React.FC<ArchivedProjectsSheetProps> = ({
  isVisible,
  archivedProjects,
  onClose,
  onUnarchive,
  onDelete,
}) => {
  const t = useAppStrings();
  const [deletingProjectId, setDeletingProjectId] = useState<string | null>(null);

  return (
    <>
      <BottomSheetModal
        isVisible={isVisible}
        onClose={onClose}
        title={t.projects.archivedTitle}
        isScrollable
        heightPreset="half"
      >
        {archivedProjects.length === 0 ? (
          <EmptyState icon="archive" title={t.projects.emptyArchivedTitle} />
        ) : (
          <Stack className="py-1">
            {archivedProjects.map((project, idx) => (
              <React.Fragment key={project.id}>
                {idx > 0 ? <Divider inset="md" /> : null}
                <ListItem
                  title={project.name}
                  leftNode={<ColorSwatch customColor={resolveProjectColor(project.colorClass)} size="md" />}
                  rightNode={
                    <Row gap="xs">
                      <IconButton
                        icon="archive-restore"
                        size="sm"
                        iconSize="sm"
                        accessibilityLabel={t.projects.unarchiveAction}
                        onPress={() => onUnarchive(project.id)}
                      />
                      <IconButton
                        icon="trash"
                        size="sm"
                        iconSize="sm"
                        tone="destructive"
                        accessibilityLabel={t.common.delete}
                        onPress={() => setDeletingProjectId(project.id)}
                      />
                    </Row>
                  }
                />
              </React.Fragment>
            ))}
          </Stack>
        )}
      </BottomSheetModal>

      <ConfirmDialog
        isVisible={Boolean(deletingProjectId)}
        title={t.projects.deleteConfirmTitle}
        message={t.projects.deleteConfirmMessage}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onCancel={() => setDeletingProjectId(null)}
        onConfirm={() => {
          if (deletingProjectId) onDelete(deletingProjectId);
          setDeletingProjectId(null);
        }}
      />
    </>
  );
};

