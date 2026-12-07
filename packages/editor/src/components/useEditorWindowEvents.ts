import { useEffect } from 'react';
import type { useCreateBlockNote } from '@blocknote/react';

type BlockNoteInstance = ReturnType<typeof useCreateBlockNote>;

interface TraversableBlock {
  id: string;
  content?: Array<Record<string, unknown> & { text?: string }>;
  children?: TraversableBlock[];
}

function findHoveredBlockElement(clientX: number, clientY: number): HTMLElement | null {
  let target = document.elementFromPoint(clientX, clientY) as HTMLElement | null;
  while (target && target !== document.body) {
    if (target.getAttribute('data-id')) {
      return target;
    }
    target = target.parentElement;
  }
  return null;
}

const DIRECT_INSERT_BLOCK_MAP: Record<string, { type: string; props?: Record<string, unknown> }> = {
  math: { type: 'math', props: { formula: 'E = mc^2' } },
  chart: { type: 'chart' },
  echarts: { type: 'chart' },
  whiteboardBlock: { type: 'whiteboard' },
  whiteboard: { type: 'whiteboard' },
  mermaid: { type: 'mermaid' },
  qr: { type: 'qr' },
  barcode: { type: 'barcode' },
  card: { type: 'card' },
  cardBlock: { type: 'card' },
  file: { type: 'file' },
  image: { type: 'image' },
  gallery: { type: 'gallery' },
  kanban: { type: 'kanban' },
};

async function insertDroppedBlock(
  editor: BlockNoteInstance,
  insertType: string,
  targetBlock: Parameters<BlockNoteInstance['insertBlocks']>[1],
) {
  const insertParsedBlocks = (rawBlocks: unknown[]) => {
    editor.insertBlocks(
      rawBlocks as Parameters<BlockNoteInstance['insertBlocks']>[0],
      targetBlock,
      'after',
    );
  };

  if (insertType === 'text') {
    editor.insertBlocks([{ type: 'paragraph', content: '' }], targetBlock, 'after');
    return;
  }
  if (insertType === 'code') {
    editor.insertBlocks([{ type: 'codeBlock', content: '' }], targetBlock, 'after');
    return;
  }
  if (insertType === 'pageBreak' || insertType === 'hr:single' || insertType === 'table:3:3') {
    const html =
      insertType === 'table:3:3'
        ? '<table><tbody><tr><td><p></p></td><td><p></p></td><td><p></p></td></tr><tr><td><p></p></td><td><p></p></td><td><p></p></td></tr><tr><td><p></p></td><td><p></p></td><td><p></p></td></tr></tbody></table>'
        : '<hr>';
    const blocks = await (
      editor as unknown as { tryParseHTMLToBlocks?: (h: string) => Promise<unknown[]> }
    ).tryParseHTMLToBlocks?.(html);
    if (blocks && blocks.length > 0) {
      insertParsedBlocks(blocks);
    }
    return;
  }

  const mapped = DIRECT_INSERT_BLOCK_MAP[insertType];
  if (mapped) {
    insertParsedBlocks([mapped.props ? { type: mapped.type, props: mapped.props } : { type: mapped.type }]);
    return;
  }

  editor.insertBlocks([{ type: 'paragraph', content: `[${insertType}]` }], targetBlock, 'after');
}

export function useEditorWindowEvents(editor: BlockNoteInstance, isReadOnly?: boolean) {
  useEffect(() => {
    if (isReadOnly) return;
    const handleAiContent = async (e: Event) => {
      const customEvent = e as CustomEvent<{ markdown: string }>;
      if (!customEvent.detail?.markdown) return;
      try {
        const blocks = await editor.tryParseMarkdownToBlocks(customEvent.detail.markdown);
        let targetBlock;
        try {
          targetBlock = editor.getTextCursorPosition().block;
        } catch {
          const documentBlocks = editor.document;
          targetBlock = documentBlocks[documentBlocks.length - 1];
        }
        editor.insertBlocks(blocks, targetBlock, 'after');
      } catch (err) {
        console.error('Failed to insert AI content:', err);
      }
    };
    window.addEventListener('noto:apply-ai-content', handleAiContent);
    return () => window.removeEventListener('noto:apply-ai-content', handleAiContent);
  }, [editor, isReadOnly]);

  useEffect(() => {
    if (isReadOnly) return;
    const handleRefocus = () => {
      editor?.focus();
    };
    window.addEventListener('noto:refocus', handleRefocus);
    return () => window.removeEventListener('noto:refocus', handleRefocus);
  }, [editor, isReadOnly]);

  useEffect(() => {
    if (isReadOnly) return;
    let dropIndicator: HTMLDivElement | null = null;
    let currentTargetBlockId: string | null = null;

    const cleanupIndicator = () => {
      if (dropIndicator) {
        dropIndicator.remove();
        dropIndicator = null;
      }
      currentTargetBlockId = null;
    };

    const handleDragOver = (e: DragEvent) => {
      if (!e.dataTransfer?.types.includes('application/noto-insert')) return;
      e.preventDefault();
      e.stopPropagation();
      e.dataTransfer.dropEffect = 'copy';

      const blockElement = findHoveredBlockElement(e.clientX, e.clientY);
      if (!blockElement) {
        cleanupIndicator();
        return;
      }

      const rect = blockElement.getBoundingClientRect();
      const blockId = blockElement.getAttribute('data-id');
      if (blockId !== currentTargetBlockId || !dropIndicator) {
        currentTargetBlockId = blockId;
        if (!dropIndicator) {
          dropIndicator = document.createElement('div');
          dropIndicator.className = 'noto-custom-drop-cursor';
          dropIndicator.style.position = 'fixed';
          dropIndicator.style.height = '4px';
          dropIndicator.style.backgroundColor = 'hsl(var(--border))';
          dropIndicator.style.borderRadius = '2px';
          dropIndicator.style.pointerEvents = 'none';
          dropIndicator.style.zIndex = '9999';
          document.body.appendChild(dropIndicator);
        }
        dropIndicator.style.top = `${rect.bottom - 2}px`;
        dropIndicator.style.left = `${rect.left}px`;
        dropIndicator.style.width = `${rect.width}px`;
      }
    };

    const handleDragLeave = (e: DragEvent) => {
      if (!e.dataTransfer?.types.includes('application/noto-insert')) return;
      if (e.clientX <= 0 || e.clientY <= 0 || e.clientX >= window.innerWidth || e.clientY >= window.innerHeight) {
        cleanupIndicator();
      }
    };

    const handleDrop = async (e: DragEvent) => {
      const insertType = e.dataTransfer?.getData('application/noto-insert');
      if (!insertType || !editor) return;

      e.preventDefault();
      e.stopPropagation();
      cleanupIndicator();

      const blockElement = findHoveredBlockElement(e.clientX, e.clientY);
      const blockId = blockElement?.getAttribute('data-id') ?? null;
      const targetBlock =
        (blockId ? editor.getBlock(blockId) : undefined) ??
        editor.document[editor.document.length - 1];

      try {
        await insertDroppedBlock(editor, insertType, targetBlock);
        editor.focus();
      } catch (err) {
        console.error('Failed to insert block from drop:', err);
      }
    };

    window.addEventListener('dragover', handleDragOver, { capture: true });
    window.addEventListener('dragleave', handleDragLeave, { capture: true });
    window.addEventListener('drop', handleDrop, { capture: true });

    return () => {
      cleanupIndicator();
      window.removeEventListener('dragover', handleDragOver, { capture: true });
      window.removeEventListener('dragleave', handleDragLeave, { capture: true });
      window.removeEventListener('drop', handleDrop, { capture: true });
    };
  }, [editor, isReadOnly]);

  useEffect(() => {
    if (isReadOnly) return;
    const handleToggleTask = (e: Event) => {
      const customEvent = e as CustomEvent<{ blockId: string; checked: boolean }>;
      if (!customEvent.detail) return;
      const { blockId, checked } = customEvent.detail;
      const block = editor.getBlock(blockId);
      if (block?.type === 'checkListItem') {
        editor.updateBlock(blockId, { props: { ...block.props, checked } });
      }
    };
    window.addEventListener('noto:toggle-task', handleToggleTask);
    return () => window.removeEventListener('noto:toggle-task', handleToggleTask);
  }, [editor, isReadOnly]);

  useEffect(() => {
    if (isReadOnly) return;
    const handleReplaceText = (e: Event) => {
      const customEvent = e as CustomEvent<{
        searchStr: string;
        replaceStr: string;
        matchCase: boolean;
        replaceAll: boolean;
      }>;
      if (!customEvent.detail?.searchStr) return;
      const { searchStr, replaceStr, matchCase, replaceAll } = customEvent.detail;
      const escaped = searchStr.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      const flags = `${replaceAll ? 'g' : ''}${matchCase ? '' : 'i'}`;
      const regex = new RegExp(escaped, flags);
      let replacedCount = 0;

      const replaceInlineContent = (content: TraversableBlock['content']) => {
        if (!Array.isArray(content)) return { isModified: false, nextContent: content };
        let isModified = false;
        const nextContent = content.map((item) => {
          const canReplace = replaceAll || replacedCount === 0;
          if (!canReplace || typeof item !== 'object' || typeof item.text !== 'string') {
            return item;
          }
          const updated = item.text.replace(regex, replaceStr);
          if (updated === item.text) return item;
          isModified = true;
          if (!replaceAll) replacedCount += 1;
          return { ...item, text: updated };
        });
        return { isModified, nextContent };
      };

      const shouldStopSingleReplace = () => !replaceAll && replacedCount > 0;

      const processSingleBlock = (rawBlock: unknown) => {
        if (!rawBlock || typeof rawBlock !== 'object' || shouldStopSingleReplace()) return;
        const block = rawBlock as TraversableBlock;
        const { isModified, nextContent } = replaceInlineContent(block.content);
        if (isModified) {
          editor.updateBlock(
            block.id,
            { content: nextContent } as Parameters<typeof editor.updateBlock>[1],
          );
        }
        if (!shouldStopSingleReplace() && Array.isArray(block.children) && block.children.length > 0) {
          traverseAndReplace(block.children);
        }
      };

      function traverseAndReplace(blocks: unknown[]) {
        if (!Array.isArray(blocks)) return;
        for (const rawBlock of blocks) {
          if (shouldStopSingleReplace()) return;
          processSingleBlock(rawBlock);
        }
      }

      traverseAndReplace(editor.document);
    };

    window.addEventListener('noto:replace-text', handleReplaceText);
    return () => window.removeEventListener('noto:replace-text', handleReplaceText);
  }, [editor, isReadOnly]);
}
