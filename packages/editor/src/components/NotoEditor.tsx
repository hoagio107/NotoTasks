import React, { useMemo, useEffect, useRef, useCallback, memo } from 'react';
import { BlockNoteView } from '@blocknote/shadcn';
import {
  useCreateBlockNote,
  SuggestionMenuController,
  FormattingToolbarController,
} from '@blocknote/react';
import {
  BlockNoteSchema,
  defaultBlockSpecs,
  defaultInlineContentSpecs,
  createCodeBlockSpec,
  type BlockSpecs,
} from '@blocknote/core';
import { en, vi } from '@blocknote/core/locales';
import { codeBlockOptions } from '@blocknote/code-block/index.js';
import {
  EDITOR_CHANGE_SERIALIZE_MS,
  LANGUAGE_DETECT_DEBOUNCE_MS,
} from '../constants/index.js';
import { CustomFilePanelController } from './CustomFilePanelController.js';
import {
  guessLanguage,
  sanitizeContent,
  MentionInlineContent,
  HashtagInlineContent,
} from './editorHelpers.js';
import {
  useCustomFormattingToolbar,
  useEditorSuggestionMenus,
  type SelectedToolbarBlock,
} from './editorMenusAndToolbar.js';
import { useEditorWindowEvents } from './useEditorWindowEvents.js';

import { withMultiColumn } from '@blocknote/xl-multi-column/blocks/schema.js';
import { multiColumnDropCursor } from '@blocknote/xl-multi-column/extensions/DropCursor/multiColumnDropCursor.js';
import { en as multiColumnLocaleEn } from '@blocknote/xl-multi-column/i18n/locales/en.js';
import { vi as multiColumnLocaleVi } from '@blocknote/xl-multi-column/i18n/locales/vi.js';

import { AIExtension } from '@blocknote/xl-ai/AIExtension.js';
import { AIMenuController } from '@blocknote/xl-ai/components/AIMenu/AIMenuController.js';
import { en as aiLocaleEn } from '@blocknote/xl-ai/i18n/locales/en.js';
import { vi as aiLocaleVi } from '@blocknote/xl-ai/i18n/locales/vi.js';

export type EditorReadyInstance = ReturnType<typeof useCreateBlockNote> & {
  flushPendingChanges: () => void;
};

export interface NotoEditorProps {
  id: string;
  initialContent?: unknown;
  isDarkMode?: boolean;
  isReadOnly?: boolean;
  locale?: 'vi' | 'en';
  onDirty?: () => void;
  onChange?: (document: unknown[]) => void;
  onEditorReady?: (editor: EditorReadyInstance) => void;
  uploadFile?: (file: File) => Promise<string>;
  uploadURL?: (url: string) => Promise<string>;
  notes?: { id: string; title: string }[];
  aiBaseUrl?: string;
  aiModel?: string;
  customBlocks?: BlockSpecs;
  renderCustomToolbarItems?: (
    editor: ReturnType<typeof useCreateBlockNote>,
    selectedBlocks: SelectedToolbarBlock[],
  ) => React.ReactNode;
}

function NotoEditorInner({
  id,
  initialContent,
  isDarkMode,
  isReadOnly,
  locale = 'en',
  onDirty,
  onChange,
  onEditorReady,
  uploadFile,
  uploadURL,
  notes = [],
  aiBaseUrl = 'http://localhost:11434/v1',
  aiModel: _aiModel = 'qwen2.5:latest',
  customBlocks = {},
  renderCustomToolbarItems,
}: NotoEditorProps) {
  const sanitizedContent = useMemo(() => sanitizeContent(initialContent), [initialContent]);
  const notesRef = useRef(notes);
  notesRef.current = notes;
  const onDirtyRef = useRef(onDirty);
  onDirtyRef.current = onDirty;
  const onChangeRef = useRef(onChange);
  onChangeRef.current = onChange;

  const schema = useMemo(() => {
    const base = BlockNoteSchema.create({
      blockSpecs: {
        ...defaultBlockSpecs,
        codeBlock: createCodeBlockSpec(codeBlockOptions),
        ...customBlocks,
      },
      inlineContentSpecs: {
        ...defaultInlineContentSpecs,
        mention: MentionInlineContent,
        hashtag: HashtagInlineContent,
      },
    });
    return withMultiColumn(base);
  }, [customBlocks]);

  const extensions = useMemo(
    () => (isReadOnly || !aiBaseUrl ? [] : [AIExtension({})]),
    [aiBaseUrl, isReadOnly],
  );

  const dictionary = useMemo(
    () =>
      locale === 'vi'
        ? { ...vi, multi_column: multiColumnLocaleVi, ai: aiLocaleVi }
        : { ...en, multi_column: multiColumnLocaleEn, ai: aiLocaleEn },
    [locale],
  );

  const editor = useCreateBlockNote(
    {
      schema,
      initialContent: sanitizedContent as NonNullable<
        Parameters<typeof useCreateBlockNote>[0]
      >['initialContent'],
      uploadFile,
      dropCursor: multiColumnDropCursor,
      extensions,
      dictionary,
      tables: {
        splitCells: true,
        cellBackgroundColor: true,
        cellTextColor: true,
        headers: true,
      },
    },
    [id, locale],
  );

  useEditorWindowEvents(editor, isReadOnly);

  const serializeTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const debounceTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const hasPendingSerializeRef = useRef(false);

  const flushPendingChanges = useCallback(() => {
    if (serializeTimer.current !== null) {
      clearTimeout(serializeTimer.current);
      serializeTimer.current = null;
    }
    if (hasPendingSerializeRef.current) {
      hasPendingSerializeRef.current = false;
      onChangeRef.current?.(editor.document as unknown[]);
    }
  }, [editor]);

  useEffect(() => {
    if (!editor) return;
    const readyEditor = Object.assign(editor, { flushPendingChanges }) as EditorReadyInstance;
    onEditorReady?.(readyEditor);
  }, [editor, flushPendingChanges, onEditorReady]);

  useEffect(() => {
    const handleBeforeUnload = () => flushPendingChanges();
    window.addEventListener('beforeunload', handleBeforeUnload);
    return () => {
      window.removeEventListener('beforeunload', handleBeforeUnload);
      flushPendingChanges();
      if (debounceTimer.current !== null) {
        clearTimeout(debounceTimer.current);
        debounceTimer.current = null;
      }
    };
  }, [flushPendingChanges]);

  const handleEditorChange = useCallback(() => {
    if (!hasPendingSerializeRef.current) {
      hasPendingSerializeRef.current = true;
      onDirtyRef.current?.();
    }
    if (serializeTimer.current !== null) clearTimeout(serializeTimer.current);
    serializeTimer.current = setTimeout(() => {
      serializeTimer.current = null;
      hasPendingSerializeRef.current = false;
      onChangeRef.current?.(editor.document as unknown[]);
    }, EDITOR_CHANGE_SERIALIZE_MS);

    if (debounceTimer.current !== null) clearTimeout(debounceTimer.current);
    debounceTimer.current = setTimeout(() => {
      debounceTimer.current = null;
      try {
        const cursorBlock = editor.getTextCursorPosition()?.block;
        if (cursorBlock?.type === 'codeBlock' && cursorBlock.props.language === 'text') {
          const text = Array.isArray(cursorBlock.content)
            ? cursorBlock.content.map((c: { text?: string }) => c.text ?? '').join('')
            : '';
          const guessed = guessLanguage(text);
          if (guessed) editor.updateBlock(cursorBlock, { props: { language: guessed } });
        }
      } catch (err) {
        console.warn('Code block language auto-detect skipped:', err);
      }
    }, LANGUAGE_DETECT_DEBOUNCE_MS);
  }, [editor]);

  const { getSlashMenuItems, getMentionMenuItems, getHashtagMenuItems } =
    useEditorSuggestionMenus(editor, notesRef);
  const CustomFormattingToolbar = useCustomFormattingToolbar(aiBaseUrl, renderCustomToolbarItems);

  return (
    <BlockNoteView
      editor={editor}
      theme={isDarkMode ? 'dark' : 'light'}
      onChange={handleEditorChange}
      editable={!isReadOnly}
      portalElements={{ default: null }}
      filePanel={false}
      slashMenu={false}
      formattingToolbar={false}
    >
      {!isReadOnly && (
        <>
          <SuggestionMenuController triggerCharacter="/" getItems={getSlashMenuItems} />
          <SuggestionMenuController triggerCharacter="@" getItems={getMentionMenuItems} />
          <SuggestionMenuController triggerCharacter="#" getItems={getHashtagMenuItems} />
          <FormattingToolbarController formattingToolbar={CustomFormattingToolbar} />
          {aiBaseUrl && <AIMenuController />}
          <CustomFilePanelController uploadURL={uploadURL} />
        </>
      )}
    </BlockNoteView>
  );
}

export const NotoEditor = memo(NotoEditorInner);
