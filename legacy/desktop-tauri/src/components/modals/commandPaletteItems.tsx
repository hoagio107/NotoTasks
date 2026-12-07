import React from 'react';
import {
  IconAlignLeft,
  IconChevronRight,
  IconFileText,
  IconFolder,
  IconHash,
  IconHome,
} from '@tabler/icons-react';
import type { SearchResult } from '@/services/searchIndexService';
import { Box } from '@/components/ui/Box';
import { CommandEmpty, CommandGroup, CommandItem } from '@/components/ui/command';
import { Flex } from '@/components/ui/Flex';
import { TabsContent } from '@/components/ui/tabs';
import { Text } from '@/components/ui/Text';

export function removeDiacritics(str: string): string {
  return str.normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/g, 'd').replace(/Đ/g, 'D');
}

function buildHighlightedRuns(text: string, matches: readonly [number, number][]) {
  const chars = text.split('');
  const isHighlighted = new Array<boolean>(chars.length).fill(false);
  for (const [start, end] of matches) {
    for (let i = start; i <= end && i < chars.length; i++) {
      isHighlighted[i] = true;
    }
  }

  const parts: { text: string; isBold: boolean; key: string }[] = [];
  let currentText = chars[0];
  let isCurrentBold = isHighlighted[0];
  let offset = 0;

  for (let i = 1; i < chars.length; i++) {
    if (isHighlighted[i] === isCurrentBold) {
      currentText += chars[i];
    } else {
      parts.push({ text: currentText, isBold: isCurrentBold, key: `${offset}-${isCurrentBold ? 'b' : 'n'}` });
      offset += currentText.length;
      currentText = chars[i];
      isCurrentBold = isHighlighted[i];
    }
  }
  parts.push({ text: currentText, isBold: isCurrentBold, key: `${offset}-${isCurrentBold ? 'b' : 'n'}` });
  return parts;
}

export function HighlightedText({ text, matches }: { text: string; matches?: readonly [number, number][] }) {
  if (!matches || matches.length === 0 || !text) {
    return <>{text}</>;
  }
  const runs = buildHighlightedRuns(text, matches);
  return (
    <>
      {runs.map((part) =>
        part.isBold ? (
          <Text as="span" key={part.key} weight="semibold" className="text-foreground-primary">
            {part.text}
          </Text>
        ) : (
          <Text as="span" key={part.key}>
            {part.text}
          </Text>
        ),
      )}
    </>
  );
}

export function TitleResultItem({
  result,
  notebookName,
  onSelect,
}: {
  result: SearchResult;
  notebookName: string;
  onSelect: () => void;
}) {
  const { item, matches } = result;
  const titleMatches = matches?.filter((m) => m.key === 'title').flatMap((m) => m.indices as [number, number][]);
  const parts = item.notebookId ? item.notebookId.split('/').filter(Boolean) : [];

  return (
    <CommandItem value={`title-${item.id}`} onSelect={onSelect} className="group flex items-center gap-3 py-2 px-3">
      <Flex align="center" justify="center" className="w-9 h-9 rounded-md bg-muted/50 text-muted-foreground shrink-0">
        <IconFileText strokeWidth={1.5} className="w-4 h-4" />
      </Flex>
      <Flex direction="col" className="flex-1 overflow-hidden">
        <Text size="sm" weight="medium" className="text-foreground truncate">
          <HighlightedText text={item.title || 'Untitled'} matches={titleMatches} />
        </Text>
        <Flex className="mt-0.5 text-muted-foreground" align="center" gap="xs">
          <IconHome size="10" className="opacity-70" />
          {parts.map((part, partIdx) => (
            <React.Fragment key={`${item.id}-${part}-${partIdx}`}>
              <IconChevronRight size="10" className="opacity-50" />
              <Flex align="center" gap="xs">
                <IconFolder size="10" className="opacity-70" />
                <Text size="xs" className="opacity-70">
                  {part}
                </Text>
              </Flex>
            </React.Fragment>
          ))}
          {parts.length === 0 && (
            <Text size="xs" className="truncate">
              {notebookName}
            </Text>
          )}
        </Flex>
      </Flex>
    </CommandItem>
  );
}

export function TagResultItem({ tag, count, onSelect }: { tag: string; count: number; onSelect: () => void }) {
  return (
    <CommandItem value={`tag-${tag}`} onSelect={onSelect} className="group flex items-center gap-3 py-2 px-3">
      <Flex align="center" justify="center" className="w-8 h-8 rounded-md bg-muted/50 text-muted-foreground shrink-0">
        <IconHash strokeWidth={1.5} className="w-4 h-4" />
      </Flex>
      <Text size="sm" weight="medium" className="flex-1 text-foreground truncate">
        {tag}
      </Text>
      <Text size="xs" className="text-muted-foreground">
        {count}
      </Text>
    </CommandItem>
  );
}

function renderContentSnippet(result: SearchResult): React.ReactNode {
  const { item, matches } = result;
  if (!item.plainText) return null;
  const textMatches = matches?.filter((m) => m.key === 'plainText');
  if (textMatches && textMatches.length > 0) {
    const firstRange = textMatches[0].indices[0] as [number, number];
    const start = Math.max(0, firstRange[0] - 30);
    const end = Math.min(item.plainText.length, firstRange[1] + 60);

    const snippet = item.plainText.slice(start, end);
    const prefix = start > 0 ? '…' : '';
    const suffix = end < item.plainText.length ? '…' : '';

    const shiftedMatches = textMatches.flatMap((m) =>
      m.indices.map((idx) => [idx[0] - start + prefix.length, idx[1] - start + prefix.length] as [number, number]),
    );
    return <HighlightedText text={prefix + snippet + suffix} matches={shiftedMatches} />;
  }
  return <>{item.plainText.slice(0, 80) + (item.plainText.length > 80 ? '…' : '')}</>;
}

export function ContentResultItem({ result, onSelect }: { result: SearchResult; onSelect: () => void }) {
  return (
    <CommandItem
      value={`content-${result.item.id}`}
      onSelect={onSelect}
      className="group flex items-center gap-3 py-2 px-3"
    >
      <Flex align="center" justify="center" className="w-8 h-8 rounded-md bg-muted/50 text-muted-foreground shrink-0">
        <IconAlignLeft strokeWidth={1.5} className="w-4 h-4" />
      </Flex>
      <Flex direction="col" className="flex-1 overflow-hidden">
        <Text size="sm" className="text-foreground line-clamp-1">
          {renderContentSnippet(result)}
        </Text>
        <Text size="xs" className="text-muted-foreground mt-0.5 truncate opacity-80">
          {result.item.title || 'Untitled'}
        </Text>
      </Flex>
    </CommandItem>
  );
}

export interface TagCountEntry {
  tag: string;
  count: number;
}

export interface CommandPaletteTabsBodyProps {
  query: string;
  isIndexing: boolean;
  hasAnyResults: boolean;
  titleResults: SearchResult[];
  contentResults: SearchResult[];
  filteredTags: TagCountEntry[];
  notebookNames: Record<string, string>;
  onSelectNote: (noteId: string) => void;
  onSelectTag: (tag: string) => void;
}

const TAB_CONTENT_CLASS = 'm-0 focus-visible:outline-none';

function EmptyTabNotice({ label }: { label: string }) {
  return (
    <Box className="py-4 text-center">
      <Text size="sm" className="text-muted-foreground">
        {label}
      </Text>
    </Box>
  );
}

export function CommandPaletteTabsBody({
  query,
  isIndexing,
  hasAnyResults,
  titleResults,
  contentResults,
  filteredTags,
  notebookNames,
  onSelectNote,
  onSelectTag,
}: CommandPaletteTabsBodyProps) {
  if (isIndexing) {
    return <EmptyTabNotice label="Building search index…" />;
  }
  if (!query) {
    return (
      <Box className="py-10 text-center">
        <Text size="sm" className="text-muted-foreground">
          Type to search...
        </Text>
      </Box>
    );
  }
  if (!hasAnyResults) {
    return (
      <CommandEmpty>
        <Flex direction="col" align="center" className="gap-2 py-4">
          <IconFileText strokeWidth={1.5} className="w-8 h-8 opacity-50" />
          <Text size="sm" className="text-muted-foreground">
            No results for &quot;{query}&quot;
          </Text>
        </Flex>
      </CommandEmpty>
    );
  }

  return (
    <>
      <TabsContent value="all" className={TAB_CONTENT_CLASS}>
        {filteredTags.length > 0 && (
          <CommandGroup heading="Tags">
            {filteredTags.slice(0, 5).map((t) => (
              <TagResultItem key={`all-tag-${t.tag}`} tag={t.tag} count={t.count} onSelect={() => onSelectTag(t.tag)} />
            ))}
          </CommandGroup>
        )}
        {titleResults.length > 0 && (
          <CommandGroup heading="Titles">
            {titleResults.slice(0, 10).map((r) => (
              <TitleResultItem
                key={`all-title-${r.item.id}`}
                result={r}
                notebookName={notebookNames[r.item.notebookId] ?? r.item.notebookId}
                onSelect={() => onSelectNote(r.item.id)}
              />
            ))}
          </CommandGroup>
        )}
        {contentResults.length > 0 && (
          <CommandGroup heading="Contents">
            {contentResults.slice(0, 10).map((r) => (
              <ContentResultItem key={`all-content-${r.item.id}`} result={r} onSelect={() => onSelectNote(r.item.id)} />
            ))}
          </CommandGroup>
        )}
      </TabsContent>

      <TabsContent value="title" className={TAB_CONTENT_CLASS}>
        <CommandGroup>
          {titleResults.map((r) => (
            <TitleResultItem
              key={r.item.id}
              result={r}
              notebookName={notebookNames[r.item.notebookId] ?? r.item.notebookId}
              onSelect={() => onSelectNote(r.item.id)}
            />
          ))}
          {titleResults.length === 0 && <EmptyTabNotice label="No matching titles." />}
        </CommandGroup>
      </TabsContent>

      <TabsContent value="tags" className={TAB_CONTENT_CLASS}>
        <CommandGroup>
          {filteredTags.map((t) => (
            <TagResultItem key={t.tag} tag={t.tag} count={t.count} onSelect={() => onSelectTag(t.tag)} />
          ))}
          {filteredTags.length === 0 && <EmptyTabNotice label="No matching tags." />}
        </CommandGroup>
      </TabsContent>

      <TabsContent value="content" className={TAB_CONTENT_CLASS}>
        <CommandGroup>
          {contentResults.map((r) => (
            <ContentResultItem key={r.item.id} result={r} onSelect={() => onSelectNote(r.item.id)} />
          ))}
          {contentResults.length === 0 && <EmptyTabNotice label="No matching content." />}
        </CommandGroup>
      </TabsContent>
    </>
  );
}
