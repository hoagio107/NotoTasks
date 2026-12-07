import React, { useEffect, useMemo, useState } from 'react';
import { useDiaryStore } from '@notoplus/notes';
import {
  AppList,
  AppText,
  Badge,
  Divider,
  EmptyState,
  Fab,
  PressableRow,
  Row,
  Screen,
  Stack,
} from '@/components/ui';
import { DiaryEntryEditorView } from '@/components/diary/DiaryEntryEditorView';
import { NewDiaryModal } from '@/components/diary/NewDiaryModal';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { useMobileLocale } from '@/i18n';

export interface DiaryScreenProps {
  onBack?: () => void;
}

export const DiaryScreen: React.FC<DiaryScreenProps> = ({ onBack }) => {
  const { intlLocale, t } = useMobileLocale();
  const diaries = useDiaryStore((s) => s.diaries);
  const isLoaded = useDiaryStore((s) => s.isLoaded);
  const activeDiaryId = useDiaryStore((s) => s.activeDiaryId);
  const activeDiaryBlocks = useDiaryStore((s) => s.activeDiaryBlocks);
  const loadDiaries = useDiaryStore((s) => s.loadDiaries);
  const openDiary = useDiaryStore((s) => s.openDiary);
  const closeActiveDiary = useDiaryStore((s) => s.closeActiveDiary);
  const createDiary = useDiaryStore((s) => s.createDiary);

  const [isNewModalOpen, setIsNewModalOpen] = useState(false);

  useEffect(() => {
    if (!isLoaded) void loadDiaries();
  }, [isLoaded, loadDiaries]);

  const activeDiary = useMemo(
    () => (activeDiaryId ? diaries.find((d) => d.id === activeDiaryId) ?? null : null),
    [diaries, activeDiaryId],
  );

  if (activeDiary) {
    return (
      <Screen isKeyboardAvoiding>
        <DiaryEntryEditorView
          diary={activeDiary}
          initialBlocks={activeDiaryBlocks}
          onBack={closeActiveDiary}
        />
      </Screen>
    );
  }

  return (
    <Screen>
      <WorkspaceSubHeader title={t.notes.diary.title} onBack={onBack} />

      {diaries.length === 0 ? (
        <EmptyState
          icon="book-open"
          title={t.notes.diary.emptyTitle}
          subtitle={t.notes.diary.emptySubtitle}
        />
      ) : (
        <AppList
          data={diaries}
          keyExtractor={(item) => item.id}
          ItemSeparatorComponent={() => <Divider inset="md" />}
          renderItem={({ item }) => {
            const dateStr = new Date(item.createdAt).toLocaleDateString(intlLocale, {
              day: 'numeric',
              month: 'short',
              year: 'numeric',
            });
            const emotionLabel = t.notes.diary.emotions[item.emotion] ?? item.emotion;
            return (
              <PressableRow
                onPress={() => void openDiary(item.id)}
                className="px-4 py-3.5"
              >
                <Row justify="between" gap="sm">
                  <Stack gap="xs" isFlex>
                    <AppText variant="body" weight="semibold" numberOfLines={1}>
                      {item.title}
                    </AppText>
                    <AppText variant="caption" tone="muted">
                      {dateStr}
                    </AppText>
                  </Stack>
                  <Badge label={emotionLabel} tone="info" size="xs" />
                </Row>
              </PressableRow>
            );
          }}
        />
      )}

      <Fab
        accessibilityLabel={t.notes.diary.newEntry}
        onPress={() => setIsNewModalOpen(true)}
      />

      <NewDiaryModal
        isVisible={isNewModalOpen}
        onCreate={(payload) => void createDiary(payload)}
        onClose={() => setIsNewModalOpen(false)}
      />
    </Screen>
  );
};
