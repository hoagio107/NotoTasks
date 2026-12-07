import React, { forwardRef } from 'react';
import { Flex } from './Flex';

interface DndTransformWrapperProps extends React.ComponentProps<typeof Flex> {
  transform?: { x: number; y: number; scaleX: number; scaleY: number } | null;
  transition?: string;
  asMotion?: boolean;
}

export const DndTransformWrapper = forwardRef<HTMLDivElement, DndTransformWrapperProps>(
  ({ transform, transition, style, children, ...props }, ref) => {
    const transformStyle = transform
      ? `translate3d(${transform.x}px, ${transform.y}px, 0) scaleX(${transform.scaleX}) scaleY(${transform.scaleY})`
      : undefined;

    const mergedStyle = {
      ...style,
      transform: transformStyle || style?.transform,
      transition: transition || style?.transition,
    };

    return (
      <Flex ref={ref} style={mergedStyle} {...props}>
        {children}
      </Flex>
    );
  }
);
DndTransformWrapper.displayName = 'DndTransformWrapper';
