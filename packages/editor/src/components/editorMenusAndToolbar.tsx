import type React from 'react';
import { useCallback, useMemo, type MutableRefObject } from 'react';
import {
  FormattingToolbar,
  getDefaultReactSlashMenuItems,
  getFormattingToolbarItems,
  TextAlignButton,
  useBlockNoteEditor,
  useSelectedBlocks,
  type useCreateBlockNote,
} from '@blocknote/react';
import { combineByGroup } from '@blocknote/core';
import { filterSuggestionItems } from '@blocknote/core/extensions';
import { getMultiColumnSlashMenuItems } from '@blocknote/xl-multi-column/extensions/SuggestionMenu/getMultiColumnSlashMenuItems.js';
import { AIToolbarButton } from '@blocknote/xl-ai/components/FormattingToolbar/AIToolbarButton.js';
import { getAISlashMenuItems } from '@blocknote/xl-ai/components/SuggestionMenu/getAISlashMenuItems.js';
import { buildCustomSlashMenuItems } from './editorHelpers.js';

const CUSTOM_MEDIA_TYPES = new Set(['math', 'qr', 'barcode', 'mermaid', 'chart', 'whiteboard']);

export type SelectedToolbarBlock = {
  type: string;
  props: Record<string, unknown>;
  [key: string]: unknown;
};

export function useEditorSuggestionMenus(
  editor: ReturnType<typeof useCreateBlockNote>,
  notesRef: MutableRefObject<{ id: string; title: string }[]>,
) {
  const getSlashMenuItems = useCallback(
    async (query: string) => {
      const insertSlashCustomBlock = (type: string) => {
        editor.insertBlocks(
          [{ type }] as Parameters<typeof editor.insertBlocks>[0],
          editor.getTextCursorPosition().block,
          'after',
        );
      };
      return filterSuggestionItems(
        combineByGroup(
          getDefaultReactSlashMenuItems(editor),
          getMultiColumnSlashMenuItems(editor),
          getAISlashMenuItems(editor),
          buildCustomSlashMenuItems(insertSlashCustomBlock),
        ),
        query,
      );
    },
    [editor],
  );

  const getMentionMenuItems = useCallback(
    async (query: string) => {
      const lowerQuery = query.toLowerCase();
      return notesRef.current
        .filter((n) => n.title.toLowerCase().includes(lowerQuery))
        .map((n) => ({
          key: n.id,
          title: n.title,
          onItemClick: () => {
            editor.insertInlineContent([
              { type: 'mention', props: { noteId: n.id, title: n.title } },
              ' ',
            ]);
          },
        }));
    },
    [editor, notesRef],
  );

  const getHashtagMenuItems = useCallback(
    async (query: string) => {
      if (!query) return [];
      return [
        {
          key: `hashtag-${query}`,
          title: `#${query}`,
          onItemClick: () => {
            editor.insertInlineContent([{ type: 'hashtag', props: { tag: query } }, ' ']);
          },
        },
      ];
    },
    [editor],
  );

  return { getSlashMenuItems, getMentionMenuItems, getHashtagMenuItems };
}

export function useCustomFormattingToolbar(
  aiBaseUrl: string | undefined,
  renderCustomToolbarItems?: (
    editor: ReturnType<typeof useCreateBlockNote>,
    selectedBlocks: SelectedToolbarBlock[],
  ) => React.ReactNode,
) {
  return useMemo(() => {
    const Toolbar = () => {
      const currentEditor = useBlockNoteEditor();
      const selectedBlocks = useSelectedBlocks(currentEditor);

      const defaultItems = getFormattingToolbarItems();
      const rightIndex = defaultItems.findIndex((item) => item.key === 'textAlignRightButton');
      const items =
        rightIndex !== -1
          ? [
              ...defaultItems.slice(0, rightIndex + 1),
              <TextAlignButton textAlignment="justify" key="textAlignJustifyButton" />,
              ...defaultItems.slice(rightIndex + 1),
            ]
          : defaultItems;

      const isCustomMedia =
        selectedBlocks.length > 0 && selectedBlocks.every((b) => CUSTOM_MEDIA_TYPES.has(b.type));

      const finalItems = isCustomMedia
        ? items.filter((item) => {
            const key = String(item.key ?? '');
            return key.includes('textAlign') || key.includes('colorStyle');
          })
        : items;

      return (
        <FormattingToolbar>
          {finalItems}
          {aiBaseUrl && !isCustomMedia && <AIToolbarButton />}
          {renderCustomToolbarItems?.(
            currentEditor as unknown as ReturnType<typeof useCreateBlockNote>,
            selectedBlocks as unknown as SelectedToolbarBlock[],
          )}
        </FormattingToolbar>
      );
    };
    Toolbar.displayName = 'CustomFormattingToolbar';
    return Toolbar;
  }, [aiBaseUrl, renderCustomToolbarItems]);
}
