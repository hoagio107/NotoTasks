import { useCallback, useEffect, useRef, useState } from 'react';
import mermaid from 'mermaid';
import { MERMAID_RENDER_DELAY_MS } from '@/constants/timeout';

let lastMermaidTheme: 'dark' | 'default' | null = null;

function initMermaid(isDark: boolean): void {
  const targetTheme = isDark ? 'dark' : 'default';
  if (lastMermaidTheme === targetTheme) return;
  mermaid.initialize({
    startOnLoad: false,
    theme: targetTheme,
    securityLevel: 'strict',
    fontFamily: 'inherit',
  });
  lastMermaidTheme = targetTheme;
}

let diagramCounter = 0;

export default function MermaidPreviewRenderer({
  code,
  isDark,
}: {
  code: string;
  isDark: boolean;
}) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [error, setError] = useState<string | null>(null);
  const [svg, setSvg] = useState<string>('');

  const renderDiagram = useCallback(async () => {
    if (!code.trim()) {
      setSvg('');
      setError(null);
      return;
    }

    initMermaid(isDark);

    try {
      const id = `mermaid-${++diagramCounter}`;
      const { svg: rendered } = await mermaid.render(id, code.trim());
      setSvg(rendered);
      setError(null);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Syntax error');
      setSvg('');
    }
  }, [code, isDark]);

  useEffect(() => {
    const timer = setTimeout(() => {
      void renderDiagram();
    }, MERMAID_RENDER_DELAY_MS);
    return () => clearTimeout(timer);
  }, [renderDiagram]);

  useEffect(() => {
    if (containerRef.current && svg) {
      containerRef.current.innerHTML = svg;
    }
  }, [svg]);

  if (error) {
    return (
      <div className="flex-1 flex items-start p-4 overflow-auto">
        <div className="w-full p-3 rounded-lg bg-destructive/10 border border-destructive/30 text-destructive text-xs font-mono whitespace-pre-wrap">
          {error}
        </div>
      </div>
    );
  }

  if (!svg) {
    return (
      <div className="flex-1 flex items-center justify-center text-muted-foreground text-sm">
        <span className="animate-pulse">Rendering…</span>
      </div>
    );
  }

  return (
    <div className="flex-1 flex items-start justify-center p-4 bg-transparent overflow-auto">
      <div ref={containerRef} className="mermaid-wrapper max-w-full" />
    </div>
  );
}
