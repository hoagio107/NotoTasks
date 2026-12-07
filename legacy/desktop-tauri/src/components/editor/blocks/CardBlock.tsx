import React, { useMemo, useState } from 'react';
import { createReactBlockSpec } from '@blocknote/react';
import { defaultProps } from '@blocknote/core';
import { FileText, Search, X } from 'lucide-react';
import { useShallow } from 'zustand/react/shallow';
import { useNotesStore } from '@/stores/useNotesStore';
import { DocumentPreview } from './CardBlockPreview';
import { CARD_STYLES, extractTextFromBlocks, type CardStyle } from './cardBlockTypes';
import { CardFormattingToolbar } from './CardFormattingToolbar';

export { CARD_STYLES, CardFormattingToolbar, extractTextFromBlocks };

interface CardBlockRenderProps {
  block: {
    id: string;
    props: {
      noteId: string;
      displayStyle: string;
    };
  };
  editor: {
    isEditable: boolean;
    updateBlock: (...args: never[]) => unknown;
  };
}

const CardBlockInner = React.memo(
  function CardBlockInner({ block, editor }: CardBlockRenderProps) {
    const { index, activeNoteId } = useNotesStore(
      useShallow((s) => ({ index: s.index, activeNoteId: s.activeNoteId })),
    );
    const [isSelecting, setIsSelecting] = useState(!block.props.noteId);
    const [searchQuery, setSearchQuery] = useState('');

    const { noteId, displayStyle } = block.props;

    const selectedNote = useMemo(() => {
      if (!noteId || !index) return null;
      return index.notes.find((n) => n.id === noteId && !n.isTrashed) ?? null;
    }, [noteId, index]);

    const searchResults = useMemo(() => {
      if (!index) return [];
      const activeNotes = index.notes.filter(
        (n) => !n.isTrashed && !n.isTemplate && n.id !== activeNoteId,
      );
      if (!searchQuery.trim()) return activeNotes.slice(0, 10);
      const lowerQ = searchQuery.toLowerCase();
      return activeNotes.filter((n) => n.title.toLowerCase().includes(lowerQ)).slice(0, 10);
    }, [index, searchQuery, activeNoteId]);

    const handleSelectNote = (targetNoteId: string) => {
      const updater = editor as unknown as {
        updateBlock: (target: unknown, update: unknown) => void;
      };
      updater.updateBlock(block, {
        type: 'card',
        props: { noteId: targetNoteId },
      });
      setIsSelecting(false);
    };

    if (isSelecting || (!selectedNote && noteId)) {
      return (
        <div
          className="my-4 max-w-md border border-border rounded-lg bg-card shadow-sm overflow-hidden"
          contentEditable={false}
        >
          <div className="p-3 border-b border-border bg-muted/20 flex items-center gap-2">
            <Search className="w-4 h-4 text-muted-foreground" />
            <input
              autoFocus
              placeholder="Search document to link..."
              className="bg-transparent border-none outline-none text-sm flex-1 text-foreground"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />
            {noteId && selectedNote && (
              <button
                type="button"
                onClick={() => setIsSelecting(false)}
                className="p-1 rounded hover:bg-muted text-muted-foreground active:scale-95"
              >
                <X className="w-4 h-4" />
              </button>
            )}
          </div>
          <div className="max-h-60 overflow-y-auto p-2 flex flex-col gap-1">
            {searchResults.length === 0 ? (
              <div className="text-center py-6 text-sm text-muted-foreground">
                No documents found
              </div>
            ) : (
              searchResults.map((note) => (
                <div
                  key={note.id}
                  onClick={() => handleSelectNote(note.id)}
                  className="flex items-center gap-3 p-2 rounded-lg hover:bg-muted cursor-pointer transition-colors active:scale-95"
                >
                  <div className="w-8 h-8 rounded bg-background border border-border flex items-center justify-center shrink-0">
                    <FileText className="w-4 h-4 text-muted-foreground" />
                  </div>
                  <div className="flex-1 min-w-0">
                    <div className="text-sm font-medium text-foreground truncate">
                      {note.title || 'Untitled'}
                    </div>
                    <div className="text-xs text-muted-foreground truncate">
                      {new Date(note.updatedAt).toLocaleDateString()}
                    </div>
                  </div>
                </div>
              ))
            )}
          </div>
        </div>
      );
    }

    return (
      <div className="relative group my-4 inline-flex flex-col" contentEditable={false}>
        {selectedNote ? (
          <DocumentPreview
            note={selectedNote}
            style={(displayStyle as CardStyle) || 'vertical-small'}
            noteId={noteId}
            isEditable={editor.isEditable}
          />
        ) : (
          <div
            className="w-72 h-24 rounded-lg border border-dashed border-border/60 flex items-center justify-center text-muted-foreground text-sm cursor-pointer hover:bg-muted/30 active:scale-95"
            onClick={() => setIsSelecting(true)}
          >
            Select a document
          </div>
        )}
      </div>
    );
  },
  (prev, next) =>
    prev.block.props.noteId === next.block.props.noteId &&
    prev.block.props.displayStyle === next.block.props.displayStyle &&
    prev.editor.isEditable === next.editor.isEditable,
);

export const CardBlock = createReactBlockSpec(
  {
    type: 'card',
    propSchema: {
      textAlignment: defaultProps.textAlignment,
      textColor: defaultProps.textColor,
      backgroundColor: defaultProps.backgroundColor,
      noteId: { default: '' },
      displayStyle: { default: 'vertical-small' },
    },
    content: 'none',
  },
  {
    render: (props) => <CardBlockInner block={props.block} editor={props.editor} />,
  },
);
