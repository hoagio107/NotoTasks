import React, { Suspense, useCallback } from 'react';
import { createReactBlockSpec } from '@blocknote/react';
import { defaultProps } from '@blocknote/core';

const LazyWhiteboardRenderer = React.lazy(() => import('./WhiteboardCanvasRenderer'));

function WhiteboardFallback({ height }: { height: string }) {
  const heightPx = Number.parseInt(height || '420', 10) || 420;
  return (
    <div
      className="w-full my-2 rounded-xl border border-border bg-muted/20 flex items-center justify-center text-xs text-muted-foreground"
      style={{ height: `${heightPx}px` }}
      contentEditable={false}
    >
      Loading whiteboard…
    </div>
  );
}

interface WhiteboardBlockComponentProps {
  block: {
    id: string;
    props: {
      snapshot: string;
      height: string;
    };
  };
  editor: {
    isEditable: boolean;
    updateBlock: (...args: never[]) => unknown;
  };
}

function WhiteboardBlockComponent({ block, editor }: WhiteboardBlockComponentProps) {
  const handleSaveSnapshot = useCallback(
    (snapshot: string) => {
      const updater = editor as unknown as {
        updateBlock: (target: unknown, update: unknown) => void;
      };
      updater.updateBlock(block, {
        type: 'whiteboard',
        props: { snapshot },
      });
    },
    [editor, block],
  );

  const handleSaveHeight = useCallback(
    (height: string) => {
      const updater = editor as unknown as {
        updateBlock: (target: unknown, update: unknown) => void;
      };
      updater.updateBlock(block, {
        type: 'whiteboard',
        props: { height },
      });
    },
    [editor, block],
  );

  return (
    <Suspense fallback={<WhiteboardFallback height={block.props.height} />}>
      <LazyWhiteboardRenderer
        snapshot={block.props.snapshot}
        height={block.props.height}
        isEditable={editor.isEditable}
        onSaveSnapshot={handleSaveSnapshot}
        onSaveHeight={handleSaveHeight}
      />
    </Suspense>
  );
}

export const WhiteboardBlock = createReactBlockSpec(
  {
    type: 'whiteboard',
    propSchema: {
      textAlignment: defaultProps.textAlignment,
      textColor: defaultProps.textColor,
      backgroundColor: defaultProps.backgroundColor,
      snapshot: { default: '{}' },
      height: { default: '420' },
    },
    content: 'none',
  },
  {
    render: (props) => <WhiteboardBlockComponent block={props.block} editor={props.editor} />,
  },
);
