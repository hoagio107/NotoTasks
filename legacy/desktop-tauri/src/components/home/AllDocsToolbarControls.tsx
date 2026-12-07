import React from 'react';
import {
  IconAlignLeft,
  IconCheck,
  IconDotsVertical,
  IconFilter,
  IconId,
  IconLayoutGrid,
  IconList,
  IconPhoto,
  IconSortAscending,
  IconSquareCheck,
} from '@tabler/icons-react';
import { Button } from '../ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuPortal,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from '../ui/dropdown-menu';
import { Tabs, TabsList, TabsTrigger } from '../ui/tabs';

const SORT_OPTIONS = [
  { key: 'updated_desc', label: 'Updated (Newest)' },
  { key: 'updated_asc', label: 'Updated (Oldest)' },
  { key: 'created_desc', label: 'Created (Newest)' },
  { key: 'created_asc', label: 'Created (Oldest)' },
  { key: 'sort_name_asc', label: 'Title (A-Z)' },
  { key: 'sort_name_desc', label: 'Title (Z-A)' },
] as const;

export function AllDocsToolbarControls({
  viewLayout,
  onChangeViewLayout,
  previewMode,
  onTogglePreviewMode,
  isMultiSelectActive,
  onToggleMultiSelect,
  sortOrder,
  onChangeSortOrder,
  onGoHome,
  onGoStarred,
  onGoTemplates,
  onGoTrash,
}: {
  viewLayout: 'grid' | 'table' | 'card';
  onChangeViewLayout: (layout: 'grid' | 'table' | 'card') => void;
  previewMode: 'cover' | 'content';
  onTogglePreviewMode: () => void;
  isMultiSelectActive: boolean;
  onToggleMultiSelect: () => void;
  sortOrder: string;
  onChangeSortOrder: (order: string) => void;
  onGoHome: () => void;
  onGoStarred: () => void;
  onGoTemplates: () => void;
  onGoTrash: () => void;
}) {
  return (
    <>
      <Tabs
        value={viewLayout}
        onValueChange={(val) => onChangeViewLayout(val as 'grid' | 'table' | 'card')}
      >
        <TabsList className="h-9 group-data-horizontal/tabs:h-9 p-0.5">
          <TabsTrigger value="grid" className="h-full px-2.5" title="Grid View">
            <IconLayoutGrid className="h-4 w-4" />
          </TabsTrigger>
          <TabsTrigger value="table" className="h-full px-2.5" title="Table View">
            <IconList className="h-4 w-4" />
          </TabsTrigger>
          <TabsTrigger value="card" className="h-full px-2.5" title="Card View">
            <IconId className="h-4 w-4" />
          </TabsTrigger>
        </TabsList>
      </Tabs>

      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button
            variant="ghost"
            size="icon"
            className="text-foreground/80 h-9 w-9"
            title="More Options"
          >
            <IconDotsVertical strokeWidth={1.5} className="h-5 w-5" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-48">
          <DropdownMenuItem onClick={onTogglePreviewMode}>
            {previewMode === 'cover' ? (
              <>
                <IconPhoto strokeWidth={1.5} className="mr-2 h-4 w-4" /> Show Content
              </>
            ) : (
              <>
                <IconAlignLeft strokeWidth={1.5} className="mr-2 h-4 w-4" /> Show Cover
              </>
            )}
          </DropdownMenuItem>

          <DropdownMenuSeparator />

          <DropdownMenuItem onClick={onToggleMultiSelect}>
            <IconSquareCheck strokeWidth={1.5} className="mr-2 h-4 w-4" />
            {isMultiSelectActive ? 'Disable Multi-Select' : 'Multi-Select'}
          </DropdownMenuItem>

          <DropdownMenuSub>
            <DropdownMenuSubTrigger>
              <IconFilter strokeWidth={1.5} className="mr-2 h-4 w-4" />
              Filter Views
            </DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent className="w-48">
                <DropdownMenuItem onClick={onGoHome}>All Documents</DropdownMenuItem>
                <DropdownMenuItem onClick={onGoStarred}>Starred</DropdownMenuItem>
                <DropdownMenuItem onClick={onGoTemplates}>Templates</DropdownMenuItem>
                <DropdownMenuItem onClick={onGoTrash}>Trash</DropdownMenuItem>
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>

          <DropdownMenuSub>
            <DropdownMenuSubTrigger>
              <IconSortAscending strokeWidth={1.5} className="mr-2 h-4 w-4" />
              Sort By
            </DropdownMenuSubTrigger>
            <DropdownMenuPortal>
              <DropdownMenuSubContent className="w-48">
                {SORT_OPTIONS.map((opt) => (
                  <DropdownMenuItem key={opt.key} onClick={() => onChangeSortOrder(opt.key)}>
                    {opt.label}{' '}
                    {sortOrder === opt.key && <IconCheck className="ml-auto h-4 w-4" />}
                  </DropdownMenuItem>
                ))}
              </DropdownMenuSubContent>
            </DropdownMenuPortal>
          </DropdownMenuSub>
        </DropdownMenuContent>
      </DropdownMenu>
    </>
  );
}
