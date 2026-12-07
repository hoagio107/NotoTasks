import { IconFolder, IconFolderOpen, IconFileDescription, IconChevronRight, IconDots } from '@tabler/icons-react';




import { useState, useEffect, useMemo, useRef, memo } from 'react';
import { AppTooltip } from '../ui/AppTooltip';
import { FolderTreeContextMenu } from './FolderTreeContextMenu';
import { useNotesStore } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';
import { Box } from '../ui/Box';

import { SidebarMenuItem, SidebarMenuButton, SidebarMenuSub, SidebarMenuSubItem, SidebarMenuSubButton, SidebarMenuAction } from '../ui/sidebar';




import { type FileNode } from '@/api/db';

interface FileTreeItemProps {
  node: FileNode;
  level?: number;
  editingPath?: string | null;
  selectableMode?: boolean;
  selectedPath?: string | null;
  isLast?: boolean;
  activeAncestors?: number[];
  onContextMenu?: (payload: { event: React.MouseEvent; node: FileNode }) => void;
  onInlineRename?: (payload: { node: FileNode; newName: string }) => void;
  onSelect?: (path: string) => void;
  onOpenEditModal?: (node: FileNode) => void;
  onOpenCreateModal?: (node: FileNode) => void;
  onStartRename?: (path: string) => void;
  onOpenMoveModal?: (node: FileNode) => void;
  onCreatedNewDoc?: (path: string) => void;
}

function FileTreeItemInner({
  node,
  level = 0,
  editingPath,
  selectableMode = false,
  selectedPath = '',
  onContextMenu,
  onInlineRename,
  onSelect,
  onOpenEditModal,
  onOpenCreateModal,
  onStartRename,
  onOpenMoveModal,
  onCreatedNewDoc,
  isLast = false,
  activeAncestors = [],
}: FileTreeItemProps) {
  const { index, selectedItemId, activeNoteId, selectItem, openFolder, openNote } = useNotesStore(
    useShallow(s => ({
      index: s.index,
      selectedItemId: s.selectedItemId,
      activeNoteId: s.activeNoteId,
      selectItem: s.selectItem,
      openFolder: s.openFolder,
      openNote: s.openNote,
    }))
  );
  const [isOpen, setIsOpen] = useState(false);
  const [editValue, setEditValue] = useState('');

  const isEditing = editingPath === node.path;
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (isEditing && inputRef.current) {
      inputRef.current.focus();
      inputRef.current.select();
    }
  }, [isEditing]);

  const documentCount = useMemo(() => {
    if (!node.isDir) return 0;
    const count = (n: FileNode): number => {
      if (!n.isDir) return 1;
      if (!n.children) return 0;
      return n.children.reduce((acc: number, child: FileNode) => acc + count(child), 0);
    };
    return count(node);
  }, [node]);

  const nextActiveAncestors = useMemo(() => {
    return isLast ? activeAncestors : (level > 0 ? [...activeAncestors, level - 1] : activeAncestors);
  }, [isLast, activeAncestors, level]);

  const displayName = useMemo(() => {
    if (node.isDir) return node.name;
    
    if (node.noteId && index) {
      const noteMeta = index.notes.find((n) => n.id === node.noteId);
      if (noteMeta?.title) {
        return noteMeta.title;
      }
    }
    
    return node.name;
  }, [node, index]);

  const isSelected = useMemo(() => {
    if (selectableMode) {
      return selectedPath === node.path;
    }
    const id = node.noteId || node.path;
    return selectedItemId === id || Boolean(node.noteId && activeNoteId === node.noteId);
  }, [selectableMode, selectedPath, node, selectedItemId, activeNoteId]);

  useEffect(() => {
    if (isEditing) {
      setEditValue(displayName);
      requestAnimationFrame(() => {
        if (inputRef.current) {
          inputRef.current.focus();
          inputRef.current.select();
        }
      });
      setIsOpen(true);
    }
  }, [isEditing, displayName]);

  useEffect(() => {
    if (editingPath && node.isDir && editingPath.startsWith(node.path + '/')) {
      setIsOpen(true);
    }
  }, [editingPath, node]);

  const handleClick = () => {
    if (isEditing) return;
    
    if (selectableMode) {
      onSelect?.(node.path);
      if (node.isDir) setIsOpen(!isOpen);
      return;
    }

    const id = node.noteId || node.path;
    selectItem(id);

    if (node.isDir) {
      setIsOpen(!isOpen);
    }
  };

  const handleDoubleClick = () => {
    if (selectableMode) return;
    if (isEditing) return;
    if (node.isDir) {
      openFolder(node.path);
    } else if (node.noteId) {
      openNote(node.noteId);
    }
  };

  const finishEdit = () => {
    if (isEditing) {
      onInlineRename?.({ node, newName: editValue });
    }
  };

  if (selectableMode && !node.isDir) {
    return null;
  }

  const handleMoreClick = (e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const event = new MouseEvent('contextmenu', {
      bubbles: true,
      cancelable: true,
      clientX: e.clientX,
      clientY: e.clientY,
    });
    e.currentTarget.dispatchEvent(event);
  };

  const isTopLevel = level === 0;

  const ItemWrapper = isTopLevel ? SidebarMenuItem : SidebarMenuSubItem;
  const ButtonWrapper = isTopLevel ? SidebarMenuButton : SidebarMenuSubButton;

  const renderContent = () => (
    <Box className="w-full relative group/row">
      <ButtonWrapper
        isActive={isSelected}
        onClick={handleClick}
        onDoubleClick={handleDoubleClick}
        onContextMenu={(e: React.MouseEvent) => {
          if (!isEditing) {
            onContextMenu?.({ event: e, node });
          }
        }}
        className="group/menu-button w-full justify-between"
      >
        {node.isDir ? (
          <div className="flex items-center flex-shrink-0 gap-1 mr-1">
            <Box className={`flex items-center justify-center transition-transform duration-200 ${isOpen ? 'rotate-90' : ''}`}>
              <IconChevronRight className="!size-3.5" />
            </Box>
            {isOpen ? (
              <IconFolderOpen size="16" className="flex-shrink-0" />
            ) : (
              <IconFolder size="16" className="flex-shrink-0" />
            )}
          </div>
        ) : (
          <div className="flex items-center flex-shrink-0 mr-1 ml-[18px]">
            <IconFileDescription size="16" className="flex-shrink-0" />
          </div>
        )}

        {!isEditing ? (
          <AppTooltip content={node.meta?.description || displayName} checkTruncation>
            <span className="truncate flex-1 min-w-0 text-left">{displayName}</span>
          </AppTooltip>
        ) : (
          <input 
            ref={inputRef}
            value={editValue} 
            onChange={e => setEditValue(e.target.value)}
            className="flex-1 min-w-0 shadow-none border-none outline-none ring-0 focus:ring-0 focus:outline-none h-6 px-1 bg-background hover:bg-accent active:scale-[0.99] text-foreground rounded-sm" 
            onBlur={finishEdit}
            onKeyDown={e => { if (e.key === 'Enter') finishEdit(); }}
            onClick={e => e.stopPropagation()}
          />
        )}
      </ButtonWrapper>
      
      {!isEditing && node.isDir && documentCount > 0 && (
        <div className={`pointer-events-none absolute right-2 flex items-center justify-center text-[11px] font-medium text-sidebar-foreground/40 opacity-100 group-hover/row:opacity-0 group-focus-within/row:opacity-0 transition-opacity duration-200 ${level === 0 ? 'top-1.5' : 'top-1'}`}>
          {documentCount}
        </div>
      )}
      
      {!isEditing && (
        <SidebarMenuAction onClick={handleMoreClick} className={`opacity-0 group-hover/row:opacity-100 group-focus-within/row:opacity-100 transition-opacity duration-200 ${level > 0 ? '!top-1' : ''}`}>
          <IconDots />
        </SidebarMenuAction>
      )}
    </Box>
  );

  return (
    <ItemWrapper className="group/menu-item">
      {!isEditing ? (
        <FolderTreeContextMenu
          node={node}
          selectableMode={selectableMode}
          onOpenEditModal={() => onOpenEditModal?.(node)}
          onOpenCreateModal={() => onOpenCreateModal?.(node)}
          onStartRename={onStartRename}
          onOpenMoveModal={() => onOpenMoveModal?.(node)}
          onCreatedNewDoc={onCreatedNewDoc}
        >
          {renderContent()}
        </FolderTreeContextMenu>
      ) : (
        renderContent()
      )}
      
      {node.isDir && isOpen && node.children && node.children.length > 0 && (
        <SidebarMenuSub>
          {node.children.map((child: FileNode, index: number) => (
            <FileTreeItem 
              key={child.path}
              node={child}
              level={level + 1}
              editingPath={editingPath}
              selectableMode={selectableMode}
              selectedPath={selectedPath}
              onContextMenu={onContextMenu}
              onInlineRename={onInlineRename}
              onSelect={onSelect}
              onOpenEditModal={onOpenEditModal}
              onOpenCreateModal={onOpenCreateModal}
              onStartRename={onStartRename}
              onOpenMoveModal={onOpenMoveModal}
              onCreatedNewDoc={onCreatedNewDoc}
              isLast={index === (node.children?.length ?? 0) - 1}
              activeAncestors={nextActiveAncestors}
            />
          ))}
        </SidebarMenuSub>
      )}
    </ItemWrapper>
  );
}

export const FileTreeItem = memo(FileTreeItemInner);
