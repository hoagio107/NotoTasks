import React, { Suspense } from 'react';
import { createReactBlockSpec } from '@blocknote/react';
import { defaultProps } from '@blocknote/core';

const LazyMathBlockRenderer = React.lazy(() => import('./MathBlockRenderer'));

function MathFallback({ formula }: { formula: string }) {
  return (
    <div
      className="w-full p-2 rounded-md bg-muted/30 text-center font-mono text-sm text-muted-foreground"
      contentEditable={false}
    >
      {formula || 'E = mc^2'}
    </div>
  );
}

export const MathBlock = createReactBlockSpec(
  {
    type: 'math',
    propSchema: {
      textAlignment: defaultProps.textAlignment,
      textColor: defaultProps.textColor,
      backgroundColor: defaultProps.backgroundColor,
      formula: {
        default: 'E = mc^2',
      },
    },
    content: 'none',
  },
  {
    render: (props) => (
      <Suspense fallback={<MathFallback formula={props.block.props.formula} />}>
        <LazyMathBlockRenderer block={props.block} editor={props.editor} />
      </Suspense>
    ),
  },
);
