import React, { useMemo, useState } from 'react';
import {
  computeKnowledgeGraph,
  countWordsAndChars,
  extractOutlineHeadings,
  mobileBlocksToBlockNote,
  useNotesStore,
  type MobileBlockItem,
  type NoteMetadata,
} from '@notoplus/notes';
import {
  AppScrollView,
  Box,
  Divider,
  SegmentedControl,
  SlideDrawer,
} from '@/components/ui';
import { useMobileLocale } from '@/i18n';
import {
  InspectorInfoTab,
  InspectorLinksTab,
  InspectorOutlineTab,
} from './InspectorTabViews';
import { FolderPickerModal } from './NotePickersModal';

export interface NoteRightInspectorDrawerProps {
  isVisible: boolean;
  note: NoteMetadata | null;
  blocks: ReadonlyArray<MobileBlockItem>;
  onClose: () => void;
  onSelectNote: (noteId: string) => void;
  onOpenFullGraph: () => void;
}

type InspectorTab = 'outline' | 'links' | 'info';

const LOCAL_GRAPH_WIDTH = 276;
const LOCAL_GRAPH_HEIGHT = 200;

export const NoteRightInspectorDrawer: React.FC<NoteRightInspectorDrawerProps> = ({
  isVisible,
  note,
  blocks,
  onClose,
  onSelectNote,
  onOpenFullGraph,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const notes = useNotesStore((s) => s.notes);
  const linksIndex = useNotesStore((s) => s.linksIndex);
  const toggleFavorite = useNotesStore((s) => s.toggleFavorite);
  const toggleLock = useNotesStore((s) => s.toggleLock);
  const duplicateNote = useNotesStore((s) => s.duplicateNote);
  const moveNoteToFolder = useNotesStore((s) => s.moveNoteToFolder);
  const trashNote = useNotesStore((s) => s.trashNote);

  const [activeTab, setActiveTab] = useState<InspectorTab>('outline');
  const [isFolderPickerOpen, setIsFolderPickerOpen] = useState(false);

  const blockNoteBlocks = useMemo(() => mobileBlocksToBlockNote([...blocks]), [blocks]);
  const outline = useMemo(() => extractOutlineHeadings(blockNoteBlocks), [blockNoteBlocks]);
  const stats = useMemo(() => countWordsAndChars(blockNoteBlocks), [blockNoteBlocks]);

  const { backlinks, outgoing } = useMemo(() => {
    if (!note) return { backlinks: [] as NoteMetadata[], outgoing: [] as NoteMetadata[] };
    const entry = linksIndex[note.id];
    const inIds = new Set(entry?.incoming ?? []);
    const outIds = new Set(entry?.outgoing ?? []);
    const live = notes.filter((n) => !n.isTrashed && !n.isTemplate);
    return {
      backlinks: live.filter((n) => inIds.has(n.id)),
      outgoing: live.filter((n) => outIds.has(n.id)),
    };
  }, [note, notes, linksIndex]);

  const localGraph = useMemo(
    () =>
      note
        ? computeKnowledgeGraph(notes, linksIndex, {
            width: LOCAL_GRAPH_WIDTH,
            height: LOCAL_GRAPH_HEIGHT,
            focusNoteId: note.id,
            includeOrphans: true,
          })
        : null,
    [note, notes, linksIndex],
  );

  if (!note) return null;

  const updatedStr = new Date(note.updatedAt).toLocaleString(intlLocale, {
    dateStyle: 'medium',
    timeStyle: 'short',
  });

  return (
    <>
      <SlideDrawer
        isVisible={isVisible}
        side="right"
        title={t.notes.inspector.title}
        onClose={onClose}
      >
        <Box className="px-4 py-3">
          <SegmentedControl
            size="xs"
            value={activeTab}
            onChange={setActiveTab}
            options={[
              { id: 'outline', label: t.notes.inspector.tabOutline },
              { id: 'links', label: t.notes.inspector.tabLinks },
              { id: 'info', label: t.notes.inspector.tabInfo },
            ]}
          />
        </Box>
        <Divider />

        <AppScrollView contentContainerClassName="p-4 pb-12">
          {activeTab === 'outline' ? <InspectorOutlineTab outline={outline} /> : null}
          {activeTab === 'links' ? (
            <InspectorLinksTab
              noteId={note.id}
              backlinks={backlinks}
              outgoing={outgoing}
              localGraph={localGraph}
              onSelectNote={(id) => {
                onSelectNote(id);
                onClose();
              }}
              onOpenFullGraph={() => {
                onClose();
                onOpenFullGraph();
              }}
            />
          ) : null}
          {activeTab === 'info' ? (
            <InspectorInfoTab
              note={note}
              words={stats.words}
              chars={stats.chars}
              updatedStr={updatedStr}
              onOpenFolderPicker={() => setIsFolderPickerOpen(true)}
              onToggleFavorite={() => void toggleFavorite(note.id)}
              onToggleLock={() => void toggleLock(note.id)}
              onDuplicate={() => {
                void duplicateNote(note.id);
                onClose();
              }}
              onTrash={() => {
                void trashNote(note.id);
                onClose();
              }}
            />
          ) : null}
        </AppScrollView>
      </SlideDrawer>

      <FolderPickerModal
        isVisible={isFolderPickerOpen}
        currentNotebookId={note.notebookId}
        onSelect={(targetFolder) => void moveNoteToFolder(note.id, targetFolder)}
        onClose={() => setIsFolderPickerOpen(false)}
      />
    </>
  );
};
