import React from 'react';
import type { FileNode, NoteMetadata } from '@notoplus/notes';
import { AppIcon, AppText, IconButton, PressableRow, Row, cn } from '@/components/ui';
import { useAppStrings } from '@/i18n';

const DEPTH_PAD_CLASS: Record<number, string> = {
  0: 'pl-3',
  1: 'pl-6',
  2: 'pl-9',
  3: 'pl-12',
};

export interface VaultFolderTreeBranchProps {
  nodes: ReadonlyArray<FileNode>;
  depth: number;
  expandedPaths: Record<string, boolean>;
  noteById: Map<string, NoteMetadata>;
  activeNoteId: string | null;
  selectedFolder: string | null;
  onToggleDir: (path: string) => void;
  onSelectFolder: (path: string) => void;
  onSelectNote: (noteId: string) => void;
  onCreateInFolder: (folderPath: string) => void;
  onRenameFolder: (folderPath: string, name: string) => void;
  onRequestDeleteFolder: (folderPath: string, name: string) => void;
}

const FolderRowItem: React.FC<{
  node: FileNode;
  padClass: string;
  isExpanded: boolean;
  isSelected: boolean;
  onToggleAndSelect: () => void;
  onRename: () => void;
  onCreateInside: () => void;
  onDelete: () => void;
}> = ({
  node,
  padClass,
  isExpanded,
  isSelected,
  onToggleAndSelect,
  onRename,
  onCreateInside,
  onDelete,
}) => (
  <Row justify="between" className={cn(padClass, 'pr-2 py-1.5')}>
    <PressableRow
      onPress={onToggleAndSelect}
      onLongPress={onRename}
      className="flex-row items-center gap-2 flex-1 py-1"
    >
      <AppIcon name={isExpanded ? 'chevron-down' : 'chevron-right'} size="xs" tone="muted" />
      <AppIcon
        name={isExpanded ? 'folder-open' : 'folder'}
        size="sm"
        tone={isSelected ? 'primary' : 'muted'}
      />
      <AppText
        variant="body"
        weight={isSelected ? 'semibold' : 'medium'}
        tone={isSelected ? 'primary' : 'default'}
        isFlex
        numberOfLines={1}
      >
        {node.name}
      </AppText>
    </PressableRow>
    <Row gap="none">
      <IconButton icon="plus" size="xs" iconSize="xs" tone="muted" onPress={onCreateInside} />
      <IconButton icon="trash" size="xs" iconSize="xs" tone="muted" onPress={onDelete} />
    </Row>
  </Row>
);

const TreeNoteRowItem: React.FC<{
  meta: NoteMetadata;
  padClass: string;
  isCurrent: boolean;
  untitledLabel: string;
  onSelect: () => void;
}> = ({ meta, padClass, isCurrent, untitledLabel, onSelect }) => (
  <PressableRow
    onPress={onSelect}
    className={cn(padClass, 'pr-3 py-2 flex-row items-center gap-2')}
  >
    <AppIcon
      name={meta.isFavorite ? 'star' : 'file-text'}
      size="xs"
      tone={isCurrent ? 'primary' : meta.isFavorite ? 'warning' : 'muted'}
    />
    <AppText
      variant="caption"
      weight={isCurrent ? 'bold' : 'normal'}
      tone={isCurrent ? 'primary' : 'default'}
      isFlex
      numberOfLines={1}
    >
      {meta.title || untitledLabel}
    </AppText>
  </PressableRow>
);

export const VaultFolderTreeBranch: React.FC<VaultFolderTreeBranchProps> = (props) => {
  const {
    nodes,
    depth,
    expandedPaths,
    noteById,
    activeNoteId,
    selectedFolder,
    onToggleDir,
    onSelectFolder,
    onSelectNote,
    onCreateInFolder,
    onRenameFolder,
    onRequestDeleteFolder,
  } = props;
  const t = useAppStrings();
  const padClass = DEPTH_PAD_CLASS[Math.min(3, depth)] ?? 'pl-12';

  return (
    <>
      {nodes.map((node) => {
        if (node.isDir) {
          const isExpanded = Boolean(expandedPaths[node.path]);
          return (
            <React.Fragment key={`dir:${node.path}`}>
              <FolderRowItem
                node={node}
                padClass={padClass}
                isExpanded={isExpanded}
                isSelected={selectedFolder === node.path}
                onToggleAndSelect={() => {
                  onToggleDir(node.path);
                  onSelectFolder(node.path);
                }}
                onRename={() => onRenameFolder(node.path, node.name)}
                onCreateInside={() => onCreateInFolder(node.path)}
                onDelete={() => onRequestDeleteFolder(node.path, node.name)}
              />
              {isExpanded && node.children?.length ? (
                <VaultFolderTreeBranch {...props} nodes={node.children} depth={depth + 1} />
              ) : null}
            </React.Fragment>
          );
        }

        const meta = node.noteId ? noteById.get(node.noteId) : undefined;
        if (!meta || meta.isTrashed || meta.isTemplate) return null;
        return (
          <TreeNoteRowItem
            key={`note:${meta.id}`}
            meta={meta}
            padClass={padClass}
            isCurrent={activeNoteId === meta.id}
            untitledLabel={t.notes.untitled}
            onSelect={() => onSelectNote(meta.id)}
          />
        );
      })}
    </>
  );
};
