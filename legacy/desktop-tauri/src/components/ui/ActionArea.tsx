import React, { forwardRef, type ButtonHTMLAttributes } from 'react';
import { cn } from '@/lib/utils';

export interface ActionAreaProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  asChild?: boolean;
}

export const ActionArea = forwardRef<HTMLButtonElement, ActionAreaProps>(
  ({ className, type = 'button', ...props }, ref) => {
    return (
      <button
        ref={ref}
        type={type}
        className={cn('w-full cursor-pointer text-left transition-all data-open:bg-accent data-popup-open:bg-accent data-open:text-accent-foreground data-popup-open:text-accent-foreground', className)}
        {...props}
      />
    );
  }
);
ActionArea.displayName = 'ActionArea';
