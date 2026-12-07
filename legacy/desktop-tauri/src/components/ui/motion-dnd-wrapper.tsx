import React, { forwardRef } from 'react';
import { motion, type HTMLMotionProps } from 'framer-motion';

interface MotionDndWrapperProps extends HTMLMotionProps<"div"> {
  dndTransform?: { x: number; y: number; scaleX: number; scaleY: number } | null;
  dndTransition?: string;
  framerTransition?: HTMLMotionProps<"div">["transition"];
}

export const MotionDndWrapper = forwardRef<HTMLDivElement, MotionDndWrapperProps>(
  ({ dndTransform, dndTransition, style, framerTransition, transition, ...props }, ref) => {
    const transformStyle = dndTransform
      ? `translate3d(${dndTransform.x}px, ${dndTransform.y}px, 0) scaleX(${dndTransform.scaleX}) scaleY(${dndTransform.scaleY})`
      : undefined;

    const mergedStyle = {
      ...style,
      transform: transformStyle || style?.transform,
      transition: dndTransition || (style?.transition as string) || undefined,
    };

    return (
      <motion.div
        ref={ref}
        style={mergedStyle}
        transition={framerTransition ?? transition}
        {...props}
      />
    );
  }
);

MotionDndWrapper.displayName = 'MotionDndWrapper';
