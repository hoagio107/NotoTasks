import { useMemo, useState } from 'react';
import { FileText, LayoutTemplate, Search } from 'lucide-react';
import { useShallow } from 'zustand/react/shallow';
import { useNotesStore } from '@/stores/useNotesStore';
import {
  Carousel,
  CarouselContent,
  CarouselDots,
  CarouselItem,
  CarouselNext,
  CarouselPrevious,
} from '@/components/ui/carousel';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { CARD_STYLES, type CardStyle } from './cardBlockTypes';

function CardStylePreview({ style, isSelected }: { style: CardStyle; isSelected: boolean }) {
  const wrapperClass = `relative overflow-hidden rounded-xl border transition-all duration-200 ${
    isSelected
      ? 'bg-muted border-ring ring-2 ring-ring/50 scale-105'
      : 'bg-background border-border shadow-sm group-hover:border-primary/50'
  }`;

  switch (style) {
    case 'vertical-small':
      return (
        <div className={`w-32 h-40 p-3.5 flex flex-col gap-3 ${wrapperClass}`}>
          <div className="w-10 h-10 rounded-full border border-border/80 bg-foreground/5 flex items-center justify-center overflow-hidden shrink-0">
            <div className="w-6 h-6 bg-foreground/15 rounded-sm mt-5" />
          </div>
          <div>
            <div className="font-bold text-[11px] text-foreground/90 mb-1 tracking-tight">Card Title</div>
            <div className="text-[8px] leading-[12px] text-muted-foreground/70 font-medium">
              Preview of the page will be displayed here. Click to add content.
            </div>
          </div>
        </div>
      );
    case 'horizontal-small':
    case 'horizontal-medium': {
      const cardHeightClass = style === 'horizontal-small' ? 'h-32' : 'h-40';
      const thumbSizeClass = style === 'horizontal-small' ? 'w-24 h-16' : 'w-28 h-20';
      return (
        <div className={`w-44 ${cardHeightClass} flex overflow-hidden ${wrapperClass}`}>
          <div className="flex-1 p-3">
            <div className="font-bold text-[11px] text-foreground/90 mb-1 tracking-tight relative z-10">
              Card Title
            </div>
          </div>
          <div
            className={`absolute right-0 bottom-0 ${thumbSizeClass} rounded-tl-lg overflow-hidden border-l border-t border-border/60 bg-background translate-x-1 translate-y-1`}
          >
            <div className="w-full h-full bg-muted/50 rounded-tl-lg flex flex-col justify-center gap-1.5 p-2 border-l border-t border-border/50">
              <div className="w-1/2 h-1.5 bg-foreground/20 rounded-full" />
              <div className="w-full h-1 bg-foreground/10 rounded-full mt-1" />
              <div className="w-5/6 h-1 bg-foreground/10 rounded-full" />
              <div className="w-4/6 h-1 bg-foreground/10 rounded-full" />
            </div>
          </div>
        </div>
      );
    }
    case 'horizontal-large':
      return (
        <div className={`w-56 h-24 flex items-center overflow-hidden ${wrapperClass}`}>
          <div className="flex-1 p-3 pr-2">
            <div className="font-bold text-[11px] text-foreground/90 mb-1 tracking-tight">Card Title</div>
            <div className="text-[8px] leading-[11px] text-muted-foreground/70 font-medium line-clamp-2">
              Preview of the page will be displayed here. Click to add content.
            </div>
          </div>
          <div className="absolute right-0 bottom-0 w-24 h-16 rounded-tl-lg overflow-hidden border-t border-l border-border/60 bg-background translate-x-1.5 translate-y-1.5">
            <div className="w-full h-full bg-muted/50 rounded-tl-lg flex flex-col justify-center gap-1.5 p-2 border-t border-l border-border/50">
              <div className="w-1/2 h-1.5 bg-foreground/20 rounded-full" />
              <div className="w-full h-1 bg-foreground/10 rounded-full mt-1" />
              <div className="w-5/6 h-1 bg-foreground/10 rounded-full" />
              <div className="w-4/6 h-1 bg-foreground/10 rounded-full" />
            </div>
          </div>
        </div>
      );
    case 'featured':
      return (
        <div className={`w-64 h-32 flex items-center ${wrapperClass}`}>
          <div className="p-4 w-1/2">
            <div className="font-bold text-xs text-foreground/90 mb-1 tracking-tight">Card Title</div>
            <div className="text-[9px] leading-[13px] text-muted-foreground/70 font-medium line-clamp-3">
              Preview of the page will be displayed here. Click to add content.
            </div>
          </div>
          <div className="absolute right-3 top-3 bottom-3 w-28 bg-muted/40 rounded-lg p-2.5 flex flex-col gap-2 shadow-lg border border-border/50 transform -rotate-2">
            <div className="w-10 h-2 bg-foreground/20 rounded-full mb-1" />
            <div className="w-full h-1.5 bg-foreground/10 rounded-full" />
            <div className="w-5/6 h-1.5 bg-foreground/10 rounded-full" />
            <div className="w-full h-1.5 bg-foreground/10 rounded-full mt-1.5" />
            <div className="w-4/5 h-1.5 bg-foreground/10 rounded-full" />
            <div className="w-full h-1.5 bg-foreground/10 rounded-full" />
          </div>
        </div>
      );
    default:
      return null;
  }
}

export interface CardFormattingToolbarProps {
  block: { props: Record<string, unknown>; [key: string]: unknown };
  editor: { updateBlock: (...args: never[]) => unknown };
}

export function CardFormattingToolbar({ block, editor }: CardFormattingToolbarProps) {
  const displayStyle = (block.props.displayStyle as CardStyle | undefined) ?? 'vertical-small';
  const currentStyleLabel = CARD_STYLES.find((s) => s.value === displayStyle)?.label ?? 'Style';

  const { index, activeNoteId } = useNotesStore(
    useShallow((s) => ({ index: s.index, activeNoteId: s.activeNoteId })),
  );
  const [searchQuery, setSearchQuery] = useState('');
  const [isSearchOpen, setIsSearchOpen] = useState(false);

  const searchResults = useMemo(() => {
    if (!index) return [];
    const activeNotes = index.notes.filter(
      (n) => !n.isTrashed && !n.isTemplate && n.id !== activeNoteId,
    );
    if (!searchQuery.trim()) return activeNotes.slice(0, 10);
    const lowerQ = searchQuery.toLowerCase();
    return activeNotes.filter((n) => n.title.toLowerCase().includes(lowerQ)).slice(0, 10);
  }, [index, searchQuery, activeNoteId]);

  const applyCardUpdate = (nextProps: Record<string, unknown>) => {
    const updater = editor as unknown as {
      updateBlock: (target: unknown, update: unknown) => void;
    };
    updater.updateBlock(block, { type: 'card', props: nextProps });
  };

  return (
    <div className="flex items-center gap-1 px-1">
      <div className="w-px h-4 bg-border mx-1" />
      <Popover>
        <PopoverTrigger asChild>
          <button
            type="button"
            className="px-2 py-1.5 rounded text-xs font-medium hover:bg-muted active:scale-95 text-foreground transition-colors flex items-center gap-1.5"
          >
            <LayoutTemplate size="14" />
            {currentStyleLabel}
          </button>
        </PopoverTrigger>
        <PopoverContent className="w-96 p-3" sideOffset={8}>
          <div className="text-sm font-semibold mb-3">Choose Style</div>
          <Carousel opts={{ align: 'start' }} className="w-full px-8 pb-1">
            <CarouselContent>
              {CARD_STYLES.map((style) => (
                <CarouselItem key={style.value} className="basis-full">
                  <div
                    onClick={() => applyCardUpdate({ displayStyle: style.value })}
                    className="cursor-pointer group flex flex-col items-center justify-center gap-4 pt-4 pb-2 active:scale-95 transition-transform"
                  >
                    <div className="h-44 flex items-center justify-center w-full">
                      <CardStylePreview
                        style={style.value}
                        isSelected={displayStyle === style.value}
                      />
                    </div>
                    <div
                      className={`text-sm font-semibold text-center transition-colors ${
                        displayStyle === style.value
                          ? 'text-foreground'
                          : 'text-muted-foreground group-hover:text-foreground'
                      }`}
                    >
                      {style.label}
                    </div>
                  </div>
                </CarouselItem>
              ))}
            </CarouselContent>
            <CarouselPrevious variant="ghost" className="-left-1 w-7 h-7 bg-transparent hover:bg-transparent" />
            <CarouselNext variant="ghost" className="-right-1 w-7 h-7 bg-transparent hover:bg-transparent" />
            <div className="mt-3">
              <CarouselDots />
            </div>
          </Carousel>
        </PopoverContent>
      </Popover>
      <div className="w-px h-4 bg-border mx-1" />
      <Popover open={isSearchOpen} onOpenChange={setIsSearchOpen}>
        <PopoverTrigger asChild>
          <button
            type="button"
            title="Change Document"
            className="px-2 py-1.5 rounded text-xs font-medium hover:bg-muted active:scale-95 text-foreground transition-colors flex items-center gap-1.5"
          >
            <Search size="14" /> Change
          </button>
        </PopoverTrigger>
        <PopoverContent className="w-72 p-0" sideOffset={8}>
          <div className="p-2 border-b border-border bg-muted/20 flex items-center gap-2">
            <Search className="w-4 h-4 text-muted-foreground" />
            <input
              autoFocus
              placeholder="Search document..."
              className="bg-transparent border-none outline-none text-sm flex-1 text-foreground"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />
          </div>
          <div className="max-h-60 overflow-y-auto p-1.5 flex flex-col gap-0.5">
            {searchResults.length === 0 ? (
              <div className="text-center py-6 text-sm text-muted-foreground">No documents found</div>
            ) : (
              searchResults.map((note) => (
                <div
                  key={note.id}
                  onClick={() => {
                    applyCardUpdate({ noteId: note.id });
                    setIsSearchOpen(false);
                    setSearchQuery('');
                  }}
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
        </PopoverContent>
      </Popover>
    </div>
  );
}
