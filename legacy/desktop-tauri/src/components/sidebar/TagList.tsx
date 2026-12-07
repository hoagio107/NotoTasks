import { IconChevronRight, IconPointFilled } from '@tabler/icons-react';
import { useState, useMemo } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Text } from '@/components/ui/Text';
import { Box } from '@/components/ui/Box';
import { Collapsible, CollapsibleTrigger, CollapsibleContent } from '@/components/ui/collapsible';
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuItem,
  SidebarMenuButton,
  SidebarMenuSub,
  SidebarMenuSubItem,
  SidebarMenuSubButton,
} from '@/components/ui/sidebar';
import { useNotesStore } from '@/stores/useNotesStore';
import { useTranslation } from '@/i18n';

interface TagNode {
  path: string;
  label: string;
  hasNotes: boolean;
  count: number;
  children: TagNode[];
}

type TagIndexNote = { tags?: string[]; isTrashed?: boolean; isTemplate?: boolean };

function countExactTagMatches(notes?: TagIndexNote[]): Map<string, number> {
  const exactCounts = new Map<string, number>();
  if (!notes) return exactCounts;
  for (const note of notes) {
    if (note.isTrashed || note.isTemplate) continue;
    for (const tag of note.tags ?? []) {
      exactCounts.set(tag, (exactCounts.get(tag) ?? 0) + 1);
    }
  }
  return exactCounts;
}

function createTagNodeMap(tags: string[], exactCounts: Map<string, number>): Map<string, TagNode> {
  const nodeMap = new Map<string, TagNode>();
  for (const tag of tags) {
    const parts = tag.split('/');
    let currentPath = '';
    for (let i = 0; i < parts.length; i++) {
      const segment = parts[i];
      currentPath = i === 0 ? segment : `${currentPath}/${segment}`;
      if (!nodeMap.has(currentPath)) {
        nodeMap.set(currentPath, {
          path: currentPath,
          label: segment,
          hasNotes: exactCounts.has(currentPath),
          count: 0,
          children: [],
        });
      }
    }
  }
  return nodeMap;
}

function wireAndSortTagNodes(nodeMap: Map<string, TagNode>): TagNode[] {
  for (const [path, node] of nodeMap) {
    const lastSlash = path.lastIndexOf('/');
    if (lastSlash === -1) continue;
    const parent = nodeMap.get(path.slice(0, lastSlash));
    if (parent) parent.children.push(node);
  }
  for (const node of nodeMap.values()) {
    node.children.sort((a, b) => a.label.localeCompare(b.label));
  }
  return Array.from(nodeMap.values())
    .filter((n) => !n.path.includes('/'))
    .sort((a, b) => a.label.localeCompare(b.label));
}

function populateSubtreeCounts(
  node: TagNode,
  exactCounts: Map<string, number>,
): number {
  let count = exactCounts.get(node.path) ?? 0;
  for (const child of node.children) {
    count += populateSubtreeCounts(child, exactCounts);
  }
  node.count = count;
  return count;
}

function buildTagTree(tags: string[], index: { notes: TagIndexNote[] } | null): TagNode[] {
  const exactCounts = countExactTagMatches(index?.notes);
  const nodeMap = createTagNodeMap(tags, exactCounts);
  const roots = wireAndSortTagNodes(nodeMap);
  for (const root of roots) {
    populateSubtreeCounts(root, exactCounts);
  }
  return roots;
}

interface TagTreeItemProps {
  node: TagNode;
  depth: number;
  selectedTag: string | null;
  onSelect: (path: string) => void;
}

function TagTreeItem({ node, depth, selectedTag, onSelect }: TagTreeItemProps) {
  const [isOpen, setIsOpen] = useState(false);
  const hasChildren = node.children.length > 0;

  const { filterMode } = useNotesStore(useShallow((s) => ({ filterMode: s.filterMode })));

  const isActive =
    filterMode === 'tag' &&
    selectedTag !== null &&
    (selectedTag === node.path || selectedTag.startsWith(`${node.path}/`));

  const handleClick = () => {
    onSelect(node.path);
    if (hasChildren) setIsOpen((prev) => !prev);
  };

  const isTopLevel = depth === 0;
  const ItemWrapper = isTopLevel ? SidebarMenuItem : SidebarMenuSubItem;
  const ButtonWrapper = isTopLevel ? SidebarMenuButton : SidebarMenuSubButton;

  return (
    <Collapsible open={isOpen} onOpenChange={setIsOpen}>
      <ItemWrapper>
        <ButtonWrapper isActive={isActive} onClick={handleClick}>
          {hasChildren ? (
            <IconChevronRight className={`transition-transform duration-150 ${isOpen ? 'rotate-90' : ''}`} />
          ) : (
            <IconPointFilled className="opacity-50 w-4 h-4" />
          )}

          <span className="truncate font-semibold text-sm">{node.label}</span>

          <span className="ml-auto text-[11px] font-medium text-sidebar-foreground/40">{node.count}</span>
        </ButtonWrapper>

        {hasChildren && (
          <CollapsibleContent>
            <SidebarMenuSub>
              {node.children.map((child) => (
                <TagTreeItem
                  key={child.path}
                  node={child}
                  depth={depth + 1}
                  selectedTag={selectedTag}
                  onSelect={onSelect}
                />
              ))}
            </SidebarMenuSub>
          </CollapsibleContent>
        )}
      </ItemWrapper>
    </Collapsible>
  );
}

const ROOT_DEPTH = 0;

export function TagList() {
  const { t } = useTranslation();
  const { allTags, index, selectedTag, filterByTag } = useNotesStore(
    useShallow((s) => ({
      allTags: s.allTags,
      index: s.index,
      selectedTag: s.selectedTag,
      filterByTag: s.filterByTag,
    })),
  );
  const [isExpanded, setIsExpanded] = useState(true);

  const tagTree = useMemo(() => buildTagTree(allTags(), index), [allTags, index]);

  const handleSelect = (path: string) => {
    const { filterMode } = useNotesStore.getState();
    if (selectedTag === path && filterMode === 'tag') {
      filterByTag(null);
    } else {
      filterByTag(path);
    }
  };

  return (
    <Collapsible open={isExpanded} onOpenChange={setIsExpanded} className="group/collapsible">
      <SidebarGroup>
        <CollapsibleTrigger asChild>
          <SidebarGroupLabel className="cursor-pointer hover:text-sidebar-foreground w-full transition-colors">
            <span className="flex-1 text-left">{t.sidebar.tags}</span>
          </SidebarGroupLabel>
        </CollapsibleTrigger>

        <CollapsibleContent className="overflow-hidden data-closed:animate-collapsible-up data-open:animate-collapsible-down data-popup-open:animate-collapsible-down">
          <SidebarGroupContent>
            <SidebarMenu>
              {tagTree.length === 0 ? (
                <Box className="px-3 py-1">
                  <Text className="text-xs text-muted-foreground italic">{t.sidebar.noTagsYet}</Text>
                </Box>
              ) : (
                tagTree.map((node) => (
                  <TagTreeItem
                    key={node.path}
                    node={node}
                    depth={ROOT_DEPTH}
                    selectedTag={selectedTag}
                    onSelect={handleSelect}
                  />
                ))
              )}
            </SidebarMenu>
          </SidebarGroupContent>
        </CollapsibleContent>
      </SidebarGroup>
    </Collapsible>
  );
}
