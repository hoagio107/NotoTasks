import { IconPlus, IconArrowLeft, IconX, IconDots, IconCheck, IconArrowDown, IconList, IconDownload, IconFileText, IconArchive, IconSettings, IconCalendarEvent, IconLayoutGrid } from '@tabler/icons-react';




import React from 'react';
import { Flex } from '../ui/Flex';
import { Text } from '../ui/Text';
import { Button } from '../ui/button';
import { Tabs, TabsList, TabsTrigger } from '../ui/tabs';

import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from '../ui/dropdown-menu';
import { useNotesStore } from '@/stores/useNotesStore';
import { Box } from '../ui/Box';





export function DocsToolbar({ 
  viewMode, 
  onViewModeChange, 
  onCreateDoc, 
  onGoBack 
}: { 
  viewMode: 'grid' | 'list';
  onViewModeChange: (mode: 'grid' | 'list') => void;
  onCreateDoc: () => void;
  onGoBack: () => void;
}) {
  const filterMode = useNotesStore((s) => s.filterMode);
  const selectedTag = useNotesStore((s) => s.selectedTag);
  const selectedFolderPath = useNotesStore((s) => s.selectedFolderPath);
  const filterByTag = useNotesStore((s) => s.filterByTag);

  const currentFolderName = React.useMemo(() => {
    if (filterMode !== 'folder' || !selectedFolderPath) return '';
    const parts = selectedFolderPath.split(/[/\\]/);
    return parts[parts.length - 1] || 'Folder';
  }, [filterMode, selectedFolderPath]);

  const getTitle = () => {
    if (selectedTag) {
      const parts = selectedTag.split('/');
      return parts.length === 1 ? `Tag: ${selectedTag}` : `Tag: ${parts.join(' / ')}`;
    }
    if (filterMode === 'trash') return 'Trash';
    if (filterMode === 'templates') return 'Templates';
    if (filterMode === 'folder') return currentFolderName;
    if (filterMode === 'starred') return 'Starred';
    return 'All Docs';
  };

  return (
    <Flex className="mb-16 mt-8" align="center" justify="between">
      <Flex align="center" className="gap-8">
        <Button variant="secondary" size="icon" disabled={filterMode === 'trash'} onClick={onCreateDoc}>
          <IconPlus strokeWidth={1.5} size="24" />
        </Button>
        
        {filterMode === 'folder' && (
          <Button variant="ghost" size="icon" onClick={onGoBack}>
            <IconArrowLeft strokeWidth={1.5} size="24" className="" />
          </Button>
        )}
        
        <Text>
          {getTitle()}
        </Text>
        
        {selectedTag && (
          <Button variant="secondary" size="icon" className="ml-4" onClick={() => filterByTag(null)}>
            <IconX strokeWidth={1.5} size="20" />
          </Button>
        )}
      </Flex>
      
      <Flex align="center" className="gap-6">
        <Tabs value={viewMode} onValueChange={(v) => onViewModeChange(v as 'grid' | 'list')}>
          <TabsList>
            <TabsTrigger value="grid"><IconLayoutGrid  size="16" /></TabsTrigger>
            <TabsTrigger value="list"><IconList strokeWidth={1.5} size="16" /></TabsTrigger>
          </TabsList>
        </Tabs>
        
        <DropdownMenu>
          <DropdownMenuTrigger render={
            <Button variant="secondary" size="icon" className="data-open:bg-accent data-popup-open:bg-accent hover:bg-accent active:scale-95">
              <IconDots strokeWidth={1.5} size="20" />
            </Button>
          } />
          <DropdownMenuContent align="end" className="w-56">
            <Box className="px-6 py-2">
              <Text size="xs" weight="semibold" className="text-muted-foreground uppercase tracking-wider">
                Sort by
              </Text>
            </Box>
            <DropdownMenuItem>
              <Box className="w-6 shrink-0" />
              <Text className="flex-1">Name</Text>
            </DropdownMenuItem>
            <DropdownMenuItem>
              <Box className="w-6 shrink-0" />
              <Text className="flex-1">Last Viewed</Text>
            </DropdownMenuItem>
            <DropdownMenuItem>
              <Box className="w-6 shrink-0" />
              <Text className="flex-1">Date Created</Text>
            </DropdownMenuItem>
            <DropdownMenuItem className="bg-muted">
              <IconCheck strokeWidth={1.5} size="16" className="mr-4 shrink-0" />
              <Text className="flex-1">Date Updated</Text>
              <IconArrowDown strokeWidth={1.5} size="16" className="shrink-0" />
            </DropdownMenuItem>

            <DropdownMenuSeparator />
            <DropdownMenuItem>
              <IconCalendarEvent  size="16" className="mr-4 shrink-0" />
              <Text className="flex-1">Show Daily Notes</Text>
              <IconCheck strokeWidth={1.5} size="16" className="shrink-0" />
            </DropdownMenuItem>
            
            <DropdownMenuSeparator />
            <DropdownMenuItem>
              <IconDownload strokeWidth={1.5} size="16" className="mr-4 shrink-0" />
              <Text className="flex-1">Import</Text>
            </DropdownMenuItem>
            
            <DropdownMenuSeparator />
            <DropdownMenuItem>
              <IconFileText strokeWidth={1.5} size="16" className="mr-4 shrink-0" />
              <Text className="flex-1">Export as Markdown</Text>
            </DropdownMenuItem>
            <DropdownMenuItem>
              <IconArchive strokeWidth={1.5} size="16" className="mr-4 shrink-0" />
              <Text className="flex-1">Export as TextBundle</Text>
            </DropdownMenuItem>

            <DropdownMenuSeparator />
            <DropdownMenuItem>
              <IconSettings strokeWidth={1.5} size="16" className="mr-4 shrink-0" />
              <Text className="flex-1">Space IconSettings</Text>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </Flex>
    </Flex>
  );
}
