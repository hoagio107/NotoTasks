import React, { useMemo, useState } from 'react';
import { useNotesStore } from '@notoplus/notes';
import {
  AppList,
  AppText,
  ConfirmDialog,
  Divider,
  EmptyState,
  IconButton,
  Row,
  Screen,
  Stack,
} from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { useMobileLocale } from '@/i18n';

export interface NotesTrashScreenProps {
  onBack?: () => void;
}

export const NotesTrashScreen: React.FC<NotesTrashScreenProps> = ({ onBack }) => {
  const { intlLocale, t } = useMobileLocale();
  const notes = useNotesStore((s) => s.notes);
  const restoreNote = useNotesStore((s) => s.restoreNote);
  const permanentlyDeleteNote = useNotesStore((s) => s.permanentlyDeleteNote);
  const emptyTrash = useNotesStore((s) => s.emptyTrash);

  const [isConfirmEmptyOpen, setIsConfirmEmptyOpen] = useState(false);

  const trashedNotes = useMemo(
    () => notes.filter((n) => n.isTrashed).sort((a, b) => b.updatedAt - a.updatedAt),
    [notes],
  );

  return (
    <Screen>
      <WorkspaceSubHeader
        title={t.notes.trash.title}
        onBack={onBack}
        rightNode={
          trashedNotes.length > 0 ? (
            <IconButton
              icon="trash"
              size="sm"
              iconSize="sm"
              variant="softDestructive"
              tone="destructive"
              accessibilityLabel={t.notes.trash.emptyAction}
              onPress={() => setIsConfirmEmptyOpen(true)}
            />
          ) : undefined
        }
      />

      {trashedNotes.length === 0 ? (
        <EmptyState
          icon="trash"
          title={t.notes.trash.emptyTitle}
          subtitle={t.notes.trash.emptySubtitle}
        />
      ) : (
        <AppList
          data={trashedNotes}
          keyExtractor={(item) => item.id}
          ItemSeparatorComponent={() => <Divider inset="md" />}
          renderItem={({ item }) => (
            <Row justify="between" gap="sm" className="px-4 py-3">
              <Stack gap="none" isFlex>
                <AppText variant="body" weight="semibold" numberOfLines={1}>
                  {item.title || t.notes.untitled}
                </AppText>
                <AppText variant="caption" tone="muted">
                  {new Date(item.updatedAt).toLocaleDateString(intlLocale)}
                </AppText>
              </Stack>
              <Row gap="xs">
                <IconButton
                  icon="rotate-ccw"
                  size="sm"
                  iconSize="sm"
                  variant="softPrimary"
                  tone="primary"
                  accessibilityLabel={t.notes.noteActions.restore}
                  onPress={() => void restoreNote(item.id)}
                />
                <IconButton
                  icon="trash"
                  size="sm"
                  iconSize="sm"
                  variant="softDestructive"
                  tone="destructive"
                  accessibilityLabel={t.notes.noteActions.deleteForever}
                  onPress={() => void permanentlyDeleteNote(item.id)}
                />
              </Row>
            </Row>
          )}
        />
      )}

      <ConfirmDialog
        isVisible={isConfirmEmptyOpen}
        title={t.notes.trash.emptyConfirmTitle}
        message={t.notes.trash.emptyConfirmMessage}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onConfirm={() => {
          setIsConfirmEmptyOpen(false);
          void emptyTrash();
        }}
        onCancel={() => setIsConfirmEmptyOpen(false)}
      />
    </Screen>
  );
};
