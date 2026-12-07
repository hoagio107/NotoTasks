import { useCallback, useEffect, useState } from 'react';
import { toast } from 'sonner';
import { db, type NoteMetadata } from '@/api/db';
import { exportService } from '@/services/exportService';
import { ollamaService } from '@/services/ollamaService';
import { useDialogStore } from '@/stores/useDialogStore';
import { useNotesStore } from '@/stores/useNotesStore';
import type { DocumentStatsSummary } from './SidebarInfoSections';

const STATS_DEBOUNCE_MS = 250;
const EMPTY_STATS: DocumentStatsSummary = {
  words: 0,
  characters: 0,
  withoutSpaces: 0,
  blocks: 0,
  readingTime: '0 min',
};

export function useDocumentAndSelectionStats() {
  const [stats, setStats] = useState<DocumentStatsSummary>(EMPTY_STATS);
  const [selectionStats, setSelectionStats] = useState<DocumentStatsSummary>(EMPTY_STATS);

  useEffect(() => {
    const handleSelectionChange = () => {
      const selection = window.getSelection();
      if (!selection || selection.isCollapsed) {
        setSelectionStats(EMPTY_STATS);
        return;
      }
      const text = selection.toString();
      if (!text.trim()) {
        setSelectionStats(EMPTY_STATS);
        return;
      }
      const words = text.trim().split(/\s+/).length;
      const blocks = text.split(/\n\s*\n/).filter((p) => p.trim()).length;
      setSelectionStats({
        words,
        characters: text.length,
        withoutSpaces: text.replace(/\s/g, '').length,
        blocks: blocks === 0 && text ? 1 : blocks,
        readingTime: `${Math.ceil(words / 200)} min`,
      });
    };

    document.addEventListener('selectionchange', handleSelectionChange);
    return () => document.removeEventListener('selectionchange', handleSelectionChange);
  }, []);

  useEffect(() => {
    const computeStats = (content: unknown) => {
      if (!content || !Array.isArray(content)) {
        setStats(EMPTY_STATS);
        return;
      }
      const text = ollamaService.extractPlainText(content);
      const words = text.trim() ? text.trim().split(/\s+/).length : 0;
      setStats({
        words,
        characters: text.length,
        withoutSpaces: text.replace(/\s/g, '').length,
        blocks: content.length,
        readingTime: `${Math.ceil(words / 200)} min`,
      });
    };

    computeStats(useNotesStore.getState().activeNoteContent);

    let timer: ReturnType<typeof setTimeout> | null = null;
    const unsubscribe = useNotesStore.subscribe((state, prevState) => {
      if (state.activeNoteId !== prevState.activeNoteId) {
        if (timer) clearTimeout(timer);
        computeStats(state.activeNoteContent);
        return;
      }
      if (state.activeNoteContent !== prevState.activeNoteContent) {
        if (timer) clearTimeout(timer);
        const nextContent = state.activeNoteContent;
        timer = setTimeout(() => {
          timer = null;
          computeStats(nextContent);
        }, STATS_DEBOUNCE_MS);
      }
    });

    return () => {
      if (timer) clearTimeout(timer);
      unsubscribe();
    };
  }, []);

  return { stats, selectionStats };
}

export function useSidebarInfoActions(
  activeNote: NoteMetadata | null | undefined,
  updateNoteTags: (id: string, tags: string[]) => Promise<void> | void,
) {
  const [isAutoTagging, setIsAutoTagging] = useState(false);
  const confirm = useDialogStore((state) => state.confirm);

  const handleAiAutoTag = useCallback(async () => {
    const currentContent = useNotesStore.getState().activeNoteContent;
    if (!activeNote || !currentContent) return;
    const text = ollamaService.extractPlainText(Array.isArray(currentContent) ? currentContent : []);
    if (!text) {
      toast.warning('Note is empty!');
      return;
    }

    const isOnline = await ollamaService.checkConnection();
    if (!isOnline) {
      toast.error('Ollama is not running. Go to AI tab to connect.');
      return;
    }

    const models = await ollamaService.listModels();
    if (models.length === 0) {
      toast.error('No models found in Ollama.');
      return;
    }

    setIsAutoTagging(true);
    try {
      const result = await ollamaService.quickAction(models[0].name, 'auto_tag', text);
      const suggested: string[] = JSON.parse(result);
      const current = activeNote.tags ?? [];
      void updateNoteTags(activeNote.id, [...new Set([...current, ...suggested])]);
      toast.success(`Added ${suggested.length} tags from AI`);
    } catch (err) {
      console.warn('[SidebarInfoTab] AI auto-tag parse failed:', err);
      toast.error('AI did not return valid tags.');
    } finally {
      setIsAutoTagging(false);
    }
  }, [activeNote, updateNoteTags]);

  const handleCreateBackup = useCallback(async () => {
    if (!activeNote) {
      toast.warning('No active note');
      return;
    }
    await useNotesStore.getState().flushPendingNoteSaves();
    const fileName = await db.createBackup(activeNote.id, activeNote.notebookId);
    if (fileName) {
      toast.success('Backup point created');
    } else {
      toast.error('Backup not available in browser mode');
    }
  }, [activeNote]);

  const exportNoteAs = useCallback(
    async (kind: 'markdown' | 'plaintext') => {
      const currentContent = useNotesStore.getState().activeNoteContent;
      if (!activeNote || !currentContent) {
        toast.warning('No active note');
        return;
      }
      const safeBaseName = activeNote.title.replace(/[^a-z0-9_-]/gi, '_') || 'note';
      const isMd = kind === 'markdown';
      const body = isMd
        ? exportService.toMarkdown(currentContent as unknown[], activeNote.title)
        : exportService.toPlainText(currentContent as unknown[]);
      const fileName = `${safeBaseName}.${isMd ? 'md' : 'txt'}`;
      try {
        await exportService.downloadFile(body, fileName, isMd ? 'text/markdown' : 'text/plain');
        toast.success(`Exported ${fileName}`);
      } catch (err) {
        if (err instanceof Error && err.message === 'User cancelled save dialog') return;
        toast.error(isMd ? 'Failed to export Markdown' : 'Failed to export Plain Text');
      }
    },
    [activeNote],
  );

  const handleDeleteNote = useCallback(async () => {
    const hasLinks = activeNote?.id ? await useNotesStore.getState().checkIfNoteHasLinks(activeNote.id) : false;
    const msg = hasLinks
      ? 'Tài liệu này đang được liên kết hoặc nhúng trong một tài liệu khác. Bạn có chắc chắn muốn xoá không? (Tài liệu sẽ được chuyển vào thùng rác và tự động xoá sau 30 ngày)'
      : 'Are you sure you want to delete this document? It will be moved to Trash. Items in Trash will be automatically deleted after 30 days.';
    const isConfirmed = await confirm(msg);
    if (isConfirmed) {
      void useNotesStore.getState().trashActiveNote();
    }
  }, [activeNote?.id, confirm]);

  return {
    isAutoTagging,
    handleAiAutoTag,
    handleCreateBackup,
    handleExportMarkdown: () => exportNoteAs('markdown'),
    handleExportPlainText: () => exportNoteAs('plaintext'),
    handleDeleteNote,
  };
}
