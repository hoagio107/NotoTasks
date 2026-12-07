import React, { useEffect, useRef, useState } from 'react';
import {
  useDiaryStore,
  type DiaryMetadata,
  type MobileBlockItem,
} from '@notoplus/notes';
import {
  AppInput,
  AppScrollView,
  AppText,
  Badge,
  Box,
  ConfirmDialog,
  Divider,
  IconButton,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { NoteBlockEditor } from '@/components/notes/NoteBlockEditor';
import { NoteBlockRenderer } from '@/components/notes/NoteBlockRenderer';
import { useMobileLocale } from '@/i18n';

const DIARY_AUTOSAVE_MS = 600;

export interface DiaryEntryEditorViewProps {
  diary: DiaryMetadata;
  initialBlocks: ReadonlyArray<MobileBlockItem>;
  onBack: () => void;
}

export const DiaryEntryEditorView: React.FC<DiaryEntryEditorViewProps> = ({
  diary,
  initialBlocks,
  onBack,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const updateDiaryMeta = useDiaryStore((s) => s.updateDiaryMeta);
  const saveActiveDiaryBlocks = useDiaryStore((s) => s.saveActiveDiaryBlocks);
  const deleteDiary = useDiaryStore((s) => s.deleteDiary);

  const [isEditing, setIsEditing] = useState(true);
  const [titleDraft, setTitleDraft] = useState(diary.title);
  const [blocksDraft, setBlocksDraft] = useState<MobileBlockItem[]>([...initialBlocks]);
  const [isDeleteConfirmOpen, setIsDeleteConfirmOpen] = useState(false);
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    setTitleDraft(diary.title);
    setBlocksDraft([...initialBlocks]);
    return () => {
      if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
    };
  }, [diary.id, diary.title, initialBlocks]);

  const scheduleSave = (next: MobileBlockItem[]) => {
    setBlocksDraft(next);
    if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
    saveTimerRef.current = setTimeout(() => {
      void saveActiveDiaryBlocks(next);
    }, DIARY_AUTOSAVE_MS);
  };

  const emotionLabel = t.notes.diary.emotions[diary.emotion] ?? diary.emotion;
  const dateStr = new Date(diary.createdAt).toLocaleDateString(intlLocale, {
    weekday: 'short',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  });

  return (
    <Stack isFlex>
      <Surface variant="transparent" radius="none" className="px-3 pt-2.5 pb-1.5">
        <Row justify="between" gap="xs">
          <Row gap="xs" isFlex>
            <IconButton icon="chevron-left" size="sm" iconSize="sm" onPress={onBack} />
            <AppText variant="caption" tone="muted" isFlex numberOfLines={1}>
              {dateStr}
            </AppText>
          </Row>
          <Row gap="xs">
            <IconButton
              icon={isEditing ? 'eye' : 'edit'}
              size="sm"
              iconSize="sm"
              variant={isEditing ? 'softPrimary' : 'ghost'}
              tone={isEditing ? 'primary' : 'default'}
              onPress={() => setIsEditing((prev) => !prev)}
            />
            <IconButton
              icon="trash"
              size="sm"
              iconSize="sm"
              tone="destructive"
              onPress={() => setIsDeleteConfirmOpen(true)}
            />
          </Row>
        </Row>
      </Surface>

      <Divider />

      <AppScrollView contentContainerClassName="px-4 pt-4 pb-24">
        <Stack gap="md">
          <Row gap="xs">
            <Badge label={emotionLabel} tone="info" size="xs" icon="smile" />
          </Row>

          {isEditing ? (
            <AppInput
              value={titleDraft}
              onChangeText={(txt) => {
                setTitleDraft(txt);
                void updateDiaryMeta(diary.id, { title: txt.trim() || t.notes.untitled });
              }}
              placeholder={t.notes.diary.titlePlaceholder}
              size="lg"
              variant="plain"
            />
          ) : (
            <AppText variant="title" weight="bold">
              {titleDraft}
            </AppText>
          )}

          <Box>
            {isEditing ? (
              <NoteBlockEditor blocks={blocksDraft} onChangeBlocks={scheduleSave} />
            ) : (
              <NoteBlockRenderer blocks={blocksDraft} />
            )}
          </Box>
        </Stack>
      </AppScrollView>

      <ConfirmDialog
        isVisible={isDeleteConfirmOpen}
        title={t.notes.diary.deleteConfirmTitle}
        message={t.notes.diary.deleteConfirmMessage}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onConfirm={() => {
          setIsDeleteConfirmOpen(false);
          void deleteDiary(diary.id).then(onBack);
        }}
        onCancel={() => setIsDeleteConfirmOpen(false)}
      />
    </Stack>
  );
};
