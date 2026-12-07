import { useMemo, useState, useEffect } from 'react';
import { useNotesStore } from '../stores/useNotesStore';

export interface TocItem {
  id: string;
  text: string;
  level: number;
}

export interface TocNode extends TocItem {
  children: TocNode[];
}

export interface TaskItem {
  id: string;
  text: string;
  checked: boolean;
}

export interface AttachmentItem {
  id: string;
  url: string;
  type: string;
  name: string;
}

export interface SearchItem {
  id: string;
  text: string;
}

const TOC_LIVE_UPDATE_DEBOUNCE_MS = 180;

const MEDIA_BLOCK_TYPES = new Set(['image', 'video', 'audio', 'file']);

interface CollectedBlocks {
  toc: TocItem[];
  tasks: TaskItem[];
  attachments: AttachmentItem[];
  searchIndex: SearchItem[];
}

function parseAttachmentFromBlock(block: Record<string, unknown>, blockId: string): AttachmentItem | null {
  if (typeof block.type !== 'string' || !MEDIA_BLOCK_TYPES.has(block.type)) return null;
  const props = block.props as Record<string, unknown> | undefined;
  const url = typeof props?.url === 'string' ? props.url : undefined;
  if (!url) return null;
  const explicitName = typeof props?.name === 'string' && props.name ? props.name : '';
  return {
    id: blockId,
    url,
    type: block.type,
    name: explicitName || url.split('/').pop() || 'Unnamed file',
  };
}

function collectSingleBlock(block: Record<string, unknown>, acc: CollectedBlocks): void {
  const blockId = typeof block.id === 'string' ? block.id : '';
  const blockText = extractInlineText(block.content);
  const props = block.props as Record<string, unknown> | undefined;

  if (block.type === 'heading') {
    const level = typeof props?.level === 'number' ? props.level : 1;
    acc.toc.push({ id: blockId, text: blockText, level });
  } else if (block.type === 'checkListItem') {
    acc.tasks.push({ id: blockId, text: blockText, checked: props?.checked === true });
  }

  const attachment = parseAttachmentFromBlock(block, blockId);
  if (attachment) {
    acc.attachments.push(attachment);
  }

  if (blockText.trim().length > 0) {
    acc.searchIndex.push({ id: blockId, text: blockText });
  }
}

function traverseDocumentBlocks(blocks: unknown, acc: CollectedBlocks): void {
  if (!Array.isArray(blocks)) return;
  for (const rawBlock of blocks) {
    if (!rawBlock || typeof rawBlock !== 'object') continue;
    const block = rawBlock as Record<string, unknown>;
    collectSingleBlock(block, acc);
    if (Array.isArray(block.children) && block.children.length > 0) {
      traverseDocumentBlocks(block.children, acc);
    }
  }
}

function buildTocTree(toc: TocItem[]): TocNode[] {
  const tocTree: TocNode[] = [];
  const stack: TocNode[] = [];

  for (const item of toc) {
    const node: TocNode = { ...item, children: [] };
    while (stack.length > 0 && stack[stack.length - 1].level >= node.level) {
      stack.pop();
    }
    if (stack.length === 0) {
      tocTree.push(node);
    } else {
      stack[stack.length - 1].children.push(node);
    }
    stack.push(node);
  }

  return tocTree;
}

interface SidebarContentSnapshot {
  noteId: string | null;
  content: unknown;
}

function extractInlineText(content: unknown): string {
  if (!Array.isArray(content)) return '';
  return content
    .map((item) => {
      if (!item || typeof item !== 'object') return '';
      const entry = item as { text?: string; type?: string; props?: Record<string, unknown>; content?: unknown };
      if (typeof entry.text === 'string') return entry.text;
      if (entry.type === 'mention' && typeof entry.props?.title === 'string') return `@${entry.props.title}`;
      if (entry.type === 'hashtag' && typeof entry.props?.tag === 'string') return `#${entry.props.tag}`;
      if (Array.isArray(entry.content)) return extractInlineText(entry.content);
      return '';
    })
    .join('');
}

export function useEditorSidebarData() {
  const activeNoteId = useNotesStore((state) => state.activeNoteId);

  const [snapshot, setSnapshot] = useState<SidebarContentSnapshot>(() => {
    const initial = useNotesStore.getState();
    return {
      noteId: initial.activeNoteId,
      content: initial.activeNoteContent,
    };
  });

  // 1. Synchronous/immediate sync whenever switching tabs or opening a different note (0ms latency)
  useEffect(() => {
    const current = useNotesStore.getState();
    setSnapshot({
      noteId: current.activeNoteId,
      content: current.activeNoteContent,
    });
  }, [activeNoteId]);

  // 2. Live debounced sync while editing headings/checklists/media in the active note
  useEffect(() => {
    let debounceTimer: ReturnType<typeof setTimeout> | null = null;

    const unsubscribe = useNotesStore.subscribe((state, prevState) => {
      // Tab / Document switch -> immediate 0ms update so TOC never shows another note's headings
      if (state.activeNoteId !== prevState.activeNoteId) {
        if (debounceTimer) {
          clearTimeout(debounceTimer);
          debounceTimer = null;
        }
        setSnapshot({
          noteId: state.activeNoteId,
          content: state.activeNoteContent,
        });
        return;
      }

      // Same document content changed -> live debounced update so editing any Heading updates TOC automatically
      if (state.activeNoteContent !== prevState.activeNoteContent) {
        if (debounceTimer) {
          clearTimeout(debounceTimer);
        }
        const nextNoteId = state.activeNoteId;
        const nextContent = state.activeNoteContent;
        debounceTimer = setTimeout(() => {
          debounceTimer = null;
          setSnapshot((prev) => {
            if (prev.noteId === nextNoteId && prev.content === nextContent) return prev;
            return { noteId: nextNoteId, content: nextContent };
          });
        }, TOC_LIVE_UPDATE_DEBOUNCE_MS);
      }
    });

    return () => {
      if (debounceTimer) {
        clearTimeout(debounceTimer);
      }
      unsubscribe();
    };
  }, []);

  // Ensure if activeNoteId changed during this exact render frame before useEffect commits,
  // we immediately read the active note's fresh content rather than rendering stale previous note TOC!
  const effectiveContent =
    snapshot.noteId === activeNoteId
      ? snapshot.content
      : useNotesStore.getState().activeNoteContent;

  return useMemo(() => {
    const collected: CollectedBlocks = {
      toc: [],
      tasks: [],
      attachments: [],
      searchIndex: [],
    };

    if (effectiveContent && Array.isArray(effectiveContent)) {
      traverseDocumentBlocks(effectiveContent, collected);
    }

    return {
      ...collected,
      tocTree: buildTocTree(collected.toc),
    };
  }, [effectiveContent]);
}
