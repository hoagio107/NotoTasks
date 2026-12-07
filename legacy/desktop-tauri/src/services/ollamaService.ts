/**
 * ollamaService.ts
 * Handles all communication with the local Ollama server (http://localhost:11434)
 */

const OLLAMA_BASE = 'http://localhost:11434';

export interface OllamaModel {
  name: string;
  size: number;
  modified_at: string;
}

export interface ChatMessage {
  role: 'system' | 'user' | 'assistant';
  content: string;
}

function parseStreamChunkLines(chunk: string, onChunk?: (delta: string) => void): string {
  let chunkDelta = '';
  for (const line of chunk.split('\n')) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    try {
      const json = JSON.parse(trimmed) as { message?: { content?: string } };
      const delta = json.message?.content ?? '';
      if (delta) {
        chunkDelta += delta;
        onChunk?.(delta);
      }
    } catch (err) {
      console.warn('[ollamaService] Malformed NDJSON line skipped:', err);
    }
  }
  return chunkDelta;
}

export const ollamaService = {
  /** Returns true if Ollama is reachable */
  async checkConnection(): Promise<boolean> {
    try {
      const res = await fetch(`${OLLAMA_BASE}/api/tags`, { signal: AbortSignal.timeout(3000) });
      return res.ok;
    } catch {
      return false;
    }
  },

  /** Returns list of locally installed model names */
  async listModels(): Promise<OllamaModel[]> {
    try {
      const res = await fetch(`${OLLAMA_BASE}/api/tags`);
      if (!res.ok) return [];
      const data = await res.json();
      return (data.models as OllamaModel[]) ?? [];
    } catch {
      return [];
    }
  },

  /**
   * Stream a chat completion. Calls `onChunk` with each text delta.
   * Returns the full response text.
   */
  async chat(
    model: string,
    messages: ChatMessage[],
    onChunk?: (delta: string) => void,
    signal?: AbortSignal,
  ): Promise<string> {
    const res = await fetch(`${OLLAMA_BASE}/api/chat`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ model, messages, stream: true }),
      signal,
    });

    if (!res.ok) {
      const err = await res.text();
      throw new Error(`Ollama error ${res.status}: ${err}`);
    }

    const reader = res.body?.getReader();
    if (!reader) throw new Error('No response body');

    const decoder = new TextDecoder();
    let fullText = '';

    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      const chunk = decoder.decode(value, { stream: true });
      fullText += parseStreamChunkLines(chunk, onChunk);
    }

    return fullText;
  },

  /**
   * Run a quick action on the given note content.
   * Returns the AI's response as plain text.
   */
  async quickAction(
    model: string,
    action: 'summarize' | 'fix_grammar' | 'translate' | 'explain' | 'auto_tag' | 'format' | 'auto_backlinks' | 'continue_writing' | 'expand_topic',
    noteText: string,
    onChunk?: (delta: string) => void,
    signal?: AbortSignal,
    /** Extra options e.g. { targetLang: 'English' } */
    opts?: { targetLang?: string; noteTitles?: string[] }
  ): Promise<string> {
    const systemPrompts: Record<typeof action, string> = {
      summarize:
        'You are a smart note-taking assistant. Summarize the following content into concise bullet points in English. Only return the summary, do not add introductory text.',
      fix_grammar:
        'You are a professional editor. Fix grammar, spelling errors, and improve the phrasing of the following paragraph. Only return the corrected text, do not explain.',
      translate:
        `Translate the following paragraph to ${opts?.targetLang ?? 'English'}. Only return the translation, do not add explanations.`,
      explain:
        'Explain the concepts in the following paragraph clearly and simply in English.',
      auto_tag:
        'Based on the following note content, suggest 3-7 suitable keywords/tags. Return as a JSON array of strings, for example: ["tag1", "tag2", "tag3"]. Do not return any other text.',
      format:
        'Reformat the following paragraph to be beautiful and structurally clear. Use markdown (headings, lists, bold) where appropriate. Only return the formatted text.',
      auto_backlinks:
        `Below is the content of a note and a list of other note titles in the knowledge base. Analyze and return a JSON array containing the note titles that are relevant to this content. Only return a JSON array, do not add anything else.\n\nList of titles:\n${(opts?.noteTitles ?? []).map((t, i) => `${i + 1}. ${t}`).join('\n')}`,
      continue_writing:
        'You are a writing assistant. Continue writing the following text naturally, maintaining the same style, tone, and language. Only return the continuation text, do not repeat what was already written.',
      expand_topic:
        'You are a knowledge base assistant. Based on the following note, suggest 5 specific subtopics or angles that would make this note more comprehensive. Format as a numbered markdown list. Be specific and actionable.',
    };

    return ollamaService.chat(
      model,
      [
        { role: 'system', content: systemPrompts[action] },
        { role: 'user', content: noteText },
      ],
      onChunk,
      signal
    );
  },

  /** Extract plain text from BlockNote JSON blocks */
  extractPlainText(blocks: unknown[]): string {
    const lines: string[] = [];

    const traverse = (node: unknown): void => {
      if (!node || typeof node !== 'object') return;
      const obj = node as Record<string, unknown>;

      if (obj.type === 'text' && typeof obj.text === 'string') {
        lines.push(obj.text);
        return;
      }

      if (Array.isArray(obj.content)) {
        for (const child of obj.content as unknown[]) traverse(child);
        lines.push('\n');
      }

      if (Array.isArray(obj.children)) {
        for (const child of obj.children as unknown[]) traverse(child);
      }
    };

    for (const block of blocks) traverse(block);
    return lines.join('').trim();
  },

  /**
   * RAG-style QA: build a context from multiple notes and answer a question.
   * `notes` is an array of { title, text } snippets.
   * The context is truncated to stay within a reasonable token budget.
   */
  async ragSearch(
    model: string,
    question: string,
    notes: { title: string; text: string }[],
    onChunk?: (delta: string) => void,
    signal?: AbortSignal
  ): Promise<string> {
    const MAX_CONTEXT_CHARS = 8000;
    let context = '';
    for (const n of notes) {
      const snippet = `## ${n.title}\n${n.text.slice(0, 800)}\n\n`;
      if (context.length + snippet.length > MAX_CONTEXT_CHARS) break;
      context += snippet;
    }

    const systemContent = `You are a knowledge base lookup assistant. Below is the content from the user's notes:\n\n${context}\n\nPlease answer the user's question based on the content above. If no relevant information is found, state it clearly.`;

    return ollamaService.chat(
      model,
      [
        { role: 'system', content: systemContent },
        { role: 'user', content: question },
      ],
      onChunk,
      signal
    );
  },
};
