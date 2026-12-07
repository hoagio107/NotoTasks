import React, { useEffect, useRef, useState } from 'react';
import { useNotesStore, type MobileBlockItem, type NoteMetadata } from '@notoplus/notes';
import {
  AppInput,
  AppScrollView,
  AppSpinner,
  AppText,
  Box,
  Divider,
  IconButton,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';
import { NoteBlockEditor } from './NoteBlockEditor';
import { NoteBlockRenderer } from './NoteBlockRenderer';

const AUTO_SAVE_DEBOUNCE_MS = 600;

export interface NoteWorkspaceViewProps {
  note: NoteMetadata;
  initialBlocks: ReadonlyArray<MobileBlockItem>;
  isLoading: boolean;
  onOpenVaultDrawer: () => void;
  onOpenQuickSwitcher: () => void;
  onOpenInspector: () => void;
  onBackToAllNotes: () => void;
  onSelectWikiLink: (noteId: string, title: string) => void;
  onSelectTag: (tag: string) => void;
}

const NoteWorkspaceHeader: React.FC<{
  folderLabel: string;
  canEdit: boolean;
  isShowingEditor: boolean;
  onOpenVaultDrawer: () => void;
  onBack: () => void;
  onOpenQuickSwitcher: () => void;
  onToggleEdit: () => void;
  onOpenInspector: () => void;
}> = ({
  folderLabel,
  canEdit,
  isShowingEditor,
  onOpenVaultDrawer,
  onBack,
  onOpenQuickSwitcher,
  onToggleEdit,
  onOpenInspector,
}) => {
  const t = useAppStrings();
  return (
    <Surface variant="transparent" radius="none" className="px-3 pt-2.5 pb-1.5">
      <Row justify="between" gap="xs">
        <Row gap="xs" isFlex>
          <IconButton icon="panel-left" size="sm" iconSize="sm" accessibilityLabel={t.notes.openVaultDrawerA11y} onPress={onOpenVaultDrawer} />
          <IconButton icon="chevron-left" size="sm" iconSize="sm" accessibilityLabel={t.common.back} onPress={onBack} />
          <AppText variant="caption" tone="muted" isFlex numberOfLines={1}>
            {folderLabel}
          </AppText>
        </Row>
        <Row gap="xs">
          <IconButton icon="search" size="sm" iconSize="sm" accessibilityLabel={t.notes.quickSwitcherA11y} onPress={onOpenQuickSwitcher} />
          {canEdit ? (
            <IconButton
              icon={isShowingEditor ? 'eye' : 'edit'}
              size="sm"
              iconSize="sm"
              variant={isShowingEditor ? 'softPrimary' : 'ghost'}
              tone={isShowingEditor ? 'primary' : 'default'}
              accessibilityLabel={isShowingEditor ? t.notes.readModeA11y : t.notes.editModeA11y}
              onPress={onToggleEdit}
            />
          ) : (
            <IconButton icon="lock" size="sm" iconSize="sm" tone="muted" isDisabled />
          )}
          <IconButton icon="panel-right" size="sm" iconSize="sm" accessibilityLabel={t.notes.openInspectorA11y} onPress={onOpenInspector} />
        </Row>
      </Row>
    </Surface>
  );
};

export const NoteWorkspaceView: React.FC<NoteWorkspaceViewProps> = ({
  note,
  initialBlocks,
  isLoading,
  onOpenVaultDrawer,
  onOpenQuickSwitcher,
  onOpenInspector,
  onBackToAllNotes,
  onSelectWikiLink,
  onSelectTag,
}) => {
  const t = useAppStrings();
  const saveActiveNoteBlocks = useNotesStore((s) => s.saveActiveNoteBlocks);
  const updateNoteMetadata = useNotesStore((s) => s.updateNoteMetadata);

  const [isEditing, setIsEditing] = useState(false);
  const [titleDraft, setTitleDraft] = useState(note.title);
  const [blocksDraft, setBlocksDraft] = useState<MobileBlockItem[]>([...initialBlocks]);
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const titleTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    setTitleDraft(note.title);
    setBlocksDraft([...initialBlocks]);
    setIsEditing(false);
    return () => {
      if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
      if (titleTimerRef.current) clearTimeout(titleTimerRef.current);
    };
  }, [note.id, initialBlocks, note.title]);

  const scheduleBlockSave = (nextBlocks: MobileBlockItem[]) => {
    setBlocksDraft(nextBlocks);
    if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
    saveTimerRef.current = setTimeout(() => void saveActiveNoteBlocks(nextBlocks), AUTO_SAVE_DEBOUNCE_MS);
  };

  const handleTitleChange = (nextTitle: string) => {
    setTitleDraft(nextTitle);
    if (titleTimerRef.current) clearTimeout(titleTimerRef.current);
    titleTimerRef.current = setTimeout(
      () => void updateNoteMetadata(note.id, { title: nextTitle.trim() || t.notes.untitled }),
      AUTO_SAVE_DEBOUNCE_MS,
    );
  };

  const handleToggleChecklistInReadMode = (blockId: string) => {
    if (note.isLocked) return;
    const next = blocksDraft.map((b) =>
      b.id === blockId ? { ...b, isChecked: !b.isChecked, isDirty: true } : b,
    );
    setBlocksDraft(next);
    void saveActiveNoteBlocks(next);
  };

  const canEdit = !note.isLocked;
  const isShowingEditor = isEditing && canEdit;

  return (
    <Stack isFlex>
      <NoteWorkspaceHeader
        folderLabel={note.notebookId === 'default' ? t.notes.rootFolder : note.notebookId}
        canEdit={canEdit}
        isShowingEditor={isShowingEditor}
        onOpenVaultDrawer={onOpenVaultDrawer}
        onBack={onBackToAllNotes}
        onOpenQuickSwitcher={onOpenQuickSwitcher}
        onToggleEdit={() => setIsEditing((prev) => !prev)}
        onOpenInspector={onOpenInspector}
      />
      <Divider />
      {isLoading ? (
        <Stack isFlex className="items-center justify-center">
          <AppSpinner size="large" />
        </Stack>
      ) : (
        <AppScrollView contentContainerClassName="px-4 pt-4 pb-24">
          <Stack gap="md">
            {isShowingEditor ? (
              <AppInput value={titleDraft} onChangeText={handleTitleChange} placeholder={t.notes.noteTitlePlaceholder} size="lg" variant="plain" />
            ) : (
              <AppText variant="title" weight="bold">{titleDraft || t.notes.untitled}</AppText>
            )}
            <Box>
              {isShowingEditor ? (
                <NoteBlockEditor noteId={note.id} blocks={blocksDraft} onChangeBlocks={scheduleBlockSave} />
              ) : (
                <NoteBlockRenderer
                  blocks={blocksDraft}
                  onToggleChecklist={handleToggleChecklistInReadMode}
                  onPressWikiLink={onSelectWikiLink}
                  onPressTag={onSelectTag}
                />
              )}
            </Box>
          </Stack>
        </AppScrollView>
      )}
    </Stack>
  );
};
