import React, { useEffect, useMemo, useState } from 'react';
import { useNotesStore } from '@notoplus/notes';
import {
  AppInput,
  BottomSheetModal,
  Box,
  Divider,
  EmptyState,
  ListItem,
  ModalActionFooter,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';
import { collectAllFolderPaths } from './noteInlineMapper';

export interface FolderPickerModalProps {
  isVisible: boolean;
  currentNotebookId?: string;
  onSelect: (notebookId: string) => void;
  onClose: () => void;
}

export const FolderPickerModal: React.FC<FolderPickerModalProps> = ({
  isVisible,
  currentNotebookId = 'default',
  onSelect,
  onClose,
}) => {
  const t = useAppStrings();
  const folderTree = useNotesStore((s) => s.folderTree);
  const folders = useMemo(() => collectAllFolderPaths(folderTree), [folderTree]);

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.notes.moveToFolderTitle}
      isScrollable
      heightPreset="half"
    >
      <Stack className="py-1">
        <ListItem
          title={t.notes.rootFolder}
          leftIcon="inbox"
          leftIconTone="muted"
          isSelected={currentNotebookId === 'default' || !currentNotebookId}
          onPress={() => {
            onSelect('default');
            onClose();
          }}
        />
        {folders.map((folderPath) => (
          <React.Fragment key={folderPath}>
            <Divider inset="md" />
            <ListItem
              title={folderPath}
              leftIcon="folder"
              leftIconTone="primary"
              isSelected={currentNotebookId === folderPath}
              onPress={() => {
                onSelect(folderPath);
                onClose();
              }}
            />
          </React.Fragment>
        ))}
      </Stack>
    </BottomSheetModal>
  );
};

export interface WikiLinkPickerModalProps {
  isVisible: boolean;
  excludeNoteId?: string;
  onSelectNote: (noteId: string, title: string) => void;
  onClose: () => void;
}

export const WikiLinkPickerModal: React.FC<WikiLinkPickerModalProps> = ({
  isVisible,
  excludeNoteId,
  onSelectNote,
  onClose,
}) => {
  const t = useAppStrings();
  const notes = useNotesStore((s) => s.notes);
  const [query, setQuery] = useState('');

  useEffect(() => {
    if (isVisible) setQuery('');
  }, [isVisible]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return notes
      .filter((n) => !n.isTrashed && !n.isTemplate && n.id !== excludeNoteId)
      .filter((n) => !q || n.title.toLowerCase().includes(q))
      .sort((a, b) => b.updatedAt - a.updatedAt)
      .slice(0, 30);
  }, [notes, excludeNoteId, query]);

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.notes.insertWikiLinkTitle}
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
        {filtered.length === 0 ? (
          <EmptyState icon="link" title={t.notes.noSearchResults} />
        ) : (
          filtered.map((note, idx) => (
            <React.Fragment key={note.id}>
              {idx > 0 ? <Divider inset="md" /> : null}
              <ListItem
                title={note.title || t.notes.untitled}
                subtitle={note.notebookId === 'default' ? t.notes.rootFolder : note.notebookId}
                leftIcon="file-text"
                leftIconTone="primary"
                onPress={() => {
                  onSelectNote(note.id, note.title || t.notes.untitled);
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

export interface FolderNameModalProps {
  isVisible: boolean;
  title: string;
  initialValue?: string;
  onConfirm: (name: string) => void;
  onClose: () => void;
}

export const FolderNameModal: React.FC<FolderNameModalProps> = ({
  isVisible,
  title,
  initialValue = '',
  onConfirm,
  onClose,
}) => {
  const t = useAppStrings();
  const [name, setName] = useState(initialValue);

  useEffect(() => {
    if (isVisible) setName(initialValue);
  }, [isVisible, initialValue]);

  const canSave = Boolean(name.trim());
  const handleSave = () => {
    if (!canSave) return;
    onConfirm(name.trim());
    onClose();
  };

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={title}
      showCloseButton={false}
      footer={
        <ModalActionFooter
          cancelLabel={t.common.cancel}
          confirmLabel={t.common.save}
          isConfirmDisabled={!canSave}
          onCancel={onClose}
          onConfirm={handleSave}
        />
      }
    >
      <Box className="p-4">
        <AppInput
          value={name}
          onChangeText={setName}
          placeholder={t.notes.folderNamePlaceholder}
          variant="filled"
          isAutoFocus
          onSubmitEditing={handleSave}
        />
      </Box>
    </BottomSheetModal>
  );
};
