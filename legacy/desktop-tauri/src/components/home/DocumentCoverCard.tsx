import React from 'react';
import { IconFileText, IconFolder } from '@tabler/icons-react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { db, type NoteMetadata } from '@/api/db';
import { cn } from '@/lib/utils';
import { useNotesStore } from '@/stores/useNotesStore';
import { Box } from '../ui/Box';
import { Card } from '../ui/card';
import { Flex } from '../ui/Flex';
import { Text } from '../ui/Text';
import { StaticNotePreview } from './StaticNotePreview';

interface CachedCoverPreview {
  updatedAt: number;
  blocks: unknown[] | null;
  fallbackText: string;
}

const MAX_COVER_PREVIEW_BLOCKS = 8;
const coverPreviewCache = new Map<string, CachedCoverPreview>();

interface DocumentCoverCardProps extends React.ComponentProps<'div'> {
  note: NoteMetadata;
  selected?: boolean;
}

function formatRelativeCoverDate(timestamp: number): string {
  const diffDays = Math.floor((Date.now() - timestamp) / (1000 * 60 * 60 * 24));
  if (diffDays <= 0) return 'Today';
  if (diffDays === 1) return 'Yesterday';
  if (diffDays < 7) return `${diffDays} days ago`;
  if (diffDays < 30) return `${Math.floor(diffDays / 7)} weeks ago`;
  if (diffDays < 365) return `${Math.floor(diffDays / 30)} months ago`;
  return `Updated ${Math.floor(diffDays / 365)} years ago`;
}

export const DocumentCoverCard = React.forwardRef<HTMLDivElement, DocumentCoverCardProps>(
  ({ note, selected, className, onClick, ...props }, ref) => {
    const index = useNotesStore((s) => s.index);
    const previewMode = useNotesStore((s) => s.previewMode);

    const cached = coverPreviewCache.get(note.id);
    const hasFreshCache = cached?.updatedAt === note.updatedAt;

    const [previewBlocks, setPreviewBlocks] = React.useState<unknown[] | null>(() =>
      hasFreshCache ? cached.blocks : cached?.blocks ?? null,
    );
    const [fallbackText, setFallbackText] = React.useState<string>(() =>
      hasFreshCache ? cached.fallbackText : cached?.fallbackText ?? '',
    );

    React.useEffect(() => {
      const existing = coverPreviewCache.get(note.id);
      if (existing && existing.updatedAt === note.updatedAt) {
        setPreviewBlocks(existing.blocks);
        setFallbackText(existing.fallbackText);
        return;
      }

      let isMounted = true;
      db.getNoteContent(note.id, note.notebookId)
        .then((fullContent) => {
          if (!isMounted) return;
          let nextBlocks: unknown[] | null = null;
          let nextFallback = '';

          if (typeof fullContent === 'string') {
            nextFallback = fullContent.replace(/<[^>]*>?/gm, '');
          } else if (Array.isArray(fullContent)) {
            nextBlocks = fullContent.slice(0, MAX_COVER_PREVIEW_BLOCKS);
          } else if (fullContent && typeof fullContent === 'object' && 'content' in fullContent) {
            const c = (fullContent as { content: unknown }).content;
            if (Array.isArray(c)) {
              nextBlocks = c.slice(0, MAX_COVER_PREVIEW_BLOCKS);
            }
          } else {
            nextFallback = 'No content';
          }

          coverPreviewCache.set(note.id, {
            updatedAt: note.updatedAt,
            blocks: nextBlocks,
            fallbackText: nextFallback,
          });
          setPreviewBlocks(nextBlocks);
          setFallbackText(nextFallback);
        })
        .catch(() => {
          if (isMounted) {
            setFallbackText('');
            setPreviewBlocks(null);
          }
        });
      return () => {
        isMounted = false;
      };
    }, [note.id, note.notebookId, note.updatedAt]);

    const notebookName = React.useMemo(() => {
      if (!note.notebookId) return 'Unknown';
      return index?.notebooks.find((n) => n.id === note.notebookId)?.name ?? note.notebookId;
    }, [index?.notebooks, note.notebookId]);

    const coverSrc =
      note.coverImage &&
      (note.coverImage.startsWith('http') ||
      note.coverImage.startsWith('data:') ||
      note.coverImage.startsWith('asset:')
        ? note.coverImage
        : convertFileSrc(note.coverImage));

    return (
      <Card
        ref={ref}
        onClick={onClick}
        {...props}
        className={cn(
          'w-full text-left rounded-xl transition-all duration-200 overflow-hidden group cursor-pointer select-none flex flex-col gap-0 relative',
          selected
            ? 'bg-muted border-ring ring-2 ring-ring/50'
            : 'bg-background border-border hover:border-border shadow-sm hover:shadow-md',
          'p-0',
          className,
        )}
      >
        <Box className="w-full aspect-square relative overflow-hidden bg-muted border-b border-border/50 shrink-0">
          {coverSrc && previewMode === 'cover' ? (
            <img
              src={coverSrc}
              alt={note.title || 'Cover'}
              className="absolute inset-0 w-full h-full object-cover"
            />
          ) : previewBlocks && previewBlocks.length > 0 ? (
            <Box className="flex-1 w-full h-full relative overflow-hidden bg-background p-2">
              <StaticNotePreview blocks={previewBlocks} className="h-full" />
              <Box className="absolute bottom-0 left-0 right-0 h-14 bg-gradient-to-t from-background to-transparent z-20 pointer-events-none" />
            </Box>
          ) : fallbackText ? (
            <Box className="flex-1 w-full h-full relative overflow-hidden p-4 bg-background">
              <Text
                size="sm"
                className="text-muted-foreground line-clamp-[10] leading-relaxed relative z-10"
              >
                {fallbackText}
              </Text>
              <Box className="absolute bottom-0 left-0 right-0 h-12 bg-gradient-to-t from-background to-transparent z-20 pointer-events-none" />
            </Box>
          ) : (
            <Flex
              align="center"
              justify="center"
              className="w-full h-full bg-accent/50 text-muted-foreground/30"
            >
              <IconFileText size="48" strokeWidth={1} />
            </Flex>
          )}
        </Box>

        <Box className="p-3 shrink-0 flex flex-col justify-center">
          <Text className="font-semibold text-base line-clamp-1">
            {note.title || 'Untitled Note'}
          </Text>
          <Flex align="center" className="mt-1 text-muted-foreground">
            <IconFolder strokeWidth={1.5} size="14" className="opacity-70" />
            <Text size="xs" className="truncate ml-1.5">
              {notebookName}
            </Text>
            <Text size="xs" className="opacity-50 mx-1.5">
              •
            </Text>
            <Text size="xs" className="shrink-0">
              {formatRelativeCoverDate(note.updatedAt)}
            </Text>
          </Flex>
        </Box>
      </Card>
    );
  },
);

DocumentCoverCard.displayName = 'DocumentCoverCard';
