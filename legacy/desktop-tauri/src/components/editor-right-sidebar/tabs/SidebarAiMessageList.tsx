import type React from 'react';
import { IconClipboard, IconX, IconRefresh, IconWorld, IconLink, IconWand } from '@tabler/icons-react';
import { toast } from 'sonner';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import ollamaIconSrc from '@/ollama-color.svg';
import type { OllamaModel } from '@/services/ollamaService';
import {
  QUICK_ACTIONS,
  TRANSLATION_LANGS,
  type AiMessage,
  type AiMode,
  type QuickActionId,
} from './useSidebarAiChat';

export function SidebarAiQuickActionsPanel({
  isStreaming,
  selectedModel,
  showLangPicker,
  onToggleLangPicker,
  targetLang,
  onSelectLangAndTranslate,
  onRunQuickAction,
  suggestedBacklinks,
  onInsertBacklink,
  onClearBacklinks,
  onRemoveBacklink,
}: {
  isStreaming: boolean;
  selectedModel: string;
  showLangPicker: boolean;
  onToggleLangPicker: () => void;
  targetLang: string;
  onSelectLangAndTranslate: (lang: string) => void;
  onRunQuickAction: (id: QuickActionId) => void;
  suggestedBacklinks: string[];
  onInsertBacklink: (title: string) => void;
  onClearBacklinks: () => void;
  onRemoveBacklink: (title: string) => void;
}) {
  return (
    <Box className="space-y-3">
      <Text as="h3" className="text-xs font-semibold text-foreground/90 mt-2">
        Quick actions
      </Text>
      <Box className="grid grid-cols-3 gap-2">
        {QUICK_ACTIONS.map((action) => (
          <Button
            variant="ghost"
            key={action.id}
            onClick={() => {
              if (action.id === 'translate') onToggleLangPicker();
              else onRunQuickAction(action.id);
            }}
            disabled={isStreaming || !selectedModel}
            className="flex flex-col items-center justify-center gap-1 p-2 h-auto whitespace-normal text-center rounded-lg border border-border bg-background hover:bg-muted transition-colors disabled:opacity-40 active:scale-95"
          >
            <span className="text-base">{action.emoji}</span>
            <span className="text-muted-foreground text-[10px] leading-tight font-medium">{action.label}</span>
          </Button>
        ))}
      </Box>

      {showLangPicker && (
        <Box className="mt-2">
          <Flex align="center" className="gap-2">
            <IconWorld strokeWidth={1.5} className="w-4 h-4 -primary shrink-0" />
            <Select value={targetLang} onValueChange={onSelectLangAndTranslate}>
              <SelectTrigger className="h-7 text-xs flex-1">
                <SelectValue placeholder="Select language..." />
              </SelectTrigger>
              <SelectContent>
                {TRANSLATION_LANGS.map((lang) => (
                  <SelectItem key={lang} value={lang} className="text-xs">
                    {lang}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Flex>
        </Box>
      )}

      {suggestedBacklinks.length > 0 && (
        <Box className="mt-2 rounded-lg border border-border bg-background/50 p-2">
          <Flex align="center" justify="between" className="mb-1.5">
            <Flex align="center" className="gap-1">
              <IconLink strokeWidth={1.5} className="w-3 h-3" />
              <Text size="xs" className="font-medium text-foreground">
                Suggested Links
              </Text>
            </Flex>
            <Flex className="gap-1">
              <Button
                size="sm"
                variant="outline"
                className="h-5 px-1.5 text-xs"
                onClick={() => {
                  suggestedBacklinks.forEach((t) => onInsertBacklink(t));
                  onClearBacklinks();
                }}
              >
                Insert All
              </Button>
              <Button size="sm" variant="ghost" className="h-5 w-5 p-0" onClick={onClearBacklinks}>
                <IconX className="h-3 w-3" />
              </Button>
            </Flex>
          </Flex>
          <Flex className="flex-wrap gap-1">
            {suggestedBacklinks.map((title) => (
              <Button
                key={title}
                size="sm"
                variant="outline"
                className="h-6 px-2 text-xs rounded-full"
                onClick={() => {
                  onInsertBacklink(title);
                  onRemoveBacklink(title);
                }}
              >
                [[{title}]]
              </Button>
            ))}
          </Flex>
        </Box>
      )}
    </Box>
  );
}

export function SidebarAiMessageList({
  chatScrollRef,
  messages,
  isOnline,
  aiMode,
  isStreaming,
  onApplyToNote,
}: {
  chatScrollRef: React.RefObject<HTMLDivElement | null>;
  messages: AiMessage[];
  isOnline: boolean;
  aiMode: AiMode;
  isStreaming: boolean;
  onApplyToNote: (content: string) => void;
}) {
  const emptyPrompt = !isOnline
    ? 'Start Ollama to use AI'
    : aiMode === 'rag'
      ? 'Ask anything about your notes...'
      : 'Ask AI about your note...';

  const copyMessage = (content: string) => {
    void navigator.clipboard.writeText(content);
    toast.success('Copied');
  };

  return (
    <Box className="flex-1 overflow-y-auto space-y-2 min-h-0" ref={chatScrollRef}>
      {messages.length === 0 ? (
        <Text className="text-xs text-muted-foreground opacity-60 text-center pt-4">{emptyPrompt}</Text>
      ) : (
        messages.map((msg, idx) => {
          const isStreamingTail = isStreaming && idx === messages.length - 1;
          return (
            <Box
              key={msg.id}
              className={`group relative p-2 rounded-lg text-xs leading-relaxed whitespace-pre-wrap ${
                msg.role === 'user'
                  ? 'bg-background border border-border text-foreground'
                  : 'bg-muted/50 border border-border text-foreground'
              }`}
            >
              {msg.content || (isStreamingTail ? '▋' : '')}

              {msg.role === 'ai' && msg.content && (
                <Flex className="absolute top-1 right-1 gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                  <Button
                    variant="ghost"
                    onClick={() => copyMessage(msg.content)}
                    className="text-muted-foreground hover:text-foreground active:scale-95"
                    title="Copy"
                  >
                    <IconClipboard className="h-3 w-3" />
                  </Button>
                  {msg.isApplyable && (
                    <Button
                      variant="ghost"
                      onClick={() => onApplyToNote(msg.content)}
                      className="text-foreground-primary hover:text-foreground-primary/80 active:scale-95"
                      title="Apply to note"
                    >
                      <IconWand className="h-3 w-3" />
                    </Button>
                  )}
                </Flex>
              )}
            </Box>
          );
        })
      )}
    </Box>
  );
}

export function SidebarAiOllamaPopover({
  isOnline,
  isChecking,
  models,
  selectedModel,
  onSelectModel,
  onCheckConnection,
}: {
  isOnline: boolean;
  isChecking: boolean;
  models: OllamaModel[];
  selectedModel: string;
  onSelectModel: (model: string) => void;
  onCheckConnection: () => void;
}) {
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          variant="ghost"
          size="icon"
          className={`h-8 w-8 transition-all hover:bg-accent hover:text-accent-foreground active:scale-95 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground ${
            isOnline ? '' : 'opacity-50 grayscale'
          }`}
          title={isOnline ? 'Ollama Connected' : 'Ollama Disconnected'}
        >
          <img src={ollamaIconSrc} alt="Ollama" className="w-5 h-5 object-contain" />
        </Button>
      </PopoverTrigger>
      <PopoverContent align="start" side="top" sideOffset={8} className="w-56 p-3 shadow-lg">
        <Flex direction="col" className="gap-3">
          <Flex align="center" justify="between" className="w-full">
            <Flex align="center" className="gap-2">
              <Text className="text-xs font-medium text-left">
                {isOnline ? 'Ollama Connected' : 'Ollama Offline'}
              </Text>
              <Box className={`h-2 w-2 rounded-full shrink-0 ${isOnline ? 'bg-success-primary' : 'bg-destructive/10'}`} />
            </Flex>
            <Button
              variant="ghost"
              size="icon"
              onClick={onCheckConnection}
              disabled={isChecking}
              className="h-6 w-6"
              title="Check connection"
            >
              <IconRefresh className={`h-3 w-3 ${isChecking ? 'animate-spin' : ''}`} />
            </Button>
          </Flex>

          {!isOnline ? (
            <Button onClick={onCheckConnection} disabled={isChecking} size="sm" className="w-full text-xs h-7">
              {isChecking ? 'Checking...' : 'Check Connection'}
            </Button>
          ) : models.length > 0 ? (
            <Box className="space-y-1.5">
              <Text size="xs" className="text-muted-foreground font-medium px-0.5 text-left">
                Select Model
              </Text>
              <Select value={selectedModel} onValueChange={onSelectModel}>
                <SelectTrigger className="h-7 text-xs w-full">
                  <SelectValue placeholder="Select model..." />
                </SelectTrigger>
                <SelectContent>
                  {models.map((m) => (
                    <SelectItem key={m.name} value={m.name} className="text-xs">
                      {m.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </Box>
          ) : (
            <Text size="xs" className="text-muted-foreground text-left">
              No models found
            </Text>
          )}
        </Flex>
      </PopoverContent>
    </Popover>
  );
}
