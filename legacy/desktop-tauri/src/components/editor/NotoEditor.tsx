import React, { useCallback, useEffect, useMemo } from 'react';
import { NotoEditor as ReusableEditor, type EditorReadyInstance } from '@notoplus/editor';
import { toast } from 'sonner';
import { useShallow } from 'zustand/react/shallow';
import { db } from '@/api/db';
import { useEditorScrollPreserver } from '@/hooks/useEditorScrollPreserver';
import { useDesktopLocaleStore } from '@/i18n';
import {
  copyAsText,
  exportAsMarkdown,
  exportAsPDF,
  exportAsTxt,
} from '@/services/editorExportService';
import { useNotesStore } from '@/stores/useNotesStore';
import { Box } from '../ui/Box';
import { isLightColor, shadeColor } from '../ui/color-picker';
import { Text } from '../ui/Text';
import { appCustomBlocks } from './blocks';
import { CardFormattingToolbar } from './blocks/CardBlock';
import { CodeBlockHoverMenu } from './CodeBlockHoverMenu/CodeBlockHoverMenu';
import { EditorSaveStatusIndicator, EditorStyleOverrides } from './EditorStyleOverrides';
import { NoteCanvasHeader } from './NoteCanvasHeader';

export function NotoEditor() {
  const {
    activeTabId,
    activeNoteId,
    isReadOnly,
    isDarkMode,
    markActiveNoteSaving,
    saveActiveNoteContent,
    noteReloadNonce,
    isWidePage,
    separatorStyle,
    documentColor,
    fontStyle,
    rawTextColor,
  } = useNotesStore(
    useShallow((state) => {
      const note = state.activeNote();
      return {
        activeTabId: state.activeTabId,
        activeNoteId: state.activeNoteId,
        isReadOnly: state.isReadOnly || state.isPresentMode,
        isDarkMode: state.isDarkMode,
        markActiveNoteSaving: state.markActiveNoteSaving,
        saveActiveNoteContent: state.saveActiveNoteContent,
        noteReloadNonce: state.noteReloadNonce,
        isWidePage: note?.isWidePage ?? false,
        separatorStyle: note?.separatorStyle ?? 'line',
        documentColor: note?.documentColor,
        fontStyle: note?.fontStyle || 'default',
        rawTextColor: note?.textColor,
      };
    }),
  );

  const locale = useDesktopLocaleStore((state) => state.locale);

  const mentionNotesSignature = useNotesStore((state) => {
    if (!state.index?.notes) return '';
    return state.index.notes
      .filter((n) => !n.isTrashed && !n.isTemplate)
      .map((n) => `${n.id}\u0000${n.title}`)
      .join('\u0001');
  });

  const scrollContainerRef = React.useRef<HTMLDivElement>(null);
  const [editorInstance, setEditorInstance] = React.useState<EditorReadyInstance | null>(null);

  useEditorScrollPreserver(scrollContainerRef, activeTabId, activeNoteId);

  const fontClass =
    fontStyle === 'serif' ? 'font-serif' : fontStyle === 'mono' ? 'font-mono' : 'font-sans';

  let textColor = rawTextColor;
  if (textColor) {
    const isTextLight = isLightColor(textColor);
    if (isDarkMode && !isTextLight) {
      textColor = shadeColor(textColor, 0.8);
    } else if (!isDarkMode && isTextLight) {
      textColor = shadeColor(textColor, -0.7);
    }
  }

  // Re-read initialContent only on mount or explicit disk reload (`noteReloadNonce`)
  const initialContent = useMemo(
    () => useNotesStore.getState().activeNoteContent,
    // eslint-disable-next-line react-hooks/exhaustive-deps -- intentionally refreshes only on explicit disk reload
    [noteReloadNonce],
  );

  const notesList = useMemo(() => {
    if (!mentionNotesSignature) return [];
    return mentionNotesSignature.split('\u0001').map((entry) => {
      const [id, title] = entry.split('\u0000');
      return { id, title: title ?? '' };
    });
  }, [mentionNotesSignature]);

  const handleUploadFile = useCallback(async (file: File) => {
    let subPath = 'files';
    if (file.type.startsWith('image/')) subPath = 'images';
    else if (file.type.startsWith('video/')) subPath = 'videos';
    else if (file.type.startsWith('audio/')) subPath = 'audios';
    const result = await db.saveMedia(file, subPath);
    return result.url;
  }, []);

  const handleUploadURL = useCallback(async (url: string) => {
    let subPath = 'files';
    if (/\.(jpg|jpeg|png|gif|webp|svg)$/i.test(url)) subPath = 'images';
    else if (/\.(mp4|webm|ogg)$/i.test(url)) subPath = 'videos';
    else if (/\.(mp3|wav|ogg|m4a)$/i.test(url)) subPath = 'audios';
    const result = await db.downloadAndSaveMedia(url, subPath);
    return result.url;
  }, []);

  useEffect(() => {
    const handleOpenMentionedNote = (e: Event) => {
      const noteId = (e as CustomEvent<{ noteId?: string }>).detail?.noteId;
      if (noteId) {
        void useNotesStore.getState().openNote(noteId);
      }
    };
    window.addEventListener('noto:open-note', handleOpenMentionedNote);
    return () => window.removeEventListener('noto:open-note', handleOpenMentionedNote);
  }, []);

  useEffect(() => {
    const handleExport = async (e: Event) => {
      const { format } = (e as CustomEvent<{ format: 'txt' | 'md' | 'pdf' | 'copy' }>).detail;
      if (!editorInstance) {
        toast.error('Editor not ready');
        return;
      }
      editorInstance.flushPendingChanges?.();
      const noteTitle = useNotesStore.getState().activeNote()?.title ?? 'Untitled';
      try {
        if (format === 'copy') {
          await copyAsText(editorInstance);
          toast.success('Copied to clipboard');
        } else if (format === 'txt') {
          await exportAsTxt(editorInstance, noteTitle);
          toast.success('Exported as .txt');
        } else if (format === 'md') {
          await exportAsMarkdown(editorInstance, noteTitle);
          toast.success('Exported as Markdown');
        } else if (format === 'pdf') {
          await exportAsPDF(editorInstance, noteTitle);
          toast.success('Exported as PDF');
        }
      } catch (err) {
        console.error('Export failed:', err);
        toast.error('Export failed');
      }
    };

    window.addEventListener('noto:export', handleExport);
    return () => window.removeEventListener('noto:export', handleExport);
  }, [editorInstance]);

  const renderCustomToolbarItems = useCallback<
    NonNullable<React.ComponentProps<typeof ReusableEditor>['renderCustomToolbarItems']>
  >((editor, selectedBlocks) => {
    if (selectedBlocks.length === 1 && selectedBlocks[0].type === 'card') {
      return <CardFormattingToolbar block={selectedBlocks[0]} editor={editor} />;
    }
    return null;
  }, []);

  if (!activeNoteId) {
    return (
      <Box className="flex-1 flex flex-col items-center justify-center text-muted-foreground p-8 text-center h-full">
        <div className="w-16 h-16 rounded-2xl bg-secondary flex items-center justify-center mb-4">
          <svg
            xmlns="http://www.w3.org/2000/svg"
            width="32"
            height="32"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <path d="M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" />
            <polyline points="14 2 14 8 20 8" />
          </svg>
        </div>
        <Text variant="h3" className="mb-2">
          Select a note
        </Text>
        <Text variant="p">
          Choose a note from the sidebar or create a new one to start writing.
        </Text>
      </Box>
    );
  }

  return (
    <Box
      className="flex-1 flex flex-col h-full overflow-hidden transition-colors duration-150"
      style={{ backgroundColor: documentColor || undefined }}
    >
      <Box
        ref={scrollContainerRef}
        id="editor-scroll-container"
        className="flex-1 overflow-y-auto overflow-x-hidden w-full flex justify-center custom-scrollbar"
      >
        <Box
          id="editor-container"
          className={`w-full pb-32 flex flex-col mx-auto transition-[max-width] duration-200 ${
            isWidePage ? 'max-w-full px-8' : 'max-w-[80%] px-8'
          } ${fontClass} noto-editor-wrapper`}
          data-separator-style={separatorStyle}
          style={{ color: textColor || undefined }}
        >
          <EditorStyleOverrides textColor={textColor} fontStyle={fontStyle} />
          <NoteCanvasHeader />
          <Box className="flex-1 w-full max-w-none relative">
            <ReusableEditor
              key={`${activeNoteId}:${noteReloadNonce}`}
              id={activeNoteId}
              initialContent={initialContent}
              isDarkMode={isDarkMode}
              isReadOnly={isReadOnly}
              locale={locale}
              onDirty={markActiveNoteSaving}
              onChange={saveActiveNoteContent}
              onEditorReady={setEditorInstance}
              uploadFile={handleUploadFile}
              uploadURL={handleUploadURL}
              notes={notesList}
              aiBaseUrl="http://localhost:11434/v1"
              customBlocks={appCustomBlocks}
              renderCustomToolbarItems={renderCustomToolbarItems}
            />
            {editorInstance && <CodeBlockHoverMenu editor={editorInstance} />}
          </Box>
        </Box>
      </Box>

      <EditorSaveStatusIndicator />
    </Box>
  );
}
