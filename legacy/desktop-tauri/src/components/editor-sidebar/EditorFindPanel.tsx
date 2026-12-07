import type React from 'react';
import { useState, useMemo } from 'react';
import { IconChevronRight, IconChevronDown, IconX, IconAdjustments } from '@tabler/icons-react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Input } from '@/components/ui/input';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import type { useEditorSidebarData } from '@/hooks/useEditorSidebarData';

type SidebarData = ReturnType<typeof useEditorSidebarData>;

const TAB_HEADER_CLS =
  'flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-semibold text-sidebar-foreground/90 mb-1';

export function EditorFindPanel({
  searchInputRef,
  searchIndex,
  scrollToBlock,
}: {
  searchInputRef: React.RefObject<HTMLInputElement | null>;
  searchIndex: SidebarData['searchIndex'];
  scrollToBlock: (id: string) => void;
}) {
  const [searchQuery, setSearchQuery] = useState('');
  const [replaceQuery, setReplaceQuery] = useState('');
  const [isReplaceMode, setIsReplaceMode] = useState(false);
  const [showOptions, setShowOptions] = useState(false);
  const [isMatchCase, setIsMatchCase] = useState(false);

  const searchResults = useMemo(() => {
    if (!searchQuery.trim()) return [];
    const lowerQuery = searchQuery.toLowerCase();
    return searchIndex.filter((item) => item.text.toLowerCase().includes(lowerQuery));
  }, [searchQuery, searchIndex]);

  const dispatchReplace = (shouldReplaceAll: boolean) => {
    window.dispatchEvent(
      new CustomEvent('noto:replace-text', {
        detail: {
          searchStr: searchQuery,
          replaceStr: replaceQuery,
          matchCase: isMatchCase,
          replaceAll: shouldReplaceAll,
        },
      }),
    );
  };

  return (
    <>
      <Box className={TAB_HEADER_CLS}>Find</Box>
      <Box className="flex flex-col gap-2 px-2 mb-3">
        <Flex align="center" className="gap-1">
          <Box className="relative flex-1">
            <Input
              ref={searchInputRef}
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search in note..."
              className="w-full h-8 pr-8 text-sm bg-background"
            />
            {searchQuery && (
              <Box
                className="absolute right-1 top-1 w-6 h-6 flex items-center justify-center rounded-md cursor-pointer hover:bg-muted text-muted-foreground hover:text-foreground active:scale-95 transition-transform"
                onClick={() => {
                  setSearchQuery('');
                  searchInputRef.current?.focus();
                }}
              >
                <IconX className="w-3.5 h-3.5" />
              </Box>
            )}
          </Box>
          <Button
            variant="ghost"
            size="icon-sm"
            className="shrink-0 text-muted-foreground"
            onClick={() => setIsReplaceMode((prev) => !prev)}
            title="Toggle Replace"
          >
            {isReplaceMode ? <IconChevronDown className="w-4 h-4" /> : <IconChevronRight className="w-4 h-4" />}
          </Button>
        </Flex>

        {isReplaceMode && (
          <>
            <Flex align="center" className="gap-1">
              <Box className="relative flex-1 flex gap-1">
                <Input
                  value={replaceQuery}
                  onChange={(e) => setReplaceQuery(e.target.value)}
                  placeholder="Replace with..."
                  className="flex-1 h-8 text-sm"
                />
                <Button
                  variant={showOptions ? 'secondary' : 'ghost'}
                  size="icon-sm"
                  className="shrink-0 text-muted-foreground"
                  onClick={() => setShowOptions((prev) => !prev)}
                  title="Toggle Options"
                >
                  <IconAdjustments className="w-4 h-4" />
                </Button>
              </Box>
            </Flex>

            {showOptions && (
              <Flex align="center" className="gap-2 px-1 py-1">
                <Checkbox
                  id="match-case"
                  checked={isMatchCase}
                  onCheckedChange={(checked) => setIsMatchCase(checked === true)}
                  className="w-3.5 h-3.5"
                />
                <Label htmlFor="match-case" className="text-xs text-muted-foreground cursor-pointer">
                  Match case
                </Label>
              </Flex>
            )}

            <Flex align="center" justify="end" className="gap-2 mt-1">
              <Button variant="outline" size="sm" onClick={() => dispatchReplace(false)} disabled={!searchQuery}>
                Replace
              </Button>
              <Button variant="default" size="sm" onClick={() => dispatchReplace(true)} disabled={!searchQuery}>
                Replace All
              </Button>
            </Flex>
          </>
        )}
      </Box>

      <Flex direction="col" className="px-2 pb-4">
        {!searchQuery ? (
          <Text className="text-xs text-muted-foreground/60 text-center py-4">Type to start searching...</Text>
        ) : searchResults.length === 0 ? (
          <Text className="text-xs text-muted-foreground text-center py-4">No results found.</Text>
        ) : (
          searchResults.map((result) => {
            const matchIndex = result.text.toLowerCase().indexOf(searchQuery.toLowerCase());
            const start = Math.max(0, matchIndex - 30);
            const end = Math.min(result.text.length, matchIndex + searchQuery.length + 30);
            const prefix = (start > 0 ? '...' : '') + result.text.substring(start, matchIndex);
            const match = result.text.substring(matchIndex, matchIndex + searchQuery.length);
            const suffix =
              result.text.substring(matchIndex + searchQuery.length, end) + (end < result.text.length ? '...' : '');

            return (
              <Box
                key={result.id}
                className="border-b border-border/40 last:border-0 py-2 cursor-pointer hover:bg-black/5 dark:hover:bg-white/10 rounded -mx-2 px-2 transition-colors active:scale-[0.98]"
                onClick={() => scrollToBlock(result.id)}
              >
                <Text className="text-xs text-muted-foreground leading-relaxed break-words">
                  {prefix}
                  <span className="font-bold text-foreground bg-yellow-500/20 px-0.5 rounded">{match}</span>
                  {suffix}
                </Text>
              </Box>
            );
          })
        )}
      </Flex>
    </>
  );
}
