import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { searchIndexService, type SearchResult } from '@/services/searchIndexService';
import { useCommandPaletteStore } from '@/stores/useCommandPaletteStore';
import { useNotesStore } from '@/stores/useNotesStore';
import { Box } from '@/components/ui/Box';
import { CommandDialog, CommandInput, CommandList } from '@/components/ui/command';
import { Flex } from '@/components/ui/Flex';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Text } from '@/components/ui/Text';
import { CommandPaletteTabsBody, removeDiacritics, type TagCountEntry } from './commandPaletteItems';

const PALETTE_TABS = [
  { value: 'all', label: 'All' },
  { value: 'title', label: 'Title' },
  { value: 'tags', label: 'Tags' },
  { value: 'content', label: 'Content' },
] as const;

const FOOTER_HINTS = [
  { keys: '↑↓', label: 'navigate' },
  { keys: '↵', label: 'open' },
  { keys: 'Esc', label: 'close' },
] as const;

const TAB_TRIGGER_CLASS =
  'data-[state=active]:bg-muted/50 data-[state=active]:shadow-none hover:bg-muted/30 active:bg-muted/40 data-[state=open]:bg-muted/30';

function computeTagCounts(notes?: Array<{ isTrashed?: boolean; tags?: string[] }>): TagCountEntry[] {
  const counts = new Map<string, number>();
  for (const note of notes ?? []) {
    if (note.isTrashed) continue;
    for (const tag of note.tags ?? []) {
      counts.set(tag, (counts.get(tag) ?? 0) + 1);
    }
  }
  return Array.from(counts.entries())
    .map(([tag, count]) => ({ tag, count }))
    .sort((a, b) => b.count - a.count);
}

export function CommandPalette() {
  const { isOpen, close } = useCommandPaletteStore(
    useShallow((s) => ({
      isOpen: s.isOpen,
      close: s.close,
    })),
  );
  const openNote = useNotesStore((s) => s.openNote);
  const index = useNotesStore((s) => s.index);

  const [query, setQuery] = useState('');
  const [results, setResults] = useState<SearchResult[]>([]);
  const [isIndexing, setIsIndexing] = useState(false);
  const [activeTab, setActiveTab] = useState('all');
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!isOpen) return;
    if (searchIndexService.isReady) {
      setResults(searchIndexService.search(query));
      return;
    }
    if (!index?.notes) return;
    setIsIndexing(true);

    void import('@/api/db').then(({ db }) => {
      searchIndexService
        .buildIndex(index.notes, (noteId) => db.getNoteContent(noteId))
        .then(() => {
          setIsIndexing(false);
          setResults(searchIndexService.search(query));
        })
        .catch((err) => {
          console.warn('[CommandPalette] Failed to build search index:', err);
          setIsIndexing(false);
        });
    });
  }, [isOpen, index?.notes, query]);

  useEffect(() => {
    if (!isOpen) return;
    setResults(searchIndexService.search(query));
  }, [query, isOpen]);

  const handleSelect = useCallback(
    (noteId: string) => {
      close();
      setQuery('');
      openNote(noteId).catch((err) => {
        console.warn('[CommandPalette] Failed to open note:', err);
      });
    },
    [close, openNote],
  );

  const handleOpenChange = useCallback(
    (shouldOpen: boolean) => {
      if (!shouldOpen) {
        close();
        setQuery('');
      }
    },
    [close],
  );

  const notebookNames = useMemo(() => {
    return (
      index?.notebooks.reduce<Record<string, string>>((acc, nb) => {
        acc[nb.id] = nb.name;
        return acc;
      }, {}) ?? {}
    );
  }, [index?.notebooks]);

  const tagCounts = useMemo(() => computeTagCounts(index?.notes), [index?.notes]);

  const titleResults = useMemo(
    () => (query ? results.filter((r) => r.matches?.some((m) => m.key === 'title')) : results),
    [results, query],
  );

  const contentResults = useMemo(
    () => (query ? results.filter((r) => r.matches?.some((m) => m.key === 'plainText')) : results),
    [results, query],
  );

  const filteredTags = useMemo(() => {
    if (!query) return tagCounts;
    const normalizedQuery = removeDiacritics(query.toLowerCase());
    return tagCounts.filter((t) => removeDiacritics(t.tag.toLowerCase()).includes(normalizedQuery));
  }, [query, tagCounts]);

  const hasAnyResults = results.length > 0 || filteredTags.length > 0;

  return (
    <CommandDialog
      open={isOpen}
      onOpenChange={handleOpenChange}
      title="Search"
      description="Find notes, by title, content, or tag"
      shouldFilter={false}
    >
      <CommandInput ref={inputRef} placeholder="Search notes…" value={query} onValueChange={setQuery} />

      <Tabs value={activeTab} onValueChange={setActiveTab} className="w-full">
        <TabsList className="w-full justify-start rounded-none border-b border-border bg-muted/50 px-4 py-1 gap-4">
          {PALETTE_TABS.map((tab) => (
            <TabsTrigger key={tab.value} value={tab.value} className={TAB_TRIGGER_CLASS}>
              {tab.label}
            </TabsTrigger>
          ))}
        </TabsList>

        <CommandList className="max-h-96">
          <CommandPaletteTabsBody
            query={query}
            isIndexing={isIndexing}
            hasAnyResults={hasAnyResults}
            titleResults={titleResults}
            contentResults={contentResults}
            filteredTags={filteredTags}
            notebookNames={notebookNames}
            onSelectNote={handleSelect}
            onSelectTag={setQuery}
          />
        </CommandList>
      </Tabs>

      <Box className="border-t border-border px-4 py-2">
        <Flex align="center" justify="between">
          <Text size="xs" className="text-muted-foreground">
            {searchIndexService.isReady ? `${searchIndexService.size} notes indexed` : 'Building index…'}
          </Text>
          <Flex align="center" className="gap-3">
            {FOOTER_HINTS.map((hint) => (
              <Flex key={hint.keys} align="center" className="gap-1">
                <Box className="bg-muted text-muted-foreground px-1.5 py-0.5 rounded text-xs font-mono">
                  {hint.keys}
                </Box>
                <Text size="xs" className="text-muted-foreground">
                  {hint.label}
                </Text>
              </Flex>
            ))}
          </Flex>
        </Flex>
      </Box>
    </CommandDialog>
  );
}
