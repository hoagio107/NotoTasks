import { IconHash, IconX } from '@tabler/icons-react';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Flex } from '@/components/ui/Flex';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Text } from '@/components/ui/Text';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { ColorDot, notebookColor, type FilterState } from './knowledgeGraphHelpers';

export interface KnowledgeGraphFilterPanelProps {
  notebooks: Array<{ id: string; name: string }>;
  notebookIds: string[];
  allTags: string[];
  filter: FilterState;
  onReset: () => void;
  onToggleNotebook: (id: string) => void;
  onToggleTag: (tag: string) => void;
  onChangeMinLinks: (minLinks: number) => void;
}

const SECTION_HEADING_CLASS = 'text-muted-foreground uppercase tracking-wider mb-2 block';

export function KnowledgeGraphFilterPanel({
  notebooks,
  notebookIds,
  allTags,
  filter,
  onReset,
  onToggleNotebook,
  onToggleTag,
  onChangeMinLinks,
}: KnowledgeGraphFilterPanelProps) {
  return (
    <Box className="w-56 border-l border-border bg-muted shrink-0 flex flex-col">
      <Flex className="px-4 py-3 border-b border-border" align="center" justify="between">
        <Text size="sm" weight="semibold">
          Filters
        </Text>
        <Button size="icon" variant="ghost" className="h-6 w-6" onClick={onReset}>
          <IconX strokeWidth={1.5} className="w-3 h-3" />
        </Button>
      </Flex>

      <ScrollArea className="flex-1">
        <Box className="p-4 space-y-5">
          {notebooks.length > 0 && (
            <Box>
              <Text size="xs" weight="semibold" className={SECTION_HEADING_CLASS}>
                Notebooks
              </Text>
              <Flex direction="col" className="gap-2">
                {notebooks.map((nb) => {
                  const isActive = filter.notebooks.includes(nb.id);
                  return (
                    <Flex
                      key={nb.id}
                      align="center"
                      className="gap-2 px-1 cursor-pointer group"
                      onClick={() => onToggleNotebook(nb.id)}
                    >
                      <Checkbox checked={isActive} className="pointer-events-none" />
                      <ColorDot color={notebookColor(nb.id, notebookIds)} />
                      <Text
                        size="sm"
                        className="truncate flex-1 text-left group-hover:text-foreground text-muted-foreground transition-colors"
                      >
                        {nb.name}
                      </Text>
                    </Flex>
                  );
                })}
              </Flex>
            </Box>
          )}

          {allTags.length > 0 && (
            <Box>
              <Text size="xs" weight="semibold" className={SECTION_HEADING_CLASS}>
                Tags
              </Text>
              <Flex className="flex-wrap gap-1">
                {allTags.map((tag) => {
                  const isActive = filter.tags.includes(tag);
                  return (
                    <Button
                      key={tag}
                      size="sm"
                      variant={isActive ? 'secondary' : 'ghost'}
                      className="h-6 px-2 text-xs gap-1"
                      onClick={() => onToggleTag(tag)}
                    >
                      <IconHash strokeWidth={2} className="w-3 h-3" />
                      {tag}
                    </Button>
                  );
                })}
              </Flex>
            </Box>
          )}

          <Box>
            <Text size="xs" weight="semibold" className={SECTION_HEADING_CLASS}>
              Min Connections
            </Text>
            <ToggleGroup
              value={[filter.minLinks.toString()]}
              onValueChange={(val) => {
                if (val && val.length > 0) onChangeMinLinks(parseInt(val[0], 10));
              }}
              className="justify-start gap-1"
            >
              {[0, 1, 2, 3, 5].map((n) => (
                <ToggleGroupItem
                  key={n}
                  value={n.toString()}
                  className="h-8 w-8 p-0 text-xs data-pressed:bg-primary data-pressed:text-primary-foreground"
                >
                  {n}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Box>
        </Box>
      </ScrollArea>

      <Box className="px-4 py-3 border-t border-border">
        <Text size="xs" className="text-muted-foreground block mb-2">
          Node size = link count
        </Text>
        <Flex direction="col" className="gap-1">
          {notebooks.slice(0, 5).map((nb) => (
            <Flex key={nb.id} align="center" className="gap-2">
              <ColorDot color={notebookColor(nb.id, notebookIds)} />
              <Text size="xs" className="text-muted-foreground truncate">
                {nb.name}
              </Text>
            </Flex>
          ))}
        </Flex>
      </Box>
    </Box>
  );
}
