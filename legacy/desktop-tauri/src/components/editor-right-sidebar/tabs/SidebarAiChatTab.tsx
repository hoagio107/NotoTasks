import { IconX, IconSend, IconBook, IconBolt } from '@tabler/icons-react';
import type React from 'react';
import { useCallback } from 'react';
import { toast } from 'sonner';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  SidebarAiMessageList,
  SidebarAiOllamaPopover,
  SidebarAiQuickActionsPanel,
} from './SidebarAiMessageList';
import { useSidebarAiChat, type AiMode } from './useSidebarAiChat';

const AI_MODES: { id: AiMode; icon: React.ReactNode; label: string; title: string }[] = [
  {
    id: 'note',
    icon: <IconBolt strokeWidth={1.5} className="w-4 h-4" />,
    label: 'Note',
    title: 'Ask about this note',
  },
  {
    id: 'rag',
    icon: <IconBook strokeWidth={1.5} className="w-4 h-4" />,
    label: 'Knowledge Base',
    title: 'RAG — Ask entire base',
  },
];

export function SidebarAiChatTab() {
  const {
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
    stopStreaming,
    clearChat,
  } = useSidebarAiChat();

  const applyToNote = useCallback((content: string) => {
    window.dispatchEvent(new CustomEvent('noto:apply-ai-content', { detail: { markdown: content } }));
    toast.success('Applied AI content to note ✓');
  }, []);

  const insertBacklink = useCallback((title: string) => {
    window.dispatchEvent(new CustomEvent('noto:apply-ai-content', { detail: { markdown: `\n\n[[${title}]]` } }));
    toast.success(`Inserted [[${title}]]`);
  }, []);

  const inputPlaceholder = !isOnline
    ? 'Ollama is not connected'
    : aiMode === 'rag'
      ? 'Ask about knowledge base... (Enter)'
      : 'Type a question... (Enter to send)';

  return (
    <Flex direction="col" className="h-full gap-3">
      {isOnline && (
        <>
          <Tabs value={aiMode} onValueChange={(v) => setAiMode(v as AiMode)} className="w-full">
            <TabsList className="w-full h-9 bg-black/5 dark:bg-white/10 grid grid-cols-2 p-1 rounded-lg">
              {AI_MODES.map((mode) => (
                <TabsTrigger
                  key={mode.id}
                  value={mode.id}
                  className="rounded-md text-xs gap-1 data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all"
                  title={mode.title}
                >
                  {mode.icon}
                  <span>{mode.label}</span>
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>

          {aiMode === 'note' ? (
            <SidebarAiQuickActionsPanel
              isStreaming={isStreaming}
              selectedModel={selectedModel}
              showLangPicker={showLangPicker}
              onToggleLangPicker={() => setShowLangPicker((s) => !s)}
              targetLang={targetLang}
              onSelectLangAndTranslate={(lang) => {
                setTargetLang(lang);
                setShowLangPicker(false);
                void runQuickAction('translate');
              }}
              onRunQuickAction={(id) => void runQuickAction(id)}
              suggestedBacklinks={suggestedBacklinks}
              onInsertBacklink={insertBacklink}
              onClearBacklinks={() => setSuggestedBacklinks([])}
              onRemoveBacklink={(title) => setSuggestedBacklinks((prev) => prev.filter((t) => t !== title))}
            />
          ) : (
            <Box className="rounded-lg border border-border bg-background/5 px-3 py-2 space-y-4">
              <Text
                as="h3"
                className="flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-semibold text-foreground/90 mb-1 gap-2"
              >
                <IconBook strokeWidth={1.5} className="w-4 h-4 -primary shrink-0" />
                RAG Search
              </Text>
              <Text size="xs" className="text-muted-foreground leading-relaxed">
                {isLoadingRag
                  ? 'Loading knowledge base...'
                  : 'Ask AI about entire knowledge base — AI will analyze all notes to answer.'}
              </Text>
            </Box>
          )}
        </>
      )}

      <SidebarAiMessageList
        chatScrollRef={chatScrollRef}
        messages={messages}
        isOnline={isOnline}
        aiMode={aiMode}
        isStreaming={isStreaming}
        onApplyToNote={applyToNote}
      />

      <Flex direction="col" className="gap-2 shrink-0">
        <Flex justify="start" className="w-full">
          <SidebarAiOllamaPopover
            isOnline={isOnline}
            isChecking={isChecking}
            models={models}
            selectedModel={selectedModel}
            onSelectModel={setSelectedModel}
            onCheckConnection={() => void checkConnection()}
          />
        </Flex>

        <Textarea
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey) {
              e.preventDefault();
              void sendMessage();
            }
          }}
          placeholder={inputPlaceholder}
          disabled={!isOnline || !selectedModel}
          className="text-xs resize-none min-h-16 max-h-32 bg-background"
          rows={2}
        />
        <Flex className="gap-2">
          {isStreaming ? (
            <Button onClick={stopStreaming} variant="destructive" size="sm" className="flex-1 h-7 text-xs">
              <IconX className="h-4 w-4 mr-1" /> Stop
            </Button>
          ) : (
            <Button
              onClick={() => void sendMessage()}
              disabled={!isOnline || !selectedModel || !input.trim()}
              size="sm"
              className="flex-1 h-7 text-xs"
            >
              <IconSend className="h-4 w-4 mr-1" /> Send
            </Button>
          )}
          {messages.length > 0 && (
            <Button onClick={clearChat} variant="outline" size="sm" className="h-7 text-xs px-2">
              <IconX className="h-4 w-4" />
            </Button>
          )}
        </Flex>
      </Flex>
    </Flex>
  );
}
