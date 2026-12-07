import {
  IconList,
  IconSquareCheck,
  IconPaperclip,
  IconSearch,
  IconPhoto,
  IconEye,
  IconPencil,
} from '@tabler/icons-react';
import type React from 'react';
import { useState, useEffect, useRef } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Flex } from '@/components/ui/Flex';
import { ActionArea } from '@/components/ui/ActionArea';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { ImagePicker } from '@/components/ui/image-picker';
import { Dialog, DialogContent } from '@/components/ui/dialog';
import { useNotesStore } from '@/stores/useNotesStore';
import { useEditorSidebarData } from '@/hooks/useEditorSidebarData';
import type { NoteMetadata } from '@/api/db';
import { SCROLL_HIGHLIGHT_DURATION_MS, SEARCH_FOCUS_DELAY_MS } from '@/constants/timeout';
import {
  EditorAttachmentsPanel,
  EditorFindPanel,
  EditorTasksPanel,
  EditorTocPanel,
} from './EditorSidebarTabs';

const TAB_TRIGGER_CLS =
  'rounded-md data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all';

function findCurrentActiveHeadingId(ids: string[]): string | null {
  const headingElements = ids
    .map((id) => document.querySelector(`[data-id="${id}"]`))
    .filter(Boolean) as HTMLElement[];
  if (headingElements.length === 0) return null;

  const offset = 150;
  for (let i = headingElements.length - 1; i >= 0; i--) {
    if (headingElements[i].getBoundingClientRect().top <= offset) {
      return headingElements[i].getAttribute('data-id');
    }
  }
  return headingElements[0].getAttribute('data-id');
}

function useActiveHeadingTracker(toc: { id: string }[], activeNoteId?: string): string | null {
  const [activeHeadingId, setActiveHeadingId] = useState<string | null>(null);

  useEffect(() => {
    setActiveHeadingId(null);
  }, [activeNoteId]);

  useEffect(() => {
    if (toc.length === 0) return;
    let isTicking = false;
    const ids = toc.map((item) => item.id);

    const handleScroll = () => {
      if (isTicking) return;
      isTicking = true;
      requestAnimationFrame(() => {
        setActiveHeadingId(findCurrentActiveHeadingId(ids));
        isTicking = false;
      });
    };

    window.addEventListener('scroll', handleScroll, true);
    handleScroll();
    return () => window.removeEventListener('scroll', handleScroll, true);
  }, [toc]);

  return activeHeadingId;
}

function EditorSidebarHeader({
  activeNote,
  updateNoteMetadata,
}: {
  activeNote: NoteMetadata | null | undefined;
  updateNoteMetadata: (id: string, meta: Partial<NoteMetadata>) => void;
}) {
  const [isViewModalOpen, setIsViewModalOpen] = useState(false);
  const hasImageIcon = Boolean(
    activeNote?.icon && (activeNote.icon.startsWith('data:image') || activeNote.icon.startsWith('http')),
  );

  return (
    <Flex align="center" className="p-4 gap-3">
      {hasImageIcon && activeNote ? (
        <Box className="h-12 w-12 rounded-xl border border-border shadow-sm relative group overflow-hidden shrink-0">
          <Box as="img" src={activeNote.icon} alt="Avatar" className="w-full h-full object-cover" />
          <Flex
            direction="row"
            align="center"
            justify="center"
            className="absolute inset-0 bg-muted/80 opacity-0 group-hover:opacity-100 transition-opacity"
          >
            <ActionArea
              onClick={(e: React.MouseEvent) => {
                e.stopPropagation();
                setIsViewModalOpen(true);
              }}
              className="text-foreground hover:text-foreground hover:bg-accent transition-colors font-medium cursor-pointer bg-transparent h-full flex items-center justify-center flex-1 border-r border-border/50 rounded-none backdrop-blur-sm active:scale-95 p-0"
              title="View"
            >
              <IconEye className="w-4 h-4" />
            </ActionArea>
            <ImagePicker
              onSelect={(imageUrl) => updateNoteMetadata(activeNote.id, { icon: imageUrl })}
              trigger={
                <ActionArea
                  className="text-foreground hover:text-foreground hover:bg-accent transition-colors font-medium cursor-pointer bg-transparent h-full flex items-center justify-center flex-1 rounded-none backdrop-blur-sm active:scale-95 p-0"
                  title="Change"
                >
                  <IconPencil className="w-4 h-4" />
                </ActionArea>
              }
            />
          </Flex>

          <Dialog open={isViewModalOpen} onOpenChange={setIsViewModalOpen}>
            <DialogContent className="max-w-3xl overflow-hidden p-0 border-none flex items-center justify-center bg-transparent ring-0 shadow-none">
              <Box as="img" src={activeNote.icon} alt="Full Avatar" className="w-full h-auto h-5/6 object-contain rounded-xl" />
            </DialogContent>
          </Dialog>
        </Box>
      ) : (
        <ImagePicker
          onSelect={(imageUrl) => {
            if (activeNote) updateNoteMetadata(activeNote.id, { icon: imageUrl });
          }}
          trigger={
            <ActionArea className="h-12 w-12 rounded-xl bg-transparent border border-border shadow-sm flex items-center justify-center hover:bg-accent transition-colors shrink-0 cursor-pointer overflow-hidden p-0 relative group active:scale-95">
              {activeNote?.icon ? (
                <Text as="span" size="2xl">
                  {activeNote.icon}
                </Text>
              ) : (
                <IconPhoto className="w-5 h-5" />
              )}
            </ActionArea>
          }
        />
      )}
      <Flex direction="col" className="overflow-hidden">
        <Text as="h2" className="text-sm font-medium truncate">
          {activeNote?.title || 'Untitled'}
        </Text>
        <Flex align="center" className="text-xs text-muted-foreground opacity-80 mt-0.5 gap-1">
          <Text as="span" className="truncate">
            In Personal Space
          </Text>
          <Text as="span">•</Text>
          <Text as="span" className="shrink-0">
            Just Now
          </Text>
        </Flex>
      </Flex>
    </Flex>
  );
}

export function EditorInfoSidebarContent() {
  const [activeTab, setActiveTab] = useState('toc');
  const activeNote = useNotesStore((state) => state.activeNote());
  const { updateNoteMetadata } = useNotesStore(useShallow((s) => ({ updateNoteMetadata: s.updateNoteMetadata })));
  const { toc, tocTree, tasks, attachments, searchIndex } = useEditorSidebarData();
  const activeHeadingId = useActiveHeadingTracker(toc, activeNote?.id);
  const searchInputRef = useRef<HTMLInputElement>(null);

  const scrollToBlock = (id: string) => {
    const el = document.querySelector(`[data-id="${id}"]`);
    if (!el) return;
    const scrollContainer = document.getElementById('editor-scroll-container');
    if (scrollContainer) {
      scrollContainer.dataset.programmaticScroll = 'true';
    }
    el.scrollIntoView({ behavior: 'smooth', block: 'center' });
    el.classList.add('bg-accent/30', 'transition-colors', 'duration-500');
    setTimeout(() => {
      if (scrollContainer) {
        delete scrollContainer.dataset.programmaticScroll;
      }
      el.classList.remove('bg-accent/30', 'transition-colors', 'duration-500');
    }, SCROLL_HIGHLIGHT_DURATION_MS);
  };

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === 'f') {
        e.preventDefault();
        setActiveTab('find');
        setTimeout(() => {
          searchInputRef.current?.focus();
        }, SEARCH_FOCUS_DELAY_MS);
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);

  return (
    <Flex direction="col" className="w-full h-full">
      <EditorSidebarHeader activeNote={activeNote} updateNoteMetadata={updateNoteMetadata} />

      <Tabs value={activeTab} onValueChange={setActiveTab} className="flex-1 flex flex-col min-h-0">
        <Box className="px-4 pb-0">
          <TabsList className="w-full h-9 bg-black/5 dark:bg-white/10 grid grid-cols-4 p-1 rounded-lg">
            <TabsTrigger value="toc" className={TAB_TRIGGER_CLS}>
              <IconList strokeWidth={1.5} className="h-4 w-4" />
            </TabsTrigger>
            <TabsTrigger value="todo" className={TAB_TRIGGER_CLS}>
              <IconSquareCheck strokeWidth={1.5} className="h-4 w-4" />
            </TabsTrigger>
            <TabsTrigger value="attachments" className={TAB_TRIGGER_CLS}>
              <IconPaperclip strokeWidth={1.5} className="h-4 w-4" />
            </TabsTrigger>
            <TabsTrigger value="find" className={TAB_TRIGGER_CLS}>
              <IconSearch strokeWidth={1.5} className="h-4 w-4" />
            </TabsTrigger>
          </TabsList>
        </Box>

        <Box className="flex-1 overflow-y-auto px-2 pb-2 pt-0">
          <TabsContent value="toc" className="m-0 h-full">
            <EditorTocPanel tocTree={tocTree} scrollToBlock={scrollToBlock} activeHeadingId={activeHeadingId} />
          </TabsContent>
          <TabsContent value="todo" className="m-0 h-full">
            <EditorTasksPanel tasks={tasks} scrollToBlock={scrollToBlock} />
          </TabsContent>
          <TabsContent value="attachments" className="m-0 h-full">
            <EditorAttachmentsPanel attachments={attachments} scrollToBlock={scrollToBlock} />
          </TabsContent>
          <TabsContent value="find" className="m-0 h-full">
            <EditorFindPanel
              searchInputRef={searchInputRef}
              searchIndex={searchIndex}
              scrollToBlock={scrollToBlock}
            />
          </TabsContent>
        </Box>
      </Tabs>
    </Flex>
  );
}
