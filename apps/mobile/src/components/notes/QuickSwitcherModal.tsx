import React, { useEffect, useMemo, useState } from 'react';
import { useNotesStore } from '@notoplus/notes';
import {
  AppInput,
  BottomSheetModal,
  Box,
  Divider,
  EmptyState,
  ListItem,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

export interface QuickSwitcherModalProps {
  isVisible: boolean;
  onSelectNote: (noteId: string) => void;
  onCreateFromQuery: (title: string) => void;
  onClose: () => void;
}

export const QuickSwitcherModal: React.FC<QuickSwitcherModalProps> = ({
  isVisible,
  onSelectNote,
  onCreateFromQuery,
  onClose,
}) => {
  const t = useAppStrings();
  const searchNotes = useNotesStore((s) => s.searchNotes);
  const ensureSearchPlainTextLoaded = useNotesStore((s) => s.ensureSearchPlainTextLoaded);
  const notes = useNotesStore((s) => s.notes);
  const plainTextById = useNotesStore((s) => s.plainTextById);
  const [query, setQuery] = useState('');

  useEffect(() => {
    if (isVisible) {
      setQuery('');
      void ensureSearchPlainTextLoaded();
    }
  }, [isVisible, ensureSearchPlainTextLoaded]);

  const hits = useMemo(
    () => searchNotes(query),
    // eslint-disable-next-line react-hooks/exhaustive-deps -- re-run search whenever notes or cached text updates
    [searchNotes, query, notes, plainTextById],
  );
  const trimmed = query.trim();

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.notes.quickSwitcherA11y}
      isScrollable
      heightPreset="tall"
    >
      <Stack>
        <Box className="px-4 py-3">
          <AppInput
            value={query}
            onChangeText={setQuery}
            placeholder={t.notes.searchPlaceholder}
            variant="filled"
            leadingIcon="search"
            isAutoFocus
            onClear={() => setQuery('')}
          />
        </Box>
        <Divider />

        {trimmed ? (
          <>
            <ListItem
              title={t.notes.createFromQuery(trimmed)}
              leftIcon="plus"
              leftIconTone="primary"
              onPress={() => {
                onCreateFromQuery(trimmed);
                onClose();
              }}
            />
            <Divider inset="md" />
          </>
        ) : null}

        {hits.length === 0 ? (
          <EmptyState icon="search" title={t.notes.noSearchResults} />
        ) : (
          hits.map((hit, idx) => (
            <React.Fragment key={hit.note.id}>
              {idx > 0 ? <Divider inset="md" /> : null}
              <ListItem
                title={hit.note.title || t.notes.untitled}
                subtitle={
                  hit.snippet ||
                  (hit.note.notebookId === 'default' ? t.notes.rootFolder : hit.note.notebookId)
                }
                leftIcon={hit.note.isFavorite ? 'star' : 'file-text'}
                leftIconTone={hit.note.isFavorite ? 'warning' : 'muted'}
                onPress={() => {
                  onSelectNote(hit.note.id);
                  onClose();
                }}
              />
            </React.Fragment>
          ))
        )}
      </Stack>
    </BottomSheetModal>
  );
};
