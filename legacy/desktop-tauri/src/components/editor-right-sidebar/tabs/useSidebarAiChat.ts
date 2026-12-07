import { useState, useRef, useEffect, useCallback } from 'react';
import { generateId } from '@notoplus/core';
import { toast } from 'sonner';
import { ollamaService, type OllamaModel } from '@/services/ollamaService';
import { useNotesStore } from '@/stores/useNotesStore';
import { searchIndexService } from '@/services/searchIndexService';
import type { NoteMetadata } from '@/api/db';

export interface AiMessage {
  id: string;
  role: 'user' | 'ai';
  content: string;
  isApplyable?: boolean;
}

export type AiMode = 'note' | 'rag';

export const TRANSLATION_LANGS = ['English', 'Japanese', 'Chinese', 'Korean', 'French', 'German', 'Spanish'];

export const QUICK_ACTIONS = [
  { id: 'summarize' as const, emoji: '📝', label: 'Summarize', isApplyable: true },
  { id: 'fix_grammar' as const, emoji: '✨', label: 'Fix Grammar', isApplyable: true },
  { id: 'format' as const, emoji: '🎨', label: 'Format', isApplyable: true },
  { id: 'translate' as const, emoji: '🌐', label: 'Translate', isApplyable: true },
  { id: 'continue_writing' as const, emoji: '✍️', label: 'Continue Writing', isApplyable: true },
  { id: 'explain' as const, emoji: '🧠', label: 'Explain', isApplyable: false },
  { id: 'expand_topic' as const, emoji: '🌿', label: 'Expand Topic', isApplyable: false },
  { id: 'auto_tag' as const, emoji: '🏷️', label: 'Auto-tag', isApplyable: false },
  { id: 'auto_backlinks' as const, emoji: '🔗', label: 'Suggest Backlinks', isApplyable: false },
];

export type QuickActionId = (typeof QUICK_ACTIONS)[number]['id'];

function handleAutoTagResult(
  result: string,
  currentActiveNote: NoteMetadata | null | undefined,
  updateNoteTags: (id: string, tags: string[]) => Promise<void> | void,
): void {
  try {
    const tags = JSON.parse(result) as string[];
    if (currentActiveNote) {
      const current = currentActiveNote.tags ?? [];
      void updateNoteTags(currentActiveNote.id, [...new Set([...current, ...tags])]);
      toast.success(`Added ${tags.length} tags from AI`);
    }
  } catch (err) {
    console.warn('[SidebarAiChatTab] Auto-tag response is plain text rather than JSON:', err);
  }
}

function handleAutoBacklinksResult(
  result: string,
  setSuggestedBacklinks: (links: string[]) => void,
): void {
  try {
    const suggested = JSON.parse(result) as string[];
    if (suggested.length > 0) {
      setSuggestedBacklinks(suggested);
      toast.success(`AI found ${suggested.length} related notes. Click to insert links.`);
    } else {
      toast.info('No related notes found.');
    }
  } catch (err) {
    console.warn('[SidebarAiChatTab] Auto-backlinks response is plain text rather than JSON:', err);
  }
}

function collectRagSnippets(query: string, setIsLoadingRag: (val: boolean) => void) {
  setIsLoadingRag(true);
  try {
    return searchIndexService
      .search(query, 10)
      .map((result) => ({
        title: result.item.title || 'Untitled',
        text: result.item.plainText || '',
      }))
      .filter((snippet) => snippet.text.trim().length > 0);
  } finally {
    setIsLoadingRag(false);
  }
}

export function useSidebarAiChat() {
  const [isOnline, setIsOnline] = useState(false);
  const [isChecking, setIsChecking] = useState(false);
  const [models, setModels] = useState<OllamaModel[]>([]);
  const [selectedModel, setSelectedModel] = useState<string>('');
  const [messages, setMessages] = useState<AiMessage[]>([]);
  const [input, setInput] = useState('');
  const [isStreaming, setIsStreaming] = useState(false);
  const [aiMode, setAiMode] = useState<AiMode>('note');
  const [targetLang, setTargetLang] = useState(TRANSLATION_LANGS[0]);
  const [showLangPicker, setShowLangPicker] = useState(false);
  const [suggestedBacklinks, setSuggestedBacklinks] = useState<string[]>([]);
  const [isLoadingRag, setIsLoadingRag] = useState(false);

  const chatScrollRef = useRef<HTMLDivElement>(null);
  const abortRef = useRef<AbortController | null>(null);
  const hasRunRef = useRef(false);

  const index = useNotesStore((s) => s.index);
  const activeNote = useNotesStore((s) => s.activeNote);
  const updateNoteTags = useNotesStore((s) => s.updateNoteTags);

  useEffect(() => {
    if (chatScrollRef.current) {
      chatScrollRef.current.scrollTop = chatScrollRef.current.scrollHeight;
    }
  }, [messages]);

  const checkConnection = useCallback(async () => {
    setIsChecking(true);
    try {
      const hasConnection = await ollamaService.checkConnection();
      setIsOnline(hasConnection);
      if (!hasConnection) {
        toast.error('Cannot connect to Ollama. Run: ollama serve');
        return;
      }
      const modelList = await ollamaService.listModels();
      setModels(modelList);
      if (modelList.length > 0 && !selectedModel) {
        setSelectedModel(modelList[0].name);
      }
      toast.success(`Ollama is running — ${modelList.length} models`);
    } catch (err) {
      console.warn('[SidebarAiChatTab] Ollama connection check failed:', err);
      setIsOnline(false);
      toast.error('Ollama connection error');
    } finally {
      setIsChecking(false);
    }
  }, [selectedModel]);

  useEffect(() => {
    if (!hasRunRef.current) {
      hasRunRef.current = true;
      void checkConnection();
    }
  }, [checkConnection]);

  const getNoteText = useCallback((): string => {
    const currentContent = useNotesStore.getState().activeNoteContent;
    if (!currentContent || !Array.isArray(currentContent)) return '';
    return ollamaService.extractPlainText(currentContent as unknown[]);
  }, []);

  const appendAiChunk = useCallback((chunk: string) => {
    setMessages((prev) => {
      const last = prev[prev.length - 1];
      if (last?.role === 'ai') {
        return [...prev.slice(0, -1), { ...last, content: last.content + chunk }];
      }
      return [...prev, { id: generateId(), role: 'ai', content: chunk }];
    });
  }, []);

  const sendMessage = useCallback(async () => {
    const text = input.trim();
    if (!text || !selectedModel || isStreaming) return;

    setMessages((prev) => [
      ...prev,
      { id: generateId(), role: 'user', content: text },
      { id: generateId(), role: 'ai', content: '' },
    ]);
    setInput('');
    setIsStreaming(true);
    abortRef.current = new AbortController();

    try {
      if (aiMode === 'rag') {
        const noteSnippets = collectRagSnippets(text, setIsLoadingRag);
        if (noteSnippets.length === 0) {
          toast.warning('No notes found in knowledge base!');
          setMessages((prev) => prev.slice(0, -1));
          return;
        }
        await ollamaService.ragSearch(selectedModel, text, noteSnippets, appendAiChunk, abortRef.current.signal);
        return;
      }

      const noteText = getNoteText();
      const systemContent = noteText
        ? `This is the current note content:\n\n${noteText}\n\nPlease answer the user's question based on this content.`
        : 'You are a smart AI assistant helping with note-taking. Please answer in English.';

      await ollamaService.chat(
        selectedModel,
        [
          { role: 'system', content: systemContent },
          { role: 'user', content: text },
        ],
        appendAiChunk,
        abortRef.current.signal,
      );
    } catch (err: unknown) {
      if ((err as Error).name !== 'AbortError') {
        toast.error('AI Error: ' + (err as Error).message);
        setMessages((prev) => prev.slice(0, -1));
      }
    } finally {
      setIsStreaming(false);
      abortRef.current = null;
    }
  }, [input, selectedModel, isStreaming, getNoteText, appendAiChunk, aiMode]);

  const runQuickAction = useCallback(
    async (actionId: QuickActionId) => {
      if (!selectedModel || isStreaming) return;
      const noteText = getNoteText();
      if (!noteText) {
        toast.warning('Note is empty!');
        return;
      }
      const action = QUICK_ACTIONS.find((a) => a.id === actionId);
      if (!action) return;

      setMessages((prev) => [
        ...prev,
        { id: generateId(), role: 'user', content: `[${action.emoji} ${action.label}]` },
        { id: generateId(), role: 'ai', content: '', isApplyable: action.isApplyable },
      ]);
      setIsStreaming(true);
      abortRef.current = new AbortController();

      try {
        const currentActiveNote = activeNote();
        const opts =
          actionId === 'translate'
            ? { targetLang }
            : actionId === 'auto_backlinks'
              ? {
                  noteTitles: (index?.notes ?? [])
                    .filter((n) => !n.isTrashed && n.id !== currentActiveNote?.id)
                    .map((n) => n.title || 'Untitled'),
                }
              : undefined;

        const result = await ollamaService.quickAction(
          selectedModel,
          actionId,
          noteText,
          appendAiChunk,
          abortRef.current.signal,
          opts,
        );

        if (actionId === 'auto_tag') {
          handleAutoTagResult(result, currentActiveNote, updateNoteTags);
        } else if (actionId === 'auto_backlinks') {
          handleAutoBacklinksResult(result, setSuggestedBacklinks);
        }
      } catch (err: unknown) {
        if ((err as Error).name !== 'AbortError') {
          toast.error('Error: ' + (err as Error).message);
        }
      } finally {
        setIsStreaming(false);
        abortRef.current = null;
      }
    },
    [selectedModel, isStreaming, getNoteText, appendAiChunk, targetLang, index, activeNote, updateNoteTags],
  );

  return {
    isOnline,
    isChecking,
    models,
    selectedModel,
    setSelectedModel,
    messages,
    input,
    setInput,
    isStreaming,
    aiMode,
    setAiMode,
    targetLang,
    setTargetLang,
    showLangPicker,
    setShowLangPicker,
    suggestedBacklinks,
    setSuggestedBacklinks,
    isLoadingRag,
    chatScrollRef,
    checkConnection,
    sendMessage,
    runQuickAction,
    stopStreaming: () => abortRef.current?.abort(),
    clearChat: () => {
      setMessages([]);
      setSuggestedBacklinks([]);
    },
  };
}
