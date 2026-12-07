import { IconTag, IconSearch, IconPlus, IconCheck } from '@tabler/icons-react';
import React, { useState, useEffect, useMemo, useRef } from 'react';
import { useTasksStore } from '@notoplus/tasks';
import { Popover, PopoverTrigger, PopoverContent } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Input } from '@/components/ui/input';
import { Button } from '@/components/ui/button';
import { ColorPicker } from '@/components/ui/color-picker';
import { ColorBox } from '@/components/ui/ColorBox';
import { cn } from '@/lib/utils';
import { INSTANT_ACTION_MS } from '@/constants/timeout';

interface TaskTagsPopoverProps {
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  children?: React.ReactNode;
  tags: string[];
  onChange: (tags: string[]) => void;
  side?: 'top' | 'right' | 'bottom' | 'left';
  align?: 'start' | 'center' | 'end';
  sideOffset?: number;
}

export interface TaskTagsViewProps {
  tags: string[];
  allTags?: { id: string; name: string; color: string }[];
  onChange: (tags: string[]) => void | Promise<void>;
  onClose: () => void;
}

export function TaskTagsView({
  tags: initialTags,
  allTags: propsAllTags,
  onChange,
  onClose,
}: TaskTagsViewProps) {
  const storeTags = useTasksStore((s) => s.globalTags);
  const upsertGlobalTag = useTasksStore((s) => s.upsertGlobalTag);
  const tags = propsAllTags ?? storeTags;

  const [localTags, setLocalTags] = useState<string[]>([]);
  const [searchTerm, setSearchTerm] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  const ensureTagsRunRef = useRef(false);

  useEffect(() => {
    if (ensureTagsRunRef.current) return;
    ensureTagsRunRef.current = true;

    const ensureInitialTags = async () => {
      if (propsAllTags) return;
      for (const tagName of initialTags) {
        await upsertGlobalTag(tagName);
      }
    };
    void ensureInitialTags();

    setTimeout(() => {
      inputRef.current?.focus();
    }, INSTANT_ACTION_MS);
  }, [propsAllTags, initialTags, upsertGlobalTag]);

  useEffect(() => {
    setLocalTags([...initialTags]);
  }, [initialTags]);

  const allTags = useMemo(() => {
    return [...tags].sort((a, b) => a.name.localeCompare(b.name));
  }, [tags]);

  const filteredTags = useMemo(() => {
    if (!searchTerm) return allTags;
    const q = searchTerm.toLowerCase();
    return allTags.filter((t) => t.name.toLowerCase().includes(q));
  }, [allTags, searchTerm]);

  const exactMatchExists = useMemo(() => {
    return allTags.some((t) => t.name.toLowerCase() === searchTerm.toLowerCase());
  }, [allTags, searchTerm]);

  const [view, setView] = useState<'list' | 'create'>('list');
  const [draftName, setDraftName] = useState('');
  const [draftColor, setDraftColor] = useState('var(--color-brand-500)');
  const createInputRef = useRef<HTMLInputElement>(null);

  const toggleTag = (tagName: string) => {
    const idx = localTags.indexOf(tagName);
    const next = [...localTags];
    if (idx > -1) next.splice(idx, 1);
    else next.push(tagName);
    setLocalTags(next);
  };

  const handleInitCreate = () => {
    const val = searchTerm.trim();
    if (!val || exactMatchExists) return;
    setDraftName(val);
    setDraftColor('var(--color-brand-500)');
    setView('create');
    setTimeout(() => {
      createInputRef.current?.focus();
    }, INSTANT_ACTION_MS);
  };

  const handleSaveCreate = async () => {
    const newName = draftName.trim();
    if (!newName) return;

    const created = await upsertGlobalTag(newName, draftColor);
    const resolvedName = created?.name ?? newName;
    if (!localTags.includes(resolvedName)) {
      setLocalTags([...localTags, resolvedName]);
    }

    setView('list');
    setSearchTerm('');
    setTimeout(() => {
      inputRef.current?.focus();
    }, INSTANT_ACTION_MS);
  };

  const handleSave = async () => {
    await onChange(localTags);
    onClose();
  };

  return (
    <Box className="flex flex-col w-full bg-background text-foreground" onKeyDown={(e) => e.stopPropagation()}>
      {view === 'list' && (
        <Flex direction="col" className="w-full">
          <Box className="p-2 border-b border-border relative">
            <IconSearch className="w-4 h-4 absolute left-5 top-1/2 -translate-y-1/2 opacity-50" />
            <Input
              ref={inputRef}
              type="text"
              placeholder="Search tags..."
              className="pl-9 h-9 border-0 focus-visible:ring-0 focus-visible:ring-offset-0 shadow-none bg-transparent"
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && searchTerm && !exactMatchExists) {
                  handleInitCreate();
                }
              }}
            />
          </Box>

          <Box className="max-h-60 overflow-y-auto custom-scrollbar p-1">
            {filteredTags.map((tag) => {
              const isSelected = localTags.includes(tag.name);
              return (
                <Flex
                  key={tag.id}
                  align="center"
                  className={cn(
                    'px-2 pr-3 py-1.5 rounded-sm cursor-pointer transition-colors text-sm hover:bg-accent hover:text-accent-foreground',
                    isSelected ? 'bg-background/10 text-foreground-solid font-medium' : 'text-foreground',
                  )}
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => toggleTag(tag.name)}
                >
                  <Box
                    className="w-3 h-3 rounded-sm mr-3 shrink-0"
                    style={{
                      backgroundColor:
                        tag.color && tag.color !== 'transparent' ? tag.color : 'var(--color-brand-500)',
                    }}
                  />
                  <Text as="span" className="flex-1 truncate">
                    {tag.name}
                  </Text>
                  {isSelected && <IconCheck className="w-4 h-4 shrink-0" />}
                </Flex>
              );
            })}

            {searchTerm && !exactMatchExists && (
              <Flex
                align="center"
                className="px-2 pr-3 py-1.5 rounded-sm cursor-pointer hover:bg-accent text-sm text-foreground active:scale-95"
                onMouseDown={(e) => e.preventDefault()}
                onClick={handleInitCreate}
              >
                <Box className="relative w-5 h-5 mr-2 shrink-0 flex items-center justify-center">
                  <IconTag className="w-4 h-4 absolute" />
                  <IconPlus className="w-3 h-3 absolute top-0 right-0 bg-background rounded-full translate-x-1 -translate-y-1" />
                </Box>
                <Text as="span" className="flex-1 truncate">
                  Create tag &quot;{searchTerm}&quot;
                </Text>
              </Flex>
            )}

            {filteredTags.length === 0 && (!searchTerm || exactMatchExists) && (
              <Box className="px-3 py-4 text-center text-sm text-muted-foreground">
                No tags found.
              </Box>
            )}
          </Box>

          <Flex align="center" gap="sm" className="p-2 border-t border-border bg-muted/30">
            <Button variant="outline" size="sm" className="flex-1" onClick={onClose}>
              Cancel
            </Button>
            <Button size="sm" onClick={() => void handleSave()} className="flex-1">
              Save Tags
            </Button>
          </Flex>
        </Flex>
      )}

      {view === 'create' && (
        <Flex direction="col" className="p-3">
          <Text className="text-sm font-semibold text-foreground mb-3">Create Tag</Text>

          <Flex align="center" gap="xs" className="mb-4">
            <ColorPicker
              value={draftColor}
              onChange={setDraftColor}
              trigger={
                <Button variant="ghost" size="icon" className="shrink-0 h-9 w-9">
                  <ColorBox className="w-5 h-5 rounded-sm shadow-sm" bgColor={draftColor} />
                </Button>
              }
            />

            <Input
              ref={createInputRef}
              value={draftName}
              onChange={(e) => setDraftName(e.target.value)}
              placeholder="Tag name"
              className="flex-1"
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  void handleSaveCreate();
                }
              }}
            />
          </Flex>

          <Flex align="center" gap="sm" className="pt-2 border-t border-border mt-2">
            <Button
              variant="outline"
              size="sm"
              className="flex-1"
              onClick={() => {
                setView('list');
                setTimeout(() => {
                  inputRef.current?.focus();
                }, INSTANT_ACTION_MS);
              }}
            >
              Cancel
            </Button>
            <Button
              size="sm"
              className="flex-1"
              onClick={() => void handleSaveCreate()}
              disabled={!draftName.trim()}
            >
              Create
            </Button>
          </Flex>
        </Flex>
      )}
    </Box>
  );
}

export function TaskTagsPopover({
  tags: initialTags,
  onChange,
  open: controlledOpen,
  onOpenChange: setControlledOpen,
  children,
  side = 'bottom',
  align = 'start',
  sideOffset = 4,
}: TaskTagsPopoverProps) {
  const [uncontrolledOpen, setUncontrolledOpen] = useState(false);
  const open = controlledOpen ?? uncontrolledOpen;
  const setOpen = setControlledOpen ?? setUncontrolledOpen;

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent
        side={side}
        align={align}
        sideOffset={sideOffset}
        className="w-64 p-0 overflow-hidden"
        style={{ maxHeight: 'var(--radix-popover-content-available-height)' }}
      >
        <TaskTagsView tags={initialTags} onChange={onChange} onClose={() => setOpen(false)} />
      </PopoverContent>
    </Popover>
  );
}

export type WidgetTagsViewProps = TaskTagsViewProps;
export { TaskTagsView as WidgetTagsView };
export { TaskTagsPopover as WidgetTagsPopover };
