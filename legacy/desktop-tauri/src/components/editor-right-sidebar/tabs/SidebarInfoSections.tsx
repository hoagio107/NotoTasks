import {
  IconCalendarEvent,
  IconClock,
  IconFolder,
  IconSparkles,
  IconUser,
  IconX,
} from '@tabler/icons-react';
import { Badge } from '@/components/ui/badge';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Input } from '@/components/ui/input';
import { Text } from '@/components/ui/Text';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip';

export {
  SidebarActionsSection,
  SidebarBacklinksAndStatsSection,
  type DocumentStatsSummary,
} from './SidebarInfoActionsAndStats';

export function SidebarPropertiesSection({
  location,
  createdAt,
  updatedAt,
  author,
}: {
  location: string;
  createdAt: string;
  updatedAt: string;
  author: string;
}) {
  const propRows = [
    { key: 'location', label: 'Location', value: location, icon: <IconFolder strokeWidth={1.5} className="w-4 h-4 shrink-0" /> },
    { key: 'createdAt', label: 'Created At', value: createdAt, icon: <IconCalendarEvent className="w-4 h-4 shrink-0" /> },
    { key: 'updatedAt', label: 'Updated At', value: updatedAt, icon: <IconClock strokeWidth={1.5} className="w-4 h-4 shrink-0" /> },
    { key: 'author', label: 'Author', value: author, icon: <IconUser strokeWidth={1.5} className="w-4 h-4 shrink-0" /> },
  ];

  return (
    <Box className="space-y-4">
      <Text
        as="h3"
        className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-1"
      >
        Properties
      </Text>
      <Box className="space-y-1">
        <TooltipProvider delayDuration={300}>
          {propRows.map((row) => (
            <Tooltip key={row.key}>
              <TooltipTrigger asChild>
                <Flex className="gap-3 py-1.5 text-sm text-muted-foreground" align="center">
                  {row.icon}
                  <Text className="truncate" size="sm">
                    {row.value}
                  </Text>
                </Flex>
              </TooltipTrigger>
              <TooltipContent side="left">
                <Text size="xs">{row.label}</Text>
              </TooltipContent>
            </Tooltip>
          ))}
        </TooltipProvider>
      </Box>
    </Box>
  );
}

export function SidebarTagsSection({
  tags,
  tagInput,
  onTagInputChange,
  onAddTag,
  onRemoveTag,
  onAiAutoTag,
  isAutoTagging,
}: {
  tags: string[];
  tagInput: string;
  onTagInputChange: (val: string) => void;
  onAddTag: () => void;
  onRemoveTag: (tag: string) => void;
  onAiAutoTag: () => void;
  isAutoTagging: boolean;
}) {
  return (
    <Box>
      <Text
        as="h3"
        className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-2"
      >
        Tags
      </Text>

      <Flex className="gap-2 mb-4 px-0.5">
        <Input
          value={tagInput}
          onChange={(e) => onTagInputChange(e.target.value)}
          placeholder="Add a tag..."
          onKeyDown={(e) => {
            if (e.key === 'Enter' || e.key === ',') {
              e.preventDefault();
              onAddTag();
            }
          }}
          className="h-8 text-sm flex-1 bg-background"
        />
        <Button
          variant="outline"
          size="sm"
          className="h-8 px-2 shrink-0"
          onClick={onAiAutoTag}
          disabled={isAutoTagging}
          title="AI suggest tags"
        >
          <IconSparkles className={`h-4 w-4 ${isAutoTagging ? 'animate-pulse text-warning-primary' : ''}`} />
        </Button>
      </Flex>

      <Flex className="flex-wrap gap-1.5 min-h-8 px-0.5 pb-2">
        {tags.map((tag) => {
          const parts = tag.split('/');
          return (
            <Badge
              key={tag}
              variant="secondary"
              className="bg-black/10 dark:bg-white/10 text-foreground hover:bg-black/20 dark:hover:bg-white/20 pr-1 pl-2 font-normal border-transparent"
            >
              {parts.length === 1 ? (
                <Text as="span" size="xs">
                  {tag}
                </Text>
              ) : (
                <Flex align="center">
                  <Text as="span" size="xs" className="opacity-70">
                    {parts.slice(0, -1).join(' › ')} ›{' '}
                  </Text>
                  <Text as="span" size="xs" className="ml-0.5">
                    {parts[parts.length - 1]}
                  </Text>
                </Flex>
              )}
              <button
                type="button"
                onClick={() => onRemoveTag(tag)}
                className="ml-1 opacity-70 hover:opacity-100 rounded-full hover:bg-black/20 dark:hover:bg-white/20 active:scale-95 p-0.5 transition-all cursor-pointer"
              >
                <IconX strokeWidth={1.5} className="w-3 h-3" />
              </button>
            </Badge>
          );
        })}
        {tags.length === 0 && (
          <Text as="span" className="text-xs text-muted-foreground italic">
            No tags yet
          </Text>
        )}
      </Flex>
    </Box>
  );
}
