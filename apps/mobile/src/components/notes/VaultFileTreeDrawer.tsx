import React, { useMemo, useState } from 'react';
import { useNotesStore, type NoteMetadata } from '@notoplus/notes';
import {
  AppScrollView,
  AppText,
  Badge,
  Chip,
  ConfirmDialog,
  Divider,
  IconButton,
  ListItem,
  Row,
  SlideDrawer,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';
import { FolderNameModal } from './NotePickersModal';
import { VaultFolderTreeBranch } from './VaultFolderTreeBranch';

export interface VaultFileTreeDrawerProps {
  isVisible: boolean;
  activeNoteId: string | null;
  selectedFolder: string | null;
  selectedTag: string | null;
  onClose: () => void;
  onSelectNote: (noteId: string) => void;
  onSelectAllNotes: () => void;
  onSelectFavorites: () => void;
  onSelectFolder: (folderPath: string) => void;
  onSelectTag: (tag: string) => void;
  onOpenDiary: () => void;
  onOpenGraph: () => void;
  onOpenTrash: () => void;
}

function collectVaultTags(liveNotes: ReadonlyArray<NoteMetadata>): string[] {
  const set = new Set<string>();
  for (const n of liveNotes) {
    for (const tg of [...(n.tags ?? []), ...(n.inlineTags ?? [])]) {
      if (tg.trim()) set.add(tg.trim());
    }
  }
  return Array.from(set).sort((a, b) => a.localeCompare(b));
}

const DrawerShortcutsSection: React.FC<{
  trashedCount: number;
  onOpenDiary: () => void;
  onOpenGraph: () => void;
  onOpenTrash: () => void;
}> = ({ trashedCount, onOpenDiary, onOpenGraph, onOpenTrash }) => {
  const t = useAppStrings();
  return (
    <Stack className="py-1">
      <ListItem title={t.notes.diary.title} leftIcon="book-open" leftIconTone="info" onPress={onOpenDiary} />
      <ListItem title={t.notes.graph.title} leftIcon="git-branch" leftIconTone="primary" onPress={onOpenGraph} />
      <ListItem
        title={t.notes.trash.title}
        leftIcon="trash"
        leftIconTone="destructive"
        rightNode={trashedCount > 0 ? <Badge label={String(trashedCount)} tone="destructive" size="xs" /> : undefined}
        onPress={onOpenTrash}
      />
    </Stack>
  );
};

export const VaultFileTreeDrawer: React.FC<VaultFileTreeDrawerProps> = ({
  isVisible,
  activeNoteId,
  selectedFolder,
  selectedTag,
  onClose,
  onSelectNote,
  onSelectAllNotes,
  onSelectFavorites,
  onSelectFolder,
  onSelectTag,
  onOpenDiary,
  onOpenGraph,
  onOpenTrash,
}) => {
  const t = useAppStrings();
  const vaultInfo = useNotesStore((s) => s.vaultInfo);
  const isScanning = useNotesStore((s) => s.isScanning);
  const notes = useNotesStore((s) => s.notes);
  const folderTree = useNotesStore((s) => s.folderTree);
  const rescanVault = useNotesStore((s) => s.rescanVault);
  const createNote = useNotesStore((s) => s.createNote);
  const createFolder = useNotesStore((s) => s.createFolder);
  const renameFolder = useNotesStore((s) => s.renameFolder);
  const deleteFolder = useNotesStore((s) => s.deleteFolder);

  const [expandedPaths, setExpandedPaths] = useState<Record<string, boolean>>({});
  const [isNewFolderOpen, setIsNewFolderOpen] = useState(false);
  const [renamingTarget, setRenamingTarget] = useState<{ path: string; name: string } | null>(null);
  const [deletingTarget, setDeletingTarget] = useState<{ path: string; name: string } | null>(null);

  const noteById = useMemo(() => new Map(notes.map((n) => [n.id, n])), [notes]);
  const liveNotes = useMemo(() => notes.filter((n) => !n.isTrashed && !n.isTemplate), [notes]);
  const trashedCount = useMemo(() => notes.filter((n) => n.isTrashed).length, [notes]);
  const allTags = useMemo(() => collectVaultTags(liveNotes), [liveNotes]);

  const handleCreateNoteInFolder = async (folderPath: string) => {
    const created = await createNote(folderPath);
    onSelectNote(created.id);
    onClose();
  };

  return (
    <>
      <SlideDrawer
        isVisible={isVisible}
        side="left"
        title={vaultInfo?.displayName || t.notes.title}
        headerRight={
          <Row gap="xs">
            <IconButton icon="folder-plus" size="sm" iconSize="sm" tone="primary" accessibilityLabel={t.notes.newFolder} onPress={() => setIsNewFolderOpen(true)} />
            <IconButton icon="refresh-cw" size="sm" iconSize="sm" tone={isScanning ? 'primary' : 'muted'} accessibilityLabel={t.notes.rescanVault} onPress={() => void rescanVault()} />
          </Row>
        }
        onClose={onClose}
      >
        <AppScrollView contentContainerClassName="pb-10">
          <Stack className="py-1">
            <ListItem title={t.notes.allNotes} leftIcon="file-text" leftIconTone="primary" rightNode={<Badge label={String(liveNotes.length)} size="xs" />} onPress={() => { onSelectAllNotes(); onClose(); }} />
            <ListItem title={t.notes.favorites} leftIcon="star" leftIconTone="warning" onPress={() => { onSelectFavorites(); onClose(); }} />
          </Stack>
          <Divider inset="sm" />
          <Stack className="py-2">
            <Row justify="between" className="px-4 pb-1">
              <AppText variant="label" tone="muted" isUppercase>{t.notes.folders}</AppText>
              <IconButton icon="plus" size="xs" iconSize="xs" tone="primary" onPress={() => void handleCreateNoteInFolder('default')} />
            </Row>
            <VaultFolderTreeBranch
              nodes={folderTree}
              depth={0}
              expandedPaths={expandedPaths}
              noteById={noteById}
              activeNoteId={activeNoteId}
              selectedFolder={selectedFolder}
              onToggleDir={(p) => setExpandedPaths((prev) => ({ ...prev, [p]: !prev[p] }))}
              onSelectFolder={(p) => { onSelectFolder(p); onClose(); }}
              onSelectNote={(id) => { onSelectNote(id); onClose(); }}
              onCreateInFolder={(p) => void handleCreateNoteInFolder(p)}
              onRenameFolder={(path, name) => setRenamingTarget({ path, name })}
              onRequestDeleteFolder={(path, name) => setDeletingTarget({ path, name })}
            />
          </Stack>
          {allTags.length > 0 ? (
            <>
              <Divider inset="sm" />
              <Stack gap="xs" className="px-4 py-3">
                <AppText variant="label" tone="muted" isUppercase>{t.notes.tags}</AppText>
                <Row isWrap gap="xs">
                  {allTags.map((tg) => (
                    <Chip key={tg} label={`#${tg}`} isSelected={selectedTag === tg} onPress={() => { onSelectTag(tg); onClose(); }} />
                  ))}
                </Row>
              </Stack>
            </>
          ) : null}
          <Divider inset="sm" />
          <DrawerShortcutsSection
            trashedCount={trashedCount}
            onOpenDiary={() => { onClose(); onOpenDiary(); }}
            onOpenGraph={() => { onClose(); onOpenGraph(); }}
            onOpenTrash={() => { onClose(); onOpenTrash(); }}
          />
        </AppScrollView>
      </SlideDrawer>

      <FolderNameModal isVisible={isNewFolderOpen} title={t.notes.newFolder} onConfirm={(name) => void createFolder('', name)} onClose={() => setIsNewFolderOpen(false)} />
      <FolderNameModal isVisible={Boolean(renamingTarget)} title={t.notes.renameFolderTitle} initialValue={renamingTarget?.name} onConfirm={(name) => { if (renamingTarget) void renameFolder(renamingTarget.path, name); }} onClose={() => setRenamingTarget(null)} />
      <ConfirmDialog
        isVisible={Boolean(deletingTarget)}
        title={t.notes.deleteFolderTitle}
        message={deletingTarget ? t.notes.deleteFolderMessage(deletingTarget.name) : undefined}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onConfirm={() => { if (deletingTarget) void deleteFolder(deletingTarget.path); setDeletingTarget(null); }}
        onCancel={() => setDeletingTarget(null)}
      />
    </>
  );
};
