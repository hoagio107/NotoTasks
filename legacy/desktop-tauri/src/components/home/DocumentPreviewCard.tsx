import React from 'react';
import { IconFolder } from '@tabler/icons-react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { db, type NoteMetadata } from '@/api/db';
import { cn } from '@/lib/utils';
import { useNotesStore } from '@/stores/useNotesStore';
import { Box } from '../ui/Box';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '../ui/card';
import { Flex } from '../ui/Flex';
import { Text } from '../ui/Text';
import { StaticNotePreview } from './StaticNotePreview';

export const DocumentPreviewCardHeader = React.forwardRef<
  HTMLDivElement,
  React.ComponentProps<typeof CardHeader>
>(({ className, ...props }, ref) => (
  <CardHeader
    ref={ref}
    className={cn('p-[var(--card-spacing)] pb-3 shrink-0 gap-0', className)}
    {...props}
  />
));
DocumentPreviewCardHeader.displayName = 'DocumentPreviewCardHeader';

interface DocumentPreviewCardProps extends React.ComponentProps<'div'> {
  note: NoteMetadata;
  selected?: boolean;
}

interface CachedNotePreview {
  updatedAt: number;
  blocks: unknown[] | null;
  fallbackText: string;
}

const MAX_PREVIEW_BLOCKS = 8;
const previewCache = new Map<string, CachedNotePreview>();

function formatRelativeNoteDate(timestamp: number): string {
  const diffDays = Math.floor((Date.now() - timestamp) / (1000 * 60 * 60 * 24));
  if (diffDays <= 0) return 'Today';
  if (diffDays === 1) return 'Yesterday';
  if (diffDays < 7) return `${diffDays} days ago`;
  if (diffDays < 30) return `${Math.floor(diffDays / 7)} weeks ago`;
  if (diffDays < 365) return `${Math.floor(diffDays / 30)} months ago`;
  return `Updated ${Math.floor(diffDays / 365)} years ago`;
}

export const DocumentPreviewCard = React.forwardRef<HTMLDivElement, DocumentPreviewCardProps>(
  ({ note, selected, className, onClick, ...props }, ref) => {
    const index = useNotesStore((s) => s.index);
    const previewMode = useNotesStore((s) => s.previewMode);

    const cached = previewCache.get(note.id);
    const hasFreshCache = cached?.updatedAt === note.updatedAt;

    const [previewBlocks, setPreviewBlocks] = React.useState<unknown[] | null>(() =>
      hasFreshCache ? cached.blocks : cached?.blocks ?? null,
    );
    const [fallbackText, setFallbackText] = React.useState<string>(() =>
      hasFreshCache ? cached.fallbackText : cached?.fallbackText ?? '',
    );

    React.useEffect(() => {
      const existing = previewCache.get(note.id);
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
            nextBlocks = fullContent.slice(0, MAX_PREVIEW_BLOCKS);
          } else if (fullContent && typeof fullContent === 'object' && 'content' in fullContent) {
            const c = (fullContent as { content: unknown }).content;
            if (Array.isArray(c)) {
              nextBlocks = c.slice(0, MAX_PREVIEW_BLOCKS);
            }
          } else {
            nextFallback = 'No content';
          }

          previewCache.set(note.id, {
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
          'aspect-[3/4] w-full text-left rounded-xl transition-all duration-200 overflow-hidden group cursor-pointer select-none gap-0 relative',
          selected
            ? 'bg-muted border-ring ring-2 ring-ring/50'
            : 'bg-background border-border hover:border-border shadow-sm hover:shadow-md',
          '[--card-spacing:--spacing(4)] p-0',
          className,
        )}
      >
        <DocumentPreviewCardHeader>
          <CardTitle className="line-clamp-1 text-base">{note.title || 'Untitled Note'}</CardTitle>
          <CardDescription>
            <Flex align="center" className="pb-3 border-b border-border mt-1">
              <IconFolder strokeWidth={1.5} size="14" className="opacity-70" />
              <Text size="xs" className="truncate ml-1.5">
                {notebookName}
              </Text>
              <Text size="xs" className="opacity-50 mx-1.5">
                •
              </Text>
              <Text size="xs" className="shrink-0">
                {formatRelativeNoteDate(note.updatedAt)}
              </Text>
            </Flex>
          </CardDescription>
        </DocumentPreviewCardHeader>

        <CardContent className="px-[var(--card-spacing)] pb-[var(--card-spacing)] flex-1 relative flex flex-col min-h-0">
          {coverSrc && previewMode === 'cover' ? (
            <Box className="flex-1 w-full relative rounded-xl overflow-hidden bg-muted border border-border/50">
              <img
                src={coverSrc}
                alt={note.title || 'Cover'}
                className="absolute inset-0 w-full h-full object-cover"
              />
            </Box>
          ) : previewBlocks && previewBlocks.length > 0 ? (
            <Box className="flex-1 relative overflow-hidden bg-background rounded-xl border border-border/20">
              <StaticNotePreview blocks={previewBlocks} className="h-full" />
              <Box className="absolute bottom-0 left-0 right-0 h-14 bg-gradient-to-t from-background to-transparent z-20 pointer-events-none" />
            </Box>
          ) : (
            <Box className="flex-1 relative overflow-hidden">
              <Text
                size="sm"
                className="text-muted-foreground line-clamp-6 leading-relaxed relative z-10"
              >
                {fallbackText}
              </Text>
              <Box className="absolute bottom-0 left-0 right-0 h-12 bg-gradient-to-t from-background to-transparent z-20 pointer-events-none" />
            </Box>
          )}
        </CardContent>
      </Card>
    );
  },
);

DocumentPreviewCard.displayName = 'DocumentPreviewCard';
