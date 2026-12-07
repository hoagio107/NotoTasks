import { useCallback, useEffect, useRef, useState } from 'react';
import { Tldraw } from 'tldraw';

const HEIGHT_OPTIONS = [
  { label: '280px', value: '280' },
  { label: '420px', value: '420' },
  { label: '600px', value: '600' },
  { label: '800px', value: '800' },
];

const SNAPSHOT_DEBOUNCE_MS = 800;

interface TldrawEditorLike {
  store: {
    getSnapshot: () => unknown;
    loadSnapshot: (snap: unknown) => void;
    listen: (cb: () => void, opts?: { source?: string; scope?: string }) => void;
  };
  updateInstanceState?: (state: { isReadonly: boolean }) => void;
}

const INACTIVE_TLDRAW_COMPONENTS = {
  Toolbar: null,
  StylePanel: null,
  NavigationPanel: null,
  HelpMenu: null,
  MainMenu: null,
  MenuPanel: null,
  TopPanel: null,
  SharePanel: null,
  ContextMenu: null,
  ActionsMenu: null,
  QuickActions: null,
  DebugPanel: null,
  DebugMenu: null,
  KeyboardShortcutsDialog: null,
} as const;

function WhiteboardOverlayControls({
  isActive,
  isEditable,
  height,
  onActivate,
  onDone,
  onSaveHeight,
}: {
  isActive: boolean;
  isEditable: boolean;
  height: string;
  onActivate: () => void;
  onDone: () => void;
  onSaveHeight: (height: string) => void;
}) {
  if (isActive) {
    return (
      <div className="absolute top-2 right-2 z-[60] flex items-center gap-1.5">
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onDone();
          }}
          className="flex items-center gap-1.5 px-3 py-1.5 bg-primary text-primary-foreground rounded-lg text-xs font-semibold shadow-sm hover:bg-primary/90 transition-colors active:scale-95"
        >
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5">
            <polyline points="20 6 9 17 4 12" />
          </svg>
          Done
        </button>
      </div>
    );
  }

  return (
    <>
      <div
        className="absolute inset-0 z-10 flex items-center justify-center cursor-pointer bg-transparent group hover:bg-accent active:scale-95"
        onClick={() => {
          if (isEditable) onActivate();
        }}
      >
        {isEditable && (
          <div className="opacity-0 group-hover:opacity-100 transition-opacity bg-background/90 backdrop-blur border border-border rounded-full px-4 py-2 shadow-lg flex items-center gap-2 text-sm font-medium text-foreground pointer-events-none">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <path d="M12 19l7-7 3 3-7 7-3-3z" />
              <path d="M18 13l-1.5-7.5L2 2l3.5 14.5L13 18l5-5z" />
              <path d="M2 2l7.586 7.586" />
              <circle cx="11" cy="11" r="2" />
            </svg>
            Click to draw
          </div>
        )}
      </div>

      {isEditable && (
        <div className="absolute top-2 right-2 z-20 opacity-0 group-hover:opacity-100 transition-opacity flex items-center gap-1.5">
          <div className="flex items-center gap-0.5 bg-background/90 backdrop-blur border border-border rounded-lg px-1 py-1 shadow-sm">
            {HEIGHT_OPTIONS.map((opt) => (
              <button
                key={opt.value}
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onSaveHeight(opt.value);
                }}
                className={`px-2 py-0.5 rounded text-xs font-medium transition-colors ${
                  height === opt.value
                    ? 'bg-primary text-primary-foreground'
                    : 'text-muted-foreground hover:bg-muted hover:text-foreground'
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>
      )}
    </>
  );
}

export interface WhiteboardCanvasRendererProps {
  snapshot: string;
  height: string;
  isEditable: boolean;
  onSaveSnapshot: (snapshot: string) => void;
  onSaveHeight: (height: string) => void;
}

export default function WhiteboardCanvasRenderer({
  snapshot,
  height,
  isEditable,
  onSaveSnapshot,
  onSaveHeight,
}: WhiteboardCanvasRendererProps) {
  const [isActive, setIsActive] = useState(false);
  const editorRef = useRef<TldrawEditorLike | null>(null);
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const isReadOnly = !isEditable || !isActive;

  useEffect(() => {
    editorRef.current?.updateInstanceState?.({ isReadonly: isReadOnly });
  }, [isReadOnly]);

  const scheduleSnapshot = useCallback(() => {
    if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
    saveTimerRef.current = setTimeout(() => {
      const editor = editorRef.current;
      if (!editor) return;
      try {
        const snap = editor.store.getSnapshot();
        onSaveSnapshot(JSON.stringify(snap));
      } catch (err) {
        console.error('[WhiteboardBlock] Failed to save whiteboard snapshot:', err);
      }
    }, SNAPSHOT_DEBOUNCE_MS);
  }, [onSaveSnapshot]);

  const handleMount = useCallback(
    (rawEditor: unknown) => {
      const tldrawEditor = rawEditor as TldrawEditorLike;
      editorRef.current = tldrawEditor;
      tldrawEditor.updateInstanceState?.({ isReadonly: !isEditable });

      if (snapshot && snapshot !== '{}') {
        try {
          const parsedSnap: unknown = JSON.parse(snapshot);
          tldrawEditor.store.loadSnapshot(parsedSnap);
        } catch (err) {
          console.error('[WhiteboardBlock] Failed to load whiteboard snapshot:', err);
        }
      }

      tldrawEditor.store.listen(
        () => {
          scheduleSnapshot();
        },
        { source: 'user', scope: 'document' },
      );
    },
    [isEditable, scheduleSnapshot, snapshot],
  );

  const handleDone = () => {
    if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
    const editor = editorRef.current;
    if (editor) {
      try {
        const snap = editor.store.getSnapshot();
        onSaveSnapshot(JSON.stringify(snap));
      } catch (err) {
        console.warn('[WhiteboardBlock] Failed to flush snapshot on done:', err);
      }
    }
    setIsActive(false);
  };

  useEffect(
    () => () => {
      if (saveTimerRef.current) clearTimeout(saveTimerRef.current);
    },
    [],
  );

  const heightPx = Number.parseInt(height || '420', 10) || 420;

  return (
    <>
      {isActive && (
        <div
          className="fixed inset-0 z-40 bg-black/20 backdrop-blur-[1px] hover:bg-accent active:scale-95"
          onClick={handleDone}
        />
      )}

      <div
        className={`relative group w-full my-2 rounded-xl border transition-all duration-200 overflow-hidden ${
          isActive ? 'border-primary shadow-lg z-50' : 'border-border hover:border-border/80'
        }`}
        contentEditable={false}
        style={{ height: `${heightPx}px` }}
      >
        <div className="absolute inset-0">
          <Tldraw
            onMount={handleMount}
            components={isActive ? undefined : INACTIVE_TLDRAW_COMPONENTS}
          />
        </div>

        <WhiteboardOverlayControls
          isActive={isActive}
          isEditable={isEditable}
          height={height}
          onActivate={() => setIsActive(true)}
          onDone={handleDone}
          onSaveHeight={onSaveHeight}
        />
      </div>
    </>
  );
}
