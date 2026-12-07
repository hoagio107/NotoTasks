import {
  IconClock,
  IconCopy,
  IconDeviceFloppy,
  IconDownload,
  IconFileTypography,
  IconFolder,
  IconInfoCircle,
  IconLink,
  IconPlayerPlay,
  IconSparkles,
  IconStarFilled,
  IconTextScan2,
  IconTrash,
} from '@tabler/icons-react';
import type { NoteMetadata } from '@/api/db';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Text } from '@/components/ui/Text';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip';

export interface DocumentStatsSummary {
  words: number;
  characters: number;
  withoutSpaces: number;
  blocks: number;
  readingTime: string;
}

const ACTION_BTN_CLS =
  'w-full justify-start h-8 pr-2 pl-0 text-muted-foreground hover:text-primary active:scale-95';

export function SidebarActionsSection({
  isFavorite,
  onPresent,
  onMove,
  onDuplicate,
  onToggleStar,
  onCreateBackup,
  onOpenBackups,
  onExportMarkdown,
  onExportPlainText,
  onDelete,
}: {
  isFavorite?: boolean;
  onPresent: () => void;
  onMove: () => void;
  onDuplicate: () => void;
  onToggleStar: () => void;
  onCreateBackup: () => void;
  onOpenBackups: () => void;
  onExportMarkdown: () => void;
  onExportPlainText: () => void;
  onDelete: () => void;
}) {
  const actionRows = [
    { key: 'present', label: 'Present', onClick: onPresent, icon: <IconPlayerPlay strokeWidth={1.5} className="w-4 h-4 mr-2" /> },
    { key: 'move', label: 'Move to...', onClick: onMove, icon: <IconFolder strokeWidth={1.5} className="w-4 h-4 mr-2" /> },
    { key: 'duplicate', label: 'Duplicate', onClick: onDuplicate, icon: <IconCopy strokeWidth={1.5} className="w-4 h-4 mr-2" /> },
    {
      key: 'star',
      label: isFavorite ? 'Unstar Document' : 'Star Document',
      onClick: onToggleStar,
      icon: <IconStarFilled className={`w-4 h-4 mr-2 ${isFavorite ? 'text-warning-primary fill-current' : ''}`} />,
    },
    { key: 'backup', label: 'Create Backup Point', onClick: onCreateBackup, icon: <IconDeviceFloppy className="w-4 h-4 mr-2" /> },
    { key: 'backups', label: 'View Backups', onClick: onOpenBackups, icon: <IconClock strokeWidth={1.5} className="w-4 h-4 mr-2" /> },
    { key: 'md', label: 'Export as Markdown', onClick: onExportMarkdown, icon: <IconDownload strokeWidth={1.5} className="w-4 h-4 mr-2" /> },
    { key: 'txt', label: 'Export as Plain Text', onClick: onExportPlainText, icon: <IconDownload strokeWidth={1.5} className="w-4 h-4 mr-2" /> },
    { key: 'delete', label: 'Delete', onClick: onDelete, icon: <IconTrash strokeWidth={1.5} className="w-4 h-4 mr-2" /> },
  ];

  return (
    <Box className="space-y-4 pt-4 border-t border-border mt-4">
      <Text
        as="h3"
        className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-1"
      >
        Actions
      </Text>
      <Box className="space-y-1">
        {actionRows.map((row) => (
          <Button key={row.key} variant="ghost" className={ACTION_BTN_CLS} onClick={row.onClick}>
            {row.icon}
            <Text size="sm">{row.label}</Text>
          </Button>
        ))}
      </Box>
    </Box>
  );
}

export function SidebarBacklinksAndStatsSection({
  backlinks,
  onOpenNote,
  onFeatureInDev,
  stats,
  selectionStats,
}: {
  backlinks: NoteMetadata[];
  onOpenNote: (id: string) => void;
  onFeatureInDev: () => void;
  stats: DocumentStatsSummary;
  selectionStats: DocumentStatsSummary;
}) {
  const renderStatRows = (data: DocumentStatsSummary) => (
    <Box className="space-y-1">
      {(
        [
          ['Words', data.words],
          ['Characters', data.characters],
          ['Without Spaces', data.withoutSpaces],
          ['Blocks', data.blocks],
          ['Reading Time', data.readingTime],
        ] as const
      ).map(([label, val]) => (
        <Flex key={label} className="px-2 py-1.5" align="center" justify="between">
          <Text className="text-muted-foreground" size="sm">
            {label}
          </Text>
          <Text className="text-foreground" size="sm" weight="medium">
            {val}
          </Text>
        </Flex>
      ))}
    </Box>
  );

  return (
    <>
      <Box className="space-y-4 pt-4 border-t border-border mt-4">
        <Flex align="center" justify="between" className="mb-2">
          <Text
            as="h3"
            className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-1"
          >
            Backlinks
          </Text>
          <Flex align="center" gap="xs">
            <IconLink strokeWidth={1.5} className="w-4 h-4" />
            <Text className="text-muted-foreground" size="xs">
              {backlinks.length}
            </Text>
            <TooltipProvider delayDuration={300}>
              <Tooltip>
                <TooltipTrigger asChild>
                  <IconInfoCircle
                    strokeWidth={1.5}
                    className="w-3.5 h-3.5 cursor-help ml-0.5 opacity-70 hover:opacity-100 transition-opacity"
                  />
                </TooltipTrigger>
                <TooltipContent side="left">
                  <Text size="xs">
                    Type <code className="bg-black/10 dark:bg-white/10 px-1 py-0.5 rounded">@</code> in editor to
                    mention & link notes.
                  </Text>
                </TooltipContent>
              </Tooltip>
            </TooltipProvider>
          </Flex>
        </Flex>

        <Button
          variant="outline"
          size="sm"
          className="w-full h-8 mb-3 text-xs"
          onClick={onFeatureInDev}
          title="AI suggest links"
        >
          <IconSparkles className="h-3.5 w-3.5 mr-1" />
          AI Auto-link
        </Button>

        {backlinks.length === 0 ? (
          <Text className="text-xs text-muted-foreground italic">No backlinks yet</Text>
        ) : (
          <Box className="space-y-1">
            {backlinks.map((note) => (
              <Button
                variant="ghost"
                key={note.id}
                onClick={() => onOpenNote(note.id)}
                className="w-full text-left px-2 py-1.5 h-8 rounded-md text-xs text-foreground hover:bg-muted transition-colors flex items-center gap-2 group active:scale-95"
              >
                <IconLink strokeWidth={1.5} className="w-3 h-3 shrink-0" />
                <span className="truncate flex-1">{note.title || 'Untitled'}</span>
              </Button>
            ))}
          </Box>
        )}
      </Box>

      <Box className="space-y-4 pt-4 border-t border-border mt-4">
        <Tabs defaultValue="document" className="w-full space-y-2">
          <Text
            as="h3"
            className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-1"
          >
            Stats
          </Text>
          <TabsList className="w-full h-9 bg-black/5 dark:bg-white/10 grid grid-cols-2 p-1 rounded-lg">
            <TabsTrigger
              value="document"
              className="rounded-md data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all flex items-center justify-center"
            >
              <IconFileTypography strokeWidth={1.5} className="w-4 h-4" />
            </TabsTrigger>
            <TabsTrigger
              value="selection"
              className="rounded-md data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all flex items-center justify-center"
            >
              <IconTextScan2 strokeWidth={1.5} className="w-4 h-4" />
            </TabsTrigger>
          </TabsList>

          <TabsContent value="document">{renderStatRows(stats)}</TabsContent>
          <TabsContent value="selection">{renderStatRows(selectionStats)}</TabsContent>
        </Tabs>
      </Box>
    </>
  );
}
