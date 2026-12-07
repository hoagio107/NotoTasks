import React from 'react';
import { cn } from '@/lib/utils';

export interface TextProps extends React.HTMLAttributes<HTMLElement> {
  as?: 'span' | 'p' | 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6' | 'strong' | 'em' | 'small' | 'label';
  variant?: 'h1' | 'h2' | 'h3' | 'h4' | 'p' | 'blockquote' | 'inline-code' | 'lead' | 'large' | 'small' | 'muted';
  size?: 'xs' | 'sm' | 'md' | 'base' | 'lg' | 'xl' | '2xl' | '3xl' | '4xl' | '5xl' | '6xl' | '7xl' | '8xl' | '9xl';
  weight?: 'thin' | 'extralight' | 'light' | 'normal' | 'medium' | 'semibold' | 'bold' | 'extrabold' | 'black';
  htmlFor?: string;
}

const variantElementMap: Partial<Record<NonNullable<TextProps['variant']>, React.ElementType>> = {
  h1: 'h1',
  h2: 'h2',
  h3: 'h3',
  h4: 'h4',
  p: 'p',
  lead: 'p',
  muted: 'p',
  blockquote: 'blockquote',
  small: 'small',
};

const variantClassMap: Record<NonNullable<TextProps['variant']>, string> = {
  h1: 'scroll-m-20 text-4xl font-bold tracking-tight lg:text-5xl',
  h2: 'scroll-m-20 text-display-sm font-semibold tracking-tight transition-colors first:mt-0',
  h3: 'scroll-m-20 text-lg font-semibold tracking-tight',
  h4: 'scroll-m-20 text-xl font-semibold tracking-tight',
  p: 'leading-7 [&:not(:first-child)]:mt-6',
  blockquote: 'mt-6 border-l-2 pl-6 italic',
  'inline-code': 'relative rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold',
  lead: 'text-xl text-muted-foreground',
  large: 'text-lg font-semibold',
  small: 'text-sm font-medium leading-none',
  muted: 'text-sm text-muted-foreground',
};

function resolveSizeClass(size?: TextProps['size']): string | undefined {
  if (!size) return undefined;
  return size === 'md' ? 'text-base' : `text-${size}`;
}

export const Text = React.forwardRef<HTMLElement, TextProps>(
  ({ className, as, variant, size, weight, ...props }, ref) => {
    const Component: React.ElementType = as ?? (variant ? variantElementMap[variant] : undefined) ?? 'span';

    return (
      <Component
        ref={ref}
        className={cn(
          variant && variantClassMap[variant],
          resolveSizeClass(size),
          weight && `font-${weight}`,
          className,
        )}
        {...props}
      />
    );
  },
);
Text.displayName = 'Text';
