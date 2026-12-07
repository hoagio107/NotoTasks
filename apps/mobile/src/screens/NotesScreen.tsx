import React, { useMemo, useState } from 'react';
import { useNotesStore, type NoteMetadata } from '@notoplus/notes';
import { AppSpinner, Fab, Screen, Stack } from '@/components/ui';
import { NoteRightInspectorDrawer } from '@/components/notes/NoteRightInspectorDrawer';
import { NotesAllDocsView, type NotesFilterMode } from '@/components/notes/NotesAllDocsView';
import { NoteWorkspaceView } from '@/components/notes/NoteWorkspaceView';
import { QuickSwitcherModal } from '@/components/notes/QuickSwitcherModal';
import { VaultFileTreeDrawer } from '@/components/notes/VaultFileTreeDrawer';
import { useAppStrings } from '@/i18n';

export interface NotesScreenProps {
  onOpenDiary: () => void;
  onOpenGraph: () => void;
  onOpenTrash: () => void;
}

function filterVisibleNotes(
  notes: ReadonlyArray<NoteMetadata>,
  filterMode: NotesFilterMode,
  selectedFolder: string | null,
  selectedTag: string | null,
): NoteMetadata[] {
  return notes
    .filter((n) => {
      if (n.isTrashed || n.isTemplate) return false;
      if (filterMode === 'favorites' && !n.isFavorite) return false;
      if (selectedFolder && n.notebookId !== selectedFolder && !n.notebookId.startsWith(`${selectedFolder}/`)) {
        return false;
      }
      if (selectedTag) {
        const allTags = [...(n.tags ?? []), ...(n.inlineTags ?? [])].map((tg) => tg.toLowerCase());
        if (!allTags.includes(selectedTag.toLowerCase())) return false;
      }
      return true;
    })
    .sort((a, b) => b.updatedAt - a.updatedAt);
}

export const NotesScreen: React.FC<NotesScreenProps> = ({
  onOpenDiary,
  onOpenGraph,
  onOpenTrash,
}) => {
  const t = useAppStrings();
  const isInitialized = useNotesStore((s) => s.isInitialized);
  const isScanning = useNotesStore((s) => s.isScanning);
  const notes = useNotesStore((s) => s.notes);
  const activeNoteId = useNotesStore((s) => s.activeNoteId);
  const activeBlocks = useNotesStore((s) => s.activeBlocks);
  const isActiveNoteLoading = useNotesStore((s) => s.isActiveNoteLoading);
  const openNote = useNotesStore((s) => s.openNote);
  const closeActiveNote = useNotesStore((s) => s.closeActiveNote);
  const createNote = useNotesStore((s) => s.createNote);
  const rescanVault = useNotesStore((s) => s.rescanVault);

  const [filterMode, setFilterMode] = useState<NotesFilterMode>('all');
  const [selectedFolder, setSelectedFolder] = useState<string | null>(null);
  const [selectedTag, setSelectedTag] = useState<string | null>(null);
  const [isLeftDrawerOpen, setIsLeftDrawerOpen] = useState(false);
  const [isRightDrawerOpen, setIsRightDrawerOpen] = useState(false);
  const [isQuickSwitcherOpen, setIsQuickSwitcherOpen] = useState(false);

  const activeNote = useMemo(
    () => (activeNoteId ? notes.find((n) => n.id === activeNoteId && !n.isTrashed) ?? null : null),
    [notes, activeNoteId],
  );
  const visibleNotes = useMemo(
    () => filterVisibleNotes(notes, filterMode, selectedFolder, selectedTag),
    [notes, filterMode, selectedFolder, selectedTag],
  );

  const handleOpenWikiLink = async (targetId: string, title: string) => {
    const byId = targetId ? notes.find((n) => n.id === targetId && !n.isTrashed) : undefined;
    if (byId) { await openNote(byId.id); return; }
    const byTitle = notes.find((n) => !n.isTrashed && n.title.trim().toLowerCase() === title.trim().toLowerCase());
    if (byTitle) { await openNote(byTitle.id); return; }
    if (title.trim()) await createNote(selectedFolder ?? 'default', title.trim());
  };

  if (!isInitialized) {
    return (
      <Screen>
        <Stack isFlex className="items-center justify-center">
          <AppSpinner size="large" />
        </Stack>
      </Screen>
    );
  }

  return (
    <Screen isKeyboardAvoiding>
      {activeNote ? (
        <NoteWorkspaceView
          note={activeNote}
          initialBlocks={activeBlocks}
          isLoading={isActiveNoteLoading}
          onOpenVaultDrawer={() => setIsLeftDrawerOpen(true)}
          onOpenQuickSwitcher={() => setIsQuickSwitcherOpen(true)}
          onOpenInspector={() => setIsRightDrawerOpen(true)}
          onBackToAllNotes={closeActiveNote}
          onSelectWikiLink={(id, title) => void handleOpenWikiLink(id, title)}
          onSelectTag={(tag) => { closeActiveNote(); setSelectedTag(tag); }}
        />
      ) : (
        <>
          <NotesAllDocsView
            notes={visibleNotes}
            filterMode={filterMode}
            selectedFolder={selectedFolder}
            selectedTag={selectedTag}
            isScanning={isScanning}
            onChangeFilterMode={setFilterMode}
            onClearFolder={() => setSelectedFolder(null)}
            onClearTag={() => setSelectedTag(null)}
            onOpenVaultDrawer={() => setIsLeftDrawerOpen(true)}
            onOpenQuickSwitcher={() => setIsQuickSwitcherOpen(true)}
            onOpenGraph={onOpenGraph}
            onRescan={() => void rescanVault()}
            onSelectNote={(id) => void openNote(id)}
          />
          <Fab accessibilityLabel={t.notes.newNote} onPress={() => void createNote(selectedFolder ?? 'default')} />
        </>
      )}

      <VaultFileTreeDrawer
        isVisible={isLeftDrawerOpen}
        activeNoteId={activeNote?.id ?? null}
        selectedFolder={selectedFolder}
        selectedTag={selectedTag}
        onClose={() => setIsLeftDrawerOpen(false)}
        onSelectNote={(id) => void openNote(id)}
        onSelectAllNotes={() => { closeActiveNote(); setFilterMode('all'); setSelectedFolder(null); setSelectedTag(null); }}
        onSelectFavorites={() => { closeActiveNote(); setFilterMode('favorites'); setSelectedFolder(null); setSelectedTag(null); }}
        onSelectFolder={(folder) => { closeActiveNote(); setSelectedFolder(folder); }}
        onSelectTag={(tag) => { closeActiveNote(); setSelectedTag(tag); }}
        onOpenDiary={onOpenDiary}
        onOpenGraph={onOpenGraph}
        onOpenTrash={onOpenTrash}
      />
      <NoteRightInspectorDrawer
        isVisible={isRightDrawerOpen}
        note={activeNote}
        blocks={activeBlocks}
        onClose={() => setIsRightDrawerOpen(false)}
        onSelectNote={(id) => void openNote(id)}
        onOpenFullGraph={onOpenGraph}
      />
      <QuickSwitcherModal
        isVisible={isQuickSwitcherOpen}
        onSelectNote={(id) => void openNote(id)}
        onCreateFromQuery={(title) => void createNote(selectedFolder ?? 'default', title)}
        onClose={() => setIsQuickSwitcherOpen(false)}
      />
    </Screen>
  );
};
