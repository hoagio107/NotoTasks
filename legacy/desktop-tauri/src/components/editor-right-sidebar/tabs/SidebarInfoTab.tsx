import { useEffect, useState } from 'react';
import { IconDeviceLaptop } from '@tabler/icons-react';
import { format } from 'date-fns';
import { toast } from 'sonner';
import { useNotesStore } from '@/stores/useNotesStore';
import { useSidebarModalsStore } from '@/stores/useSidebarModalsStore';
import { MoveToFolderModal } from '@/components/sidebar/MoveToFolderModal';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Switch } from '@/components/ui/switch';
import { Text } from '@/components/ui/Text';
import type { NoteMetadata } from '@/api/db';
import {
  SidebarActionsSection,
  SidebarBacklinksAndStatsSection,
  SidebarPropertiesSection,
  SidebarTagsSection,
} from './SidebarInfoSections';
import { useDocumentAndSelectionStats, useSidebarInfoActions } from './useSidebarInfoTab';

function buildActiveFileNode(activeNote: NoteMetadata | null | undefined) {
  if (!activeNote) return null;
  const hasNotebook = Boolean(activeNote.notebookId && activeNote.notebookId !== 'default');
  return {
    name: activeNote.title,
    path: hasNotebook ? `${activeNote.notebookId}/note-${activeNote.id}.json` : `note-${activeNote.id}.json`,
    isDir: false,
    noteId: activeNote.id,
  };
}

function formatNoteTimestamp(timestamp: number | undefined, rawDateFormat: string): string {
  if (!timestamp) return 'N/A';
  const safeDateFormat = `${rawDateFormat.replace(/DD/g, 'dd').replace(/YYYY/g, 'yyyy')}, hh:mm a`;
  return format(new Date(timestamp), safeDateFormat);
}

export function SidebarInfoTab() {
  const updateNoteTags = useNotesStore((s) => s.updateNoteTags);
  const backlinks = useNotesStore((s) => s.backlinks);
  const loadBacklinks = useNotesStore((s) => s.loadBacklinks);
  const openNote = useNotesStore((s) => s.openNote);
  const activeNote = useNotesStore((state) => state.activeNote());
  const openBackupsModal = useSidebarModalsStore((s) => s.openBackupsModal);

  const dateFormat = localStorage.getItem('localnote-date-format') || 'MM/DD/YYYY';
  const [tagInput, setTagInput] = useState('');
  const [isFolderModalOpen, setIsFolderModalOpen] = useState(false);
  const [folderModalMode, setFolderModalMode] = useState<'move' | 'duplicate'>('move');

  const { stats, selectionStats } = useDocumentAndSelectionStats();
  const {
    isAutoTagging,
    handleAiAutoTag,
    handleCreateBackup,
    handleExportMarkdown,
    handleExportPlainText,
    handleDeleteNote,
  } = useSidebarInfoActions(activeNote, updateNoteTags);

  useEffect(() => {
    if (activeNote?.id) {
      loadBacklinks(activeNote.id).catch((err) => {
        console.warn('[SidebarInfoTab] Failed to refresh backlinks:', err);
      });
    }
  }, [activeNote?.id, loadBacklinks]);

  const handleFolderModalMove = async (path: string) => {
    const store = useNotesStore.getState();
    if (folderModalMode === 'move' && activeNote) {
      await store.moveNoteToFolder(activeNote.id, path);
    } else if (folderModalMode === 'duplicate') {
      await store.duplicateActiveNote(path);
    }
    await store.loadFolderTree();
    setIsFolderModalOpen(false);
  };

  const handleAddTag = () => {
    const trimmed = tagInput.trim();
    if (!trimmed || !activeNote) return;
    const currentTags = activeNote.tags ?? [];
    if (!currentTags.includes(trimmed)) {
      void updateNoteTags(activeNote.id, [...currentTags, trimmed]);
    }
    setTagInput('');
  };

  const handleRemoveTag = (tagToRemove: string) => {
    if (!activeNote) return;
    void updateNoteTags(
      activeNote.id,
      (activeNote.tags ?? []).filter((t) => t !== tagToRemove),
    );
  };

  const isTemplateChecked = Boolean(activeNote?.isTemplate || activeNote?.notebookId === 'templates');

  return (
    <Box className="space-y-4 flex-1 overflow-y-auto pb-10">
      <Box className="space-y-4">
        <Flex align="center" justify="between" className="pr-2 pt-2">
          <Text
            as="h3"
            className={`flex shrink-0 items-center text-sm transition-colors ${
              isTemplateChecked ? 'text-foreground font-medium' : 'text-muted-foreground'
            }`}
          >
            <IconDeviceLaptop strokeWidth={1.5} className="w-4 h-4 mr-3" />
            Save as Template
          </Text>
          <Switch
            checked={isTemplateChecked}
            onCheckedChange={() => void useNotesStore.getState().toggleTemplateActiveNote()}
            className="data-unchecked:bg-black/5 dark:data-unchecked:bg-white/5"
          />
        </Flex>
      </Box>

      <SidebarPropertiesSection
        location={activeNote?.notebookId || 'Unsorted'}
        createdAt={formatNoteTimestamp(activeNote?.createdAt, dateFormat)}
        updatedAt={formatNoteTimestamp(activeNote?.updatedAt, dateFormat)}
        author="You"
      />

      <Box className="h-px bg-border w-full my-4" />

      <SidebarTagsSection
        tags={activeNote?.tags ?? []}
        tagInput={tagInput}
        onTagInputChange={setTagInput}
        onAddTag={handleAddTag}
        onRemoveTag={handleRemoveTag}
        onAiAutoTag={() => void handleAiAutoTag()}
        isAutoTagging={isAutoTagging}
      />

      <SidebarActionsSection
        isFavorite={activeNote?.isFavorite}
        onPresent={() => useNotesStore.getState().setPresentMode(true)}
        onMove={() => {
          setFolderModalMode('move');
          setIsFolderModalOpen(true);
        }}
        onDuplicate={() => {
          setFolderModalMode('duplicate');
          setIsFolderModalOpen(true);
        }}
        onToggleStar={() => void useNotesStore.getState().toggleStarActiveNote()}
        onCreateBackup={() => void handleCreateBackup()}
        onOpenBackups={openBackupsModal}
        onExportMarkdown={() => void handleExportMarkdown()}
        onExportPlainText={() => void handleExportPlainText()}
        onDelete={() => void handleDeleteNote()}
      />

      <SidebarBacklinksAndStatsSection
        backlinks={backlinks}
        onOpenNote={(id) => {
          openNote(id).catch((err) => {
            console.warn('[SidebarInfoTab] Failed to open backlinked note:', err);
          });
        }}
        onFeatureInDev={() => toast.info('Feature is in development')}
        stats={stats}
        selectionStats={selectionStats}
      />

      <MoveToFolderModal
        isOpen={isFolderModalOpen}
        onOpenChange={setIsFolderModalOpen}
        activeNode={buildActiveFileNode(activeNote)}
        onMove={(path) => void handleFolderModalMove(path)}
        mode={folderModalMode}
      />
    </Box>
  );
}
