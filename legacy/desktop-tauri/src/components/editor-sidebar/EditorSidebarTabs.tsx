import type React from 'react';
import { useState } from 'react';
import {
  IconCheck,
  IconChevronRight,
  IconChevronDown,
  IconFile,
  IconMusic,
  IconLink,
} from '@tabler/icons-react';
import { Flex } from '@/components/ui/Flex';
import { ActionArea } from '@/components/ui/ActionArea';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import type { TocNode, useEditorSidebarData } from '@/hooks/useEditorSidebarData';

export { EditorFindPanel } from './EditorFindPanel';

type SidebarData = ReturnType<typeof useEditorSidebarData>;

const TAB_HEADER_CLS =
  'flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-semibold text-sidebar-foreground/90 mb-1';

function TocTreeNode({
  node,
  scrollToBlock,
  activeHeadingId,
}: {
  node: TocNode;
  scrollToBlock: (id: string) => void;
  activeHeadingId: string | null;
}) {
  const [isExpanded, setIsExpanded] = useState(true);
  const hasChildren = node.children.length > 0;
  const isActive = activeHeadingId === node.id;

  return (
    <Box>
      <ActionArea
        className={`text-sm hover:bg-accent text-left py-1.5 pr-2 rounded-r-md transition-colors flex items-center gap-1 group -ml-[2px] border-l-2 active:scale-[0.98] ${
          isActive
            ? 'text-primary font-medium bg-accent/50 border-foreground'
            : 'text-foreground border-transparent hover:border-border'
        }`}
        style={{ paddingLeft: `${(node.level - 1) * 12 + 12}px` }}
        onClick={() => scrollToBlock(node.id)}
      >
        <span className="truncate flex-1">{node.text || 'Empty heading'}</span>

        {hasChildren && (
          <Box
            as="span"
            className="p-0.5 rounded hover:bg-accent-foreground/10 cursor-pointer text-foreground/50 hover:text-foreground transition-all shrink-0 active:scale-[0.98] opacity-0 group-hover:opacity-100"
            onClick={(e: React.MouseEvent) => {
              e.stopPropagation();
              setIsExpanded((prev) => !prev);
            }}
          >
            {isExpanded ? (
              <IconChevronDown className="w-4 h-4" strokeWidth={2} />
            ) : (
              <IconChevronRight className="w-4 h-4" strokeWidth={2} />
            )}
          </Box>
        )}
      </ActionArea>
      {hasChildren && isExpanded && (
        <Box>
          {node.children.map((child) => (
            <TocTreeNode
              key={child.id}
              node={child}
              scrollToBlock={scrollToBlock}
              activeHeadingId={activeHeadingId}
            />
          ))}
        </Box>
      )}
    </Box>
  );
}

export function EditorTocPanel({
  tocTree,
  scrollToBlock,
  activeHeadingId,
}: {
  tocTree: TocNode[];
  scrollToBlock: (id: string) => void;
  activeHeadingId: string | null;
}) {
  return (
    <>
      <Box className={TAB_HEADER_CLS}>Table of Contents</Box>
      {tocTree.length === 0 ? (
        <Box className="text-sm text-muted-foreground px-2">No headings found.</Box>
      ) : (
        <Flex direction="col" className="gap-0.5 border-l-2 border-border/40 ml-1 py-1">
          {tocTree.map((item) => (
            <TocTreeNode
              key={item.id}
              node={item}
              scrollToBlock={scrollToBlock}
              activeHeadingId={activeHeadingId}
            />
          ))}
        </Flex>
      )}
    </>
  );
}

export function EditorTasksPanel({
  tasks,
  scrollToBlock,
}: {
  tasks: SidebarData['tasks'];
  scrollToBlock: (id: string) => void;
}) {
  return (
    <>
      <Box className={TAB_HEADER_CLS}>Tasks</Box>
      {tasks.length === 0 ? (
        <Box className="text-sm text-muted-foreground px-2">No tasks found.</Box>
      ) : (
        <Flex direction="col" className="gap-1">
          {tasks.map((item) => (
            <ActionArea
              key={item.id}
              onClick={() => scrollToBlock(item.id)}
              className="flex items-start gap-2 py-1.5 px-2 rounded-md transition-colors text-left active:scale-[0.98] hover:bg-black/5 dark:hover:bg-white/10"
            >
              <Box
                className="mt-0.5 shrink-0 text-muted-foreground hover:text-foreground cursor-pointer active:scale-95 transition-transform"
                onClick={(e) => {
                  e.stopPropagation();
                  window.dispatchEvent(
                    new CustomEvent('noto:toggle-task', { detail: { blockId: item.id, checked: !item.checked } }),
                  );
                }}
              >
                <Box
                  className={`w-3.5 h-3.5 mt-[3px] rounded-[3px] border-[1.25px] flex items-center justify-center transition-colors ${
                    item.checked ? 'bg-primary border-primary text-primary-foreground' : 'border-muted-foreground/60'
                  }`}
                >
                  {item.checked && <IconCheck className="w-3 h-3 -mt-[0.5px]" strokeWidth={2.5} />}
                </Box>
              </Box>
              <span
                className={`text-sm truncate ${item.checked ? 'line-through text-muted-foreground' : 'text-foreground'}`}
              >
                {item.text || 'Empty task'}
              </span>
            </ActionArea>
          ))}
        </Flex>
      )}
    </>
  );
}

function AttachmentThumbnail({ item }: { item: SidebarData['attachments'][number] }) {
  if (item.type === 'image') {
    return <img src={item.url} alt={item.name} className="w-full h-full object-cover" />;
  }
  if (item.type === 'video') {
    return (
      <video src={item.url} className="w-full h-full object-cover">
        <track kind="captions" />
      </video>
    );
  }
  const Icon = item.type === 'audio' ? IconMusic : item.type === 'file' ? IconFile : IconLink;
  return (
    <>
      <Icon className="w-5 h-5" />
      {item.type === 'file' && (
        <Box className="absolute bottom-0 right-0 text-[9px] font-bold bg-background pl-1 pt-0.5 pb-0 pr-0.5 rounded-tl-md text-primary uppercase truncate leading-none">
          {item.name.split('.').pop()?.substring(0, 4)}
        </Box>
      )}
    </>
  );
}

export function EditorAttachmentsPanel({
  attachments,
  scrollToBlock,
}: {
  attachments: SidebarData['attachments'];
  scrollToBlock: (id: string) => void;
}) {
  return (
    <>
      <Box className={TAB_HEADER_CLS}>Attachments</Box>
      {attachments.length === 0 ? (
        <Box className="text-sm text-muted-foreground px-2">No attachments found.</Box>
      ) : (
        <Flex direction="col" className="px-1">
          {attachments.map((item, index) => (
            <ActionArea
              key={item.id}
              onClick={() => scrollToBlock(item.id)}
              className={`flex items-center gap-3 py-2 px-2 transition-colors text-left hover:bg-black/5 dark:hover:bg-white/10 active:scale-[0.98] ${
                index !== attachments.length - 1 ? 'border-b border-border/40' : ''
              }`}
            >
              <Box className="relative shrink-0 flex items-center justify-center w-10 h-10 bg-accent/50 rounded-md text-muted-foreground overflow-hidden border border-border/50">
                <AttachmentThumbnail item={item} />
              </Box>
              <Text className="text-sm font-medium text-sidebar-foreground/90 truncate flex-1" title={item.name}>
                {item.name}
              </Text>
            </ActionArea>
          ))}
        </Flex>
      )}
    </>
  );
}
