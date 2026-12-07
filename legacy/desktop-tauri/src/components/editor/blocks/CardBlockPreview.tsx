import React, { useCallback, useEffect, useState } from 'react';
import { ExternalLink } from 'lucide-react';
import { db, type NoteMetadata } from '@/api/db';
import { useNotesStore } from '@/stores/useNotesStore';
import {
  extractPreviewSnippet,
  resolveCardCoverImageUrl,
  type CardStyle,
} from './cardBlockTypes';

function CardCoverThumbnail({ coverUrl }: { coverUrl: string | null }) {
  return (
    <div className="w-full h-full bg-muted/50 rounded-lg flex items-center justify-center overflow-hidden border border-border/50">
      {coverUrl ? (
        <img src={coverUrl} alt="Cover" className="w-full h-full object-cover" />
      ) : (
        <div className="w-3/4 h-3/4 p-2 flex flex-col justify-center gap-2 opacity-70">
          <div className="w-1/2 h-2.5 bg-foreground/20 rounded-full" />
          <div className="w-full h-2 bg-foreground/10 rounded-full mt-1.5" />
          <div className="w-5/6 h-2 bg-foreground/10 rounded-full" />
          <div className="w-4/6 h-2 bg-foreground/10 rounded-full" />
        </div>
      )}
    </div>
  );
}

function OpenNoteActionButton({
  isEditable,
  onOpen,
}: {
  isEditable: boolean;
  onOpen: () => void;
}) {
  if (!isEditable) return null;
  return (
    <button
      type="button"
      title="Open note (Ctrl+Click)"
      onClick={(e) => {
        e.preventDefault();
        e.stopPropagation();
        onOpen();
      }}
      className="absolute top-2 right-2 z-20 p-1.5 rounded-md bg-background/90 backdrop-blur border border-border text-muted-foreground hover:text-foreground hover:bg-muted opacity-0 group-hover:opacity-100 transition-opacity shadow-sm active:scale-95"
    >
      <ExternalLink className="w-3.5 h-3.5" />
    </button>
  );
}

function FeaturedPaperGraphic({ coverUrl }: { coverUrl: string | null }) {
  return (
    <div className="absolute right-8 top-1/2 -translate-y-1/2 w-44 h-56 rotate-[8deg] group-hover:rotate-[4deg] transition-transform duration-500 origin-bottom-right">
      <div className="w-full h-full bg-background rounded-lg shadow-xl border border-border/40 flex flex-col p-4 relative overflow-hidden">
        <div className="absolute left-2 top-0 bottom-0 w-4 flex flex-col justify-evenly">
          <div className="w-full h-1.5 bg-black/10 rounded-full" />
          <div className="w-full h-1.5 bg-black/10 rounded-full" />
          <div className="w-full h-1.5 bg-black/10 rounded-full" />
          <div className="w-full h-1.5 bg-black/10 rounded-full" />
        </div>
        <div className="ml-6 mt-4 flex flex-col gap-3 opacity-60">
          <div className="w-3/4 h-3 bg-primary/20 rounded-full" />
          <div className="w-full h-2 bg-muted rounded-full" />
          <div className="w-5/6 h-2 bg-muted rounded-full" />
          <div className="w-4/6 h-2 bg-muted rounded-full mt-4" />
          <div className="w-full h-2 bg-muted rounded-full" />
          <div className="w-full h-2 bg-muted rounded-full" />
          <div className="w-3/4 h-2 bg-muted rounded-full" />
        </div>
        {coverUrl && (
          <div className="absolute inset-0 z-10 opacity-40 mix-blend-overlay">
            <img src={coverUrl} alt="Cover" className="w-full h-full object-cover" />
          </div>
        )}
      </div>
    </div>
  );
}

export const DocumentPreview = React.memo(function DocumentPreview({
  note,
  style,
  noteId,
  isEditable,
}: {
  note: NoteMetadata;
  style: CardStyle;
  noteId: string;
  isEditable: boolean;
}) {
  const title = note.title || 'Untitled';
  const [coverUrl, setCoverUrl] = useState<string | null>(null);
  const [previewText, setPreviewText] = useState<string>('Loading preview...');

  const openLinkedNote = useCallback(() => {
    useNotesStore.getState().openNote(noteId);
  }, [noteId]);

  const handleCardClick = useCallback(
    (e: React.MouseEvent<HTMLDivElement>) => {
      if (!isEditable || e.metaKey || e.ctrlKey) {
        e.preventDefault();
        e.stopPropagation();
        openLinkedNote();
      }
    },
    [isEditable, openLinkedNote],
  );

  useEffect(() => {
    let isMounted = true;
    resolveCardCoverImageUrl(note.coverImage)
      .then((resolved) => {
        if (isMounted) setCoverUrl(resolved);
      })
      .catch((err) => {
        console.warn('[CardBlockPreview] Failed to resolve cover image:', err);
        if (isMounted) setCoverUrl(null);
      });
    return () => {
      isMounted = false;
    };
  }, [note.coverImage]);

  useEffect(() => {
    let isMounted = true;
    db.getNoteContent(note.id, note.notebookId)
      .then((fullContent) => {
        if (isMounted) {
          setPreviewText(extractPreviewSnippet(fullContent));
        }
      })
      .catch((err) => {
        console.warn('[CardBlockPreview] Failed to load preview text:', err);
        if (isMounted) setPreviewText('');
      });
    return () => {
      isMounted = false;
    };
  }, [note.id, note.notebookId, note.updatedAt]);

  const clickHint = isEditable ? 'Ctrl+Click or use Open button to view note' : undefined;

  switch (style) {
    case 'vertical-small':
      return (
        <div
          onClick={handleCardClick}
          title={clickHint}
          className="w-50 h-40 bg-card rounded-lg border border-border shadow-sm p-4 flex flex-col cursor-pointer hover:border-primary/50 hover:shadow-md transition-all group relative active:scale-95"
        >
          <OpenNoteActionButton isEditable={isEditable} onOpen={openLinkedNote} />
          <div className="w-10 h-10 rounded-full bg-muted/50 flex items-center justify-center mb-3 group-hover:bg-primary/10 transition-colors overflow-hidden relative shrink-0">
            <div
              className="w-7 h-9 rounded-sm shadow-[0_2px_4px_rgba(0,0,0,0.1)] border border-border/50 rotate-[-12deg] flex flex-col gap-[3px] p-1 absolute translate-y-0.5"
              style={{ backgroundColor: note.documentColor || 'var(--background)' }}
            >
              <div className="w-1/2 h-0.5 bg-foreground/20 rounded-full" />
              <div className="w-full h-0.5 bg-foreground/10 rounded-full" />
              <div className="w-5/6 h-0.5 bg-foreground/10 rounded-full" />
            </div>
          </div>
          <div className="font-semibold text-foreground truncate mb-1.5">{title}</div>
          <div className="text-xs text-muted-foreground line-clamp-3 leading-relaxed">
            {previewText}
          </div>
        </div>
      );

    case 'horizontal-small':
      return (
        <div
          onClick={handleCardClick}
          title={clickHint}
          className="w-80 h-30 bg-card rounded-lg border border-border shadow-sm flex overflow-hidden cursor-pointer hover:border-primary/50 hover:shadow-md transition-all group relative active:scale-95"
        >
          <OpenNoteActionButton isEditable={isEditable} onOpen={openLinkedNote} />
          <div className="flex-1 p-4 flex flex-col justify-between">
            <div className="font-semibold text-foreground truncate max-w-xs z-10 relative drop-shadow-sm">
              {title}
            </div>
          </div>
          <div className="absolute right-0 bottom-0 w-44 h-24 rounded-tl-lg overflow-hidden shadow-[-4px_-4px_12px_rgba(0,0,0,0.05)] border-l border-t border-border/60 bg-background translate-x-2 translate-y-2 group-hover:translate-x-1 group-hover:translate-y-1 transition-transform">
            <CardCoverThumbnail coverUrl={coverUrl} />
          </div>
        </div>
      );

    case 'horizontal-medium':
      return (
        <div
          onClick={handleCardClick}
          title={clickHint}
          className="w-96 h-40 bg-card rounded-lg border border-border shadow-sm flex overflow-hidden cursor-pointer hover:border-primary/50 hover:shadow-md transition-all group relative active:scale-95"
        >
          <OpenNoteActionButton isEditable={isEditable} onOpen={openLinkedNote} />
          <div className="flex-1 p-5 flex flex-col justify-between">
            <div className="font-semibold text-foreground truncate max-w-40 z-10 relative drop-shadow-sm">
              {title}
            </div>
          </div>
          <div className="absolute right-0 bottom-0 w-56 h-32 rounded-tl-lg overflow-hidden shadow-[-4px_-4px_16px_rgba(0,0,0,0.05)] border-l border-t border-border/60 bg-background translate-x-3 translate-y-3 group-hover:translate-x-2 group-hover:translate-y-2 transition-transform">
            <CardCoverThumbnail coverUrl={coverUrl} />
          </div>
        </div>
      );

    case 'horizontal-large':
      return (
        <div
          onClick={handleCardClick}
          title={clickHint}
          className="h-36 bg-card rounded-lg border border-border shadow-sm flex items-center cursor-pointer hover:border-primary/50 hover:shadow-md transition-all group relative overflow-hidden active:scale-95"
          style={{ width: '28rem', maxWidth: '100%' }}
        >
          <OpenNoteActionButton isEditable={isEditable} onOpen={openLinkedNote} />
          <div className="flex-1 p-5 flex flex-col pr-4">
            <div className="font-semibold text-lg text-foreground truncate mb-2">{title}</div>
            <div className="text-xs text-muted-foreground line-clamp-2 pr-10">{previewText}</div>
          </div>
          <div className="absolute right-0 bottom-0 w-44 h-30 rounded-tl-xl overflow-hidden shadow-[-6px_-4px_16px_rgba(0,0,0,0.05)] border-t border-l border-border/60 bg-background translate-x-3 translate-y-3 group-hover:translate-x-2 group-hover:translate-y-2 transition-transform">
            <CardCoverThumbnail coverUrl={coverUrl} />
          </div>
        </div>
      );

    case 'featured':
      return (
        <div
          onClick={handleCardClick}
          title={clickHint}
          className="h-48 bg-card rounded-lg border border-border shadow-sm flex items-center cursor-pointer hover:border-primary/50 hover:shadow-lg transition-all group relative overflow-hidden active:scale-95"
          style={{ width: '36rem', maxWidth: '100%' }}
        >
          <OpenNoteActionButton isEditable={isEditable} onOpen={openLinkedNote} />
          <div className="w-72 p-8 flex flex-col">
            <div className="font-bold text-2xl text-foreground truncate mb-3">{title}</div>
            <div className="text-xs text-muted-foreground/80 line-clamp-3">{previewText}</div>
          </div>
          <FeaturedPaperGraphic coverUrl={coverUrl} />
        </div>
      );

    default:
      return null;
  }
});
