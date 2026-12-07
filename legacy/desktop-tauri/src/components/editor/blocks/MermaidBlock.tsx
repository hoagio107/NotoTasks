import React, { Suspense, useEffect, useRef, useState } from 'react';
import { createReactBlockSpec } from '@blocknote/react';
import { defaultProps } from '@blocknote/core';
import { useNotesStore } from '@/stores/useNotesStore';
import { MERMAID_TEMPLATES } from './mermaidTemplates';

const LazyMermaidPreview = React.lazy(() => import('./MermaidPreviewRenderer'));

function MermaidFallback() {
  return (
    <div className="flex-1 flex items-center justify-center text-muted-foreground text-sm p-4">
      Loading diagram…
    </div>
  );
}

interface MermaidBlockComponentProps {
  block: {
    id: string;
    props: {
      code: string;
    };
  };
  editor: {
    isEditable: boolean;
    updateBlock: (...args: never[]) => unknown;
  };
}

function MermaidBlockComponent({ block, editor }: MermaidBlockComponentProps) {
  const [isEditing, setIsEditing] = useState(false);
  const [localCode, setLocalCode] = useState(block.props.code);
  const isDarkMode = useNotesStore((s) => s.isDarkMode);
  const textareaRef = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    setLocalCode(block.props.code);
  }, [block.props.code]);

  useEffect(() => {
    if (isEditing) textareaRef.current?.focus();
  }, [isEditing]);

  const handleSave = () => {
    const updater = editor as unknown as {
      updateBlock: (target: unknown, update: unknown) => void;
    };
    updater.updateBlock(block, {
      type: 'mermaid',
      props: { code: localCode },
    });
    setIsEditing(false);
  };

  const handleCancel = () => {
    setLocalCode(block.props.code);
    setIsEditing(false);
  };

  return (
    <div
      className="relative group w-full my-2 rounded-xl border border-border bg-card overflow-hidden transition-all"
      contentEditable={false}
    >
      {isEditing ? (
        <div className="flex flex-col">
          <div className="flex items-center gap-1 px-3 pt-3 pb-2 border-b border-border overflow-x-auto scrollbar-hide">
            <span className="text-xs text-muted-foreground font-medium shrink-0 mr-1">
              Template:
            </span>
            {MERMAID_TEMPLATES.map((t) => (
              <button
                key={t.label}
                type="button"
                onClick={() => {
                  setLocalCode(t.code);
                  setIsEditing(true);
                }}
                className="shrink-0 flex items-center gap-1 px-2 py-1 rounded-md text-xs border border-border bg-background hover:bg-muted hover:text-foreground text-muted-foreground transition-colors whitespace-nowrap active:scale-95"
              >
                <span>{t.icon}</span>
                <span>{t.label}</span>
              </button>
            ))}
          </div>

          <div className="flex" style={{ minHeight: '340px' }}>
            <div style={{ width: '45%' }} className="flex flex-col border-r border-border">
              <div className="px-3 py-1.5 border-b border-border bg-muted/30 flex items-center justify-between">
                <span className="text-xs font-mono font-semibold text-muted-foreground">
                  Mermaid
                </span>
                <div className="flex gap-1">
                  <div className="w-2.5 h-2.5 rounded-full bg-red-400/70" />
                  <div className="w-2.5 h-2.5 rounded-full bg-yellow-400/70" />
                  <div className="w-2.5 h-2.5 rounded-full bg-green-400/70" />
                </div>
              </div>
              <textarea
                ref={textareaRef}
                value={localCode}
                onChange={(e) => setLocalCode(e.target.value)}
                className="flex-1 w-full p-3 font-mono text-xs bg-background/50 text-foreground resize-none outline-none leading-relaxed"
                spellCheck={false}
                placeholder="Enter Mermaid diagram code..."
              />
            </div>

            <div className="flex-1 flex flex-col bg-muted/20">
              <div className="px-3 py-1.5 border-b border-border bg-muted/30 flex items-center">
                <span className="text-xs font-semibold text-muted-foreground">Preview</span>
              </div>
              <Suspense fallback={<MermaidFallback />}>
                <LazyMermaidPreview code={localCode} isDark={isDarkMode} />
              </Suspense>
            </div>
          </div>

          <div className="flex gap-2 justify-end px-3 py-2 border-t border-border bg-muted/20">
            <button
              type="button"
              onClick={handleCancel}
              className="px-4 py-1.5 text-sm rounded-lg border border-border bg-background hover:bg-muted text-foreground transition-colors active:scale-95"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={handleSave}
              className="px-4 py-1.5 text-sm rounded-lg bg-primary text-primary-foreground hover:bg-primary/90 font-medium transition-colors active:scale-95"
            >
              Save
            </button>
          </div>
        </div>
      ) : (
        <div
          className="w-full cursor-pointer"
          onDoubleClick={() => {
            if (editor.isEditable) setIsEditing(true);
          }}
        >
          <div className="min-h-48 flex items-center justify-center p-4">
            <Suspense fallback={<MermaidFallback />}>
              <LazyMermaidPreview code={block.props.code} isDark={isDarkMode} />
            </Suspense>
          </div>

          {editor.isEditable && (
            <div className="absolute top-2 right-2 opacity-0 group-hover:opacity-100 transition-opacity flex items-center gap-1.5">
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  setIsEditing(true);
                }}
                className="flex items-center gap-1.5 bg-background/90 backdrop-blur border border-border rounded-md px-2.5 py-1 text-xs shadow-sm hover:bg-muted font-medium text-foreground active:scale-95"
              >
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" />
                  <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z" />
                </svg>
                Edit
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

export const MermaidBlock = createReactBlockSpec(
  {
    type: 'mermaid',
    propSchema: {
      textAlignment: defaultProps.textAlignment,
      textColor: defaultProps.textColor,
      backgroundColor: defaultProps.backgroundColor,
      code: { default: MERMAID_TEMPLATES[0].code },
    },
    content: 'none',
  },
  {
    render: (props) => <MermaidBlockComponent block={props.block} editor={props.editor} />,
  },
);
