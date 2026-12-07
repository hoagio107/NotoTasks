import React, { forwardRef } from 'react';
import { Textarea } from './textarea';
import { cn } from '@/lib/utils';

export interface TransparentTextareaProps extends Omit<React.ComponentProps<typeof Textarea>, 'onBlur'> {
  onBlur?: (value: string) => void;
}

export const TransparentTextarea = forwardRef<HTMLTextAreaElement, TransparentTextareaProps>(({ className, onBlur, ...props }, ref) => {
  return (
    <Textarea
      ref={ref}
      className={cn(
        'w-full bg-transparent border-none shadow-none outline-none p-0 text-foreground box-border transition-colors focus-visible:outline-none focus-visible:ring-0 focus-visible:ring-offset-0 focus:shadow-none placeholder:text-muted-foreground resize-none leading-relaxed',
        className
      )}
      onBlur={(e) => {
        if (onBlur) {
          onBlur(e.currentTarget.value);
        }
      }}
      {...props}
    />
  );
});

TransparentTextarea.displayName = 'TransparentTextarea';
