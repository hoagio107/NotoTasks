import React from 'react';
import type { NoteMetadata } from '@notoplus/notes';
import {
  AppIcon,
  AppList,
  AppText,
  Chip,
  Divider,
  EmptyState,
  IconButton,
  PressableRow,
  Row,
  ScrollableChipBar,
  Stack,
  Surface,
} from '@/components/ui';
import { useMobileLocale } from '@/i18n';

export type NotesFilterMode = 'all' | 'favorites';

export interface NotesAllDocsViewProps {
  notes: ReadonlyArray<NoteMetadata>;
  filterMode: NotesFilterMode;
  selectedFolder: string | null;
  selectedTag: string | null;
  isScanning: boolean;
  onChangeFilterMode: (mode: NotesFilterMode) => void;
  onClearFolder: () => void;
  onClearTag: () => void;
  onOpenVaultDrawer: () => void;
  onOpenQuickSwitcher: () => void;
  onOpenGraph: () => void;
  onRescan: () => void;
  onSelectNote: (noteId: string) => void;
}

export const NotesAllDocsView: React.FC<NotesAllDocsViewProps> = ({
  notes,
  filterMode,
  selectedFolder,
  selectedTag,
  isScanning,
  onChangeFilterMode,
  onClearFolder,
  onClearTag,
  onOpenVaultDrawer,
  onOpenQuickSwitcher,
  onOpenGraph,
  onRescan,
  onSelectNote,
}) => {
  const { intlLocale, t } = useMobileLocale();

  const headerTitle = selectedFolder
    ? selectedFolder
    : selectedTag
      ? `#${selectedTag}`
      : t.notes.title;

  return (
    <Stack isFlex>
      <Surface variant="transparent" radius="none" className="px-4 pt-3 pb-1.5">
        <Row justify="between" gap="xs">
          <Row gap="xs" isFlex>
            <IconButton
              icon="panel-left"
              size="sm"
              iconSize="sm"
              accessibilityLabel={t.notes.openVaultDrawerA11y}
              onPress={onOpenVaultDrawer}
            />
            <AppText variant="title" weight="bold" isFlex numberOfLines={1}>
              {headerTitle}
            </AppText>
          </Row>
          <Row gap="xs">
            <IconButton
              icon="search"
              size="sm"
              iconSize="sm"
              accessibilityLabel={t.notes.quickSwitcherA11y}
              onPress={onOpenQuickSwitcher}
            />
            <IconButton
              icon="git-branch"
              size="sm"
              iconSize="sm"
              accessibilityLabel={t.notes.graph.title}
              onPress={onOpenGraph}
            />
            <IconButton
              icon="refresh-cw"
              size="sm"
              iconSize="sm"
              tone={isScanning ? 'primary' : 'default'}
              accessibilityLabel={t.notes.rescanVault}
              onPress={onRescan}
            />
          </Row>
        </Row>
      </Surface>

      <ScrollableChipBar className="px-4 py-1.5">
        <Chip
          label={t.notes.allNotes}
          isSelected={filterMode === 'all' && !selectedFolder && !selectedTag}
          onPress={() => {
            onChangeFilterMode('all');
            onClearFolder();
            onClearTag();
          }}
        />
        <Chip
          label={t.notes.favorites}
          icon="star"
          isSelected={filterMode === 'favorites'}
          onPress={() => onChangeFilterMode(filterMode === 'favorites' ? 'all' : 'favorites')}
        />
        {selectedFolder ? (
          <Chip label={selectedFolder} icon="folder" isSelected onRemove={onClearFolder} />
        ) : null}
        {selectedTag ? (
          <Chip label={`#${selectedTag}`} icon="tag" isSelected onRemove={onClearTag} />
        ) : null}
      </ScrollableChipBar>

      {notes.length === 0 ? (
        <EmptyState
          icon="book-open"
          title={t.notes.emptyTitle}
          subtitle={selectedFolder ? t.notes.emptyFolderSubtitle : t.notes.emptySubtitle}
        />
      ) : (
        <AppList
          data={notes}
          keyExtractor={(item) => item.id}
          ItemSeparatorComponent={() => <Divider inset="md" />}
          renderItem={({ item }) => {
            const updatedLabel = new Date(item.updatedAt).toLocaleDateString(intlLocale, {
              day: 'numeric',
              month: 'short',
            });
            const subtitle =
              item.notebookId === 'default'
                ? updatedLabel
                : `${item.notebookId} · ${updatedLabel}`;
            return (
              <PressableRow
                onPress={() => onSelectNote(item.id)}
                className="px-4 py-3 flex-row items-center gap-3"
              >
                <AppIcon
                  name={item.isFavorite ? 'star' : 'file-text'}
                  size="sm"
                  tone={item.isFavorite ? 'warning' : 'primary'}
                />
                <Stack gap="none" isFlex>
                  <AppText variant="body" weight="semibold" numberOfLines={1}>
                    {item.title || t.notes.untitled}
                  </AppText>
                  <AppText variant="caption" tone="muted" numberOfLines={1}>
                    {subtitle}
                  </AppText>
                </Stack>
                <AppIcon name="chevron-right" size="xs" tone="muted" />
              </PressableRow>
            );
          }}
        />
      )}
    </Stack>
  );
};
