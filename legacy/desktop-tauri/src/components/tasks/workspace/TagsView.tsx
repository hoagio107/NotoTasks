import { IconTags, IconPencil, IconTrash, IconSortAscending2 } from '@tabler/icons-react';
import React, { useMemo, useState } from 'react';
import { useTasksStore } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ViewToolbar } from '@/components/ui/view-toolbar';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useDialogStore } from '@/stores/useDialogStore';
import { EditGlobalTagModal } from './EditGlobalTagModal';

type TagSortOption = 'name-asc' | 'name-desc' | 'count-desc' | 'count-asc';

export function TagsView() {
  const tasks = useTasksStore((s) => s.tasks);
  const globalTags = useTasksStore((s) => s.globalTags);
  const removeTagFromAllTasks = useTasksStore((s) => s.removeTagFromAllTasks);

  const [searchQuery, setSearchQuery] = useState('');
  const [sortOption, setSortOption] = useState<TagSortOption>('name-asc');
  const [editingTag, setEditingTag] = useState<{ name: string; color: string; id?: string } | null>(
    null,
  );

  const tagData = useMemo(() => {
    const countsByLower = new Map<string, { displayName: string; count: number }>();

    for (const gt of globalTags) {
      countsByLower.set(gt.name.toLowerCase(), { displayName: gt.name, count: 0 });
    }

    for (const task of tasks) {
      if (!task.tags) continue;
      for (const rawTag of task.tags) {
        const lower = rawTag.toLowerCase();
        const entry = countsByLower.get(lower);
        if (entry) {
          entry.count += 1;
        } else {
          countsByLower.set(lower, { displayName: rawTag, count: 1 });
        }
      }
    }

    let result = Array.from(countsByLower.entries()).map(([lower, info]) => {
      const globalTag = globalTags.find((t) => t.name.toLowerCase() === lower);
      return {
        name: globalTag ? globalTag.name : info.displayName,
        count: info.count,
        color: globalTag?.color || 'var(--color-brand-500)',
        id: globalTag?.id,
      };
    });

    if (searchQuery.trim()) {
      const q = searchQuery.toLowerCase().trim();
      result = result.filter((tag) => tag.name.toLowerCase().includes(q));
    }

    return result.sort((a, b) => {
      if (sortOption === 'name-asc') return a.name.localeCompare(b.name);
      if (sortOption === 'name-desc') return b.name.localeCompare(a.name);
      if (sortOption === 'count-desc') return b.count - a.count || a.name.localeCompare(b.name);
      return a.count - b.count || a.name.localeCompare(b.name);
    });
  }, [tasks, globalTags, searchQuery, sortOption]);

  const handleDelete = async (tagName: string) => {
    const confirmed = await useDialogStore
      .getState()
      .confirm(`Are you sure you want to delete the tag "${tagName}"? It will be removed from all tasks.`, {
        title: 'Delete Tag',
        confirmText: 'Delete',
        cancelText: 'Cancel',
      });
    if (confirmed) {
      await removeTagFromAllTasks(tagName);
    }
  };

  return (
    <Box className="flex-1 flex flex-col h-full overflow-hidden bg-background relative">
      <ViewToolbar
        className="border-none px-8"
        title={
          <Flex align="center" gap="md">
            <IconTags className="w-5 h-5" />
            <Text variant="h3" weight="bold">
              Tags
            </Text>
            <Flex
              align="center"
              justify="center"
              className="min-w-6 h-6 px-1.5 ml-1 rounded-md bg-background border border-border shadow-sm text-xs font-medium text-foreground"
            >
              {tagData.length}
            </Flex>
          </Flex>
        }
      >
        <Input
          placeholder="Search tags..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          className="w-48"
        />

        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              variant="outline"
              size="icon"
              className="data-[state=open]:bg-accent p-0 text-muted-foreground hover:text-foreground active:scale-95"
              title="Sort Options"
            >
              <IconSortAscending2 className="w-5 h-5" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-48">
            <DropdownMenuRadioGroup
              value={sortOption}
              onValueChange={(val) => setSortOption(val as TagSortOption)}
            >
              <DropdownMenuRadioItem value="name-asc">Name (A-Z)</DropdownMenuRadioItem>
              <DropdownMenuRadioItem value="name-desc">Name (Z-A)</DropdownMenuRadioItem>
              <DropdownMenuRadioItem value="count-desc">Task Count (High-Low)</DropdownMenuRadioItem>
              <DropdownMenuRadioItem value="count-asc">Task Count (Low-High)</DropdownMenuRadioItem>
            </DropdownMenuRadioGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      </ViewToolbar>
      <Box className="w-full h-px bg-border shrink-0" />

      <Box className="flex-1 overflow-y-auto px-8 pb-8 pt-6">
        <Flex direction="col" gap="sm" style={{ maxWidth: '480px' }} className="mx-auto w-full">
          {tagData.length === 0 ? (
            <Empty className="py-20 mt-10 border-none bg-transparent">
              <EmptyHeader>
                <EmptyMedia variant="page">
                  <IconTags className="opacity-50" />
                </EmptyMedia>
                <EmptyTitle>No tags found</EmptyTitle>
                <EmptyDescription>Tags added to your tasks will appear here.</EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            tagData.map(({ name, count, color, id }) => {
              const badgeStyle: React.CSSProperties & Record<string, string> = {
                '--tag-color': color,
                borderColor: 'color-mix(in srgb, var(--tag-color) 30%, transparent)',
                backgroundColor: 'color-mix(in srgb, var(--tag-color) 20%, transparent)',
              };
              const textStyle: React.CSSProperties = {
                color: 'color-mix(in srgb, var(--tag-color) 50%, var(--foreground))',
              };

              return (
                <Flex
                  key={name}
                  align="center"
                  justify="between"
                  className="group p-3 rounded-lg border transition-colors"
                  style={badgeStyle}
                >
                  <Flex align="center" gap="md" className="flex-1">
                    <Box style={{ backgroundColor: color }} className="w-3 h-3 rounded-sm shrink-0" />
                    <Text weight="medium" style={textStyle}>
                      {name}
                    </Text>
                    <Text variant="muted" size="sm">
                      ({count} {count === 1 ? 'task' : 'tasks'})
                    </Text>
                  </Flex>

                  <Flex align="center" gap="xs">
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-8 w-8 opacity-0 group-hover:opacity-100 transition-opacity hover:bg-muted text-foreground active:scale-95"
                      onClick={() => setEditingTag({ name, color, id })}
                    >
                      <IconPencil className="w-4 h-4" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-8 w-8 opacity-0 group-hover:opacity-100 transition-opacity hover:bg-muted text-foreground active:scale-95"
                      onClick={() => void handleDelete(name)}
                    >
                      <IconTrash className="w-4 h-4" />
                    </Button>
                  </Flex>
                </Flex>
              );
            })
          )}
        </Flex>
      </Box>

      {editingTag && (
        <EditGlobalTagModal
          isOpen={Boolean(editingTag)}
          tagName={editingTag.name}
          tagColor={editingTag.color}
          tagId={editingTag.id}
          onClose={() => setEditingTag(null)}
        />
      )}
    </Box>
  );
}
