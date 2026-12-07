import { useEffect, useMemo, useState } from 'react';
import { IconFolder } from '@tabler/icons-react';
import { SelectionArea, type SelectionEvent } from '@viselect/react';
import { useShallow } from 'zustand/react/shallow';
import { AllDocsToolbarControls } from '@/components/home/AllDocsToolbarControls';
import { FolderEditModal } from '@/components/sidebar/FolderEditModal';
import { MoveToFolderModal } from '@/components/sidebar/MoveToFolderModal';
import { Box } from '@/components/ui/Box';
import { BulkActionBar } from '@/components/ui/bulk-action-bar';
import { Button } from '@/components/ui/button';
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty';
import { Flex } from '@/components/ui/Flex';
import { ScrollArea } from '@/components/ui/scroll-area';
import { ViewToolbar } from '@/components/ui/view-toolbar';
import { AllDocsCardView } from '@/components/views/all-docs/CardView';
import { AllDocsGridView } from '@/components/views/all-docs/GridView';
import { AllDocsTableView } from '@/components/views/all-docs/TableView';
import { useFolderOperations } from '@/hooks/useFolderOperations';
import { cn } from '@/lib/utils';
import { useDialogStore } from '@/stores/useDialogStore';
import { useNotesStore } from '@/stores/useNotesStore';
import {
  buildFolderPathSet,
  executeAllDocsBulkDelete,
  executeAllDocsBulkMove,
  filterAllDocsNotes,
  findFolderNodeByPath,
  resolveAllDocsTitle,
  sortAllDocsNotes,
} from './allDocsHelpers';

const extractSelectionIds = (els: Element[]): string[] =>
  els.map((v) => v.getAttribute('data-selection-id')).filter(Boolean) as string[];

export function AllDocs() {
  const {
    index,
    createNote,
    openNote,
    deleteNote,
    deleteFolder,
    setCurrentView,
    filterMode,
    selectedFolderPath,
    selectedTag,
    folderTree,
    openFolder,
    sortOrder,
    setSortOrder,
    viewLayout,
    setViewLayout,
    previewMode,
    setPreviewMode,
    updateNotebookId,
    moveNoteToFolder,
    loadFolderTree,
    goHome,
    goStarred,
    goTemplates,
    goTrash,
  } = useNotesStore(
    useShallow((s) => ({
      index: s.index,
      createNote: s.createNote,
      openNote: s.openNote,
      deleteNote: s.deleteNote,
      deleteFolder: s.deleteFolder,
      setCurrentView: s.setCurrentView,
      filterMode: s.filterMode,
      selectedFolderPath: s.selectedFolderPath,
      selectedTag: s.selectedTag,
      folderTree: s.folderTree,
      openFolder: s.openFolder,
      sortOrder: s.sortOrder,
      setSortOrder: s.setSortOrder,
      viewLayout: s.viewLayout,
      setViewLayout: s.setViewLayout,
      previewMode: s.previewMode,
      setPreviewMode: s.setPreviewMode,
      updateNotebookId: s.updateNotebookId,
      moveNoteToFolder: s.moveNoteToFolder,
      loadFolderTree: s.loadFolderTree,
      goHome: s.goHome,
      goStarred: s.goStarred,
      goTemplates: s.goTemplates,
      goTrash: s.goTrash,
    })),
  );

  const confirm = useDialogStore((s) => s.confirm);
  const folderOps = useFolderOperations(
    filterMode === 'folder' && selectedFolderPath ? selectedFolderPath : '',
  );

  const [isSelectingMode, setIsSelectingMode] = useState(false);
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [isBulkMoveModalOpen, setIsBulkMoveModalOpen] = useState(false);

  const folderPathSet = useMemo(() => buildFolderPathSet(folderTree), [folderTree]);

  useEffect(() => {
    setCurrentView('all-docs');
  }, [setCurrentView]);

  const currentFolderNode = useMemo(
    () => findFolderNodeByPath(filterMode, selectedFolderPath, folderTree),
    [filterMode, selectedFolderPath, folderTree],
  );

  const notes = useMemo(
    () =>
      filterAllDocsNotes({
        allNotes: index?.notes ?? [],
        filterMode,
        selectedFolderPath,
        currentFolderNode,
        selectedTag,
      }),
    [index?.notes, filterMode, selectedFolderPath, currentFolderNode, selectedTag],
  );

  const subfolders = useMemo(
    () => currentFolderNode?.children?.filter((n) => n.isDir) ?? [],
    [currentFolderNode],
  );
  const sortedNotes = useMemo(() => sortAllDocsNotes(notes, sortOrder), [notes, sortOrder]);
  const title = useMemo(
    () => resolveAllDocsTitle(filterMode, selectedFolderPath, selectedTag),
    [filterMode, selectedFolderPath, selectedTag],
  );

  const onSelectionStart = ({ event, selection }: SelectionEvent) => {
    if (!event?.ctrlKey && !event?.metaKey && !event?.shiftKey) {
      selection.clearSelection();
      setSelectedIds(new Set());
    }
  };

  const onSelectionMove = ({
    store: {
      changed: { added, removed },
    },
  }: SelectionEvent) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      extractSelectionIds(added).forEach((id) => next.add(id));
      extractSelectionIds(removed).forEach((id) => next.delete(id));
      return next;
    });
  };

  const handleBulkMove = async (targetPath: string) => {
    await executeAllDocsBulkMove({
      selectedIds,
      folderPathSet,
      targetPath,
      updateNotebookId,
      moveNoteToFolder,
      loadFolderTree,
    });
    setSelectedIds(new Set());
    setIsBulkMoveModalOpen(false);
  };

  const handleBulkDelete = async () => {
    const didDelete = await executeAllDocsBulkDelete({
      selectedIds,
      folderPathSet,
      confirm,
      deleteFolder,
      deleteNote,
      loadFolderTree,
    });
    if (didDelete) setSelectedIds(new Set());
  };

  const handleCreateNew = async () => {
    const defaultNotebook =
      filterMode === 'folder' && selectedFolderPath
        ? selectedFolderPath
        : (index?.notebooks?.[0]?.id ?? 'default');
    const noteId = await createNote(defaultNotebook, 'Untitled Note');
    await openNote(noteId);
  };

  const sharedViewProps = {
    subfolders,
    sortedNotes,
    selectedIds,
    isSelectingMode,
    handleOpenEditModal: folderOps.handleOpenEditModal,
    handleOpenCreateModal: folderOps.handleOpenCreateModal,
    handleSimpleRename: folderOps.handleSimpleRename,
    handleOpenMoveModal: folderOps.handleOpenMoveModal,
    openFolder,
    openNote,
    handleToggleSelect: (id: string) =>
      setSelectedIds((prev) => {
        const next = new Set(prev);
        if (next.has(id)) next.delete(id);
        else next.add(id);
        return next;
      }),
  };

  const LayoutComponent =
    viewLayout === 'table'
      ? AllDocsTableView
      : viewLayout === 'card'
        ? AllDocsCardView
        : AllDocsGridView;

  return (
    <Flex className="h-full w-full bg-background relative" direction="col">
      <ViewToolbar title={title} onAdd={() => void handleCreateNew()}>
        <AllDocsToolbarControls
          viewLayout={viewLayout}
          onChangeViewLayout={setViewLayout}
          previewMode={previewMode}
          onTogglePreviewMode={() => setPreviewMode(previewMode === 'cover' ? 'content' : 'cover')}
          isMultiSelectActive={isSelectingMode || selectedIds.size > 0}
          onToggleMultiSelect={() => setIsSelectingMode(!isSelectingMode && selectedIds.size === 0)}
          sortOrder={sortOrder}
          onChangeSortOrder={setSortOrder}
          onGoHome={goHome}
          onGoStarred={goStarred}
          onGoTemplates={goTemplates}
          onGoTrash={goTrash}
        />
      </ViewToolbar>

      <SelectionArea
        className="flex-1 relative selection-area-container"
        onStart={onSelectionStart}
        onMove={onSelectionMove}
        selectables=".selectable-item"
        features={{ touch: false, range: true, singleTap: { allow: false } }}
        selectionAreaClass="my-viselect-area"
        selectionContainerClass="my-viselect-container"
      >
        <ScrollArea className="h-full">
          <Box className={cn('px-6 pb-6', viewLayout === 'table' ? 'pt-1' : 'pt-6')}>
            {notes.length === 0 && subfolders.length === 0 ? (
              <Empty className="h-96 border-none bg-transparent">
                <EmptyHeader>
                  <EmptyMedia variant="page">
                    <IconFolder strokeWidth={1.5} />
                  </EmptyMedia>
                  <EmptyTitle>No documents or folders found.</EmptyTitle>
                  <EmptyDescription>Get started by creating your first note.</EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                  <Button onClick={() => void handleCreateNew()} variant="default">
                    Create your first note
                  </Button>
                </EmptyContent>
              </Empty>
            ) : (
              <LayoutComponent {...sharedViewProps} />
            )}
          </Box>
        </ScrollArea>
      </SelectionArea>

      <BulkActionBar
        selectedCount={selectedIds.size}
        isSelectingMode={isSelectingMode}
        onClearSelection={() => {
          setSelectedIds(new Set());
          setIsSelectingMode(false);
        }}
        onSelectAll={() => {
          const ids = new Set<string>();
          subfolders.forEach((f) => ids.add(f.path));
          notes.forEach((n) => ids.add(n.id));
          setSelectedIds(ids);
        }}
        onMove={() => setIsBulkMoveModalOpen(true)}
        onDelete={() => void handleBulkDelete()}
      />

      <FolderEditModal
        isOpen={folderOps.isFolderEditModalOpen}
        onOpenChange={folderOps.setIsFolderEditModalOpen}
        node={folderOps.activeContextNode}
        mode={folderOps.modalMode}
        onUpdate={folderOps.handleFolderUpdate}
      />

      {folderOps.isMoveModalOpen && (
        <MoveToFolderModal
          isOpen={folderOps.isMoveModalOpen}
          onOpenChange={folderOps.setIsMoveModalOpen}
          activeNode={folderOps.activeContextNode}
          onMove={folderOps.handleMoveToFolder}
        />
      )}
      {isBulkMoveModalOpen && (
        <MoveToFolderModal
          isOpen={isBulkMoveModalOpen}
          onOpenChange={setIsBulkMoveModalOpen}
          onMove={handleBulkMove}
        />
      )}
    </Flex>
  );
}
