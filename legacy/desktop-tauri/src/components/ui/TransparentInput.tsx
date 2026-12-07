import React, { forwardRef } from 'react';
import { Input } from './input';
import { cn } from '@/lib/utils';

export interface TransparentInputProps extends Omit<React.ComponentProps<typeof Input>, 'onBlur'> {
  onEnter?: (value: string) => void;
  onBlur?: (value: string) => void;
}

export const TransparentInput = forwardRef<HTMLInputElement, TransparentInputProps>(({ className, onEnter, onBlur, ...props }, ref) => {
  return (
    <Input
      ref={ref}
      className={cn(
        'w-full bg-transparent border-none shadow-none outline-none p-0 box-border transition-colors focus-visible:outline-none focus-visible:ring-0 focus-visible:ring-offset-0 focus:shadow-none',
        className
      )}
      onKeyDown={(e) => {
        if (e.key === 'Enter' && !e.nativeEvent.isComposing && onEnter) {
          e.preventDefault();
          onEnter(e.currentTarget.value);
        }
        if (props.onKeyDown) props.onKeyDown(e);
      }}
      onBlur={(e) => {
        if (onBlur) {
          onBlur(e.currentTarget.value);
        }
      }}
      {...props}
    />
  );
});

TransparentInput.displayName = 'TransparentInput';
