import React from 'react';
import { cn } from '@/lib/utils';

export interface FlexProps extends React.HTMLAttributes<HTMLDivElement> {
  as?: React.ElementType;
  direction?: 'row' | 'col' | 'row-reverse' | 'col-reverse';
  align?: 'start' | 'end' | 'center' | 'baseline' | 'stretch';
  justify?: 'start' | 'end' | 'center' | 'between' | 'around' | 'evenly';
  wrap?: 'nowrap' | 'wrap' | 'wrap-reverse';
  gap?: 'none' | '0' | '1' | '2' | '3' | '4' | 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | '3xl' | '4xl';
}

const directionMap: Record<NonNullable<FlexProps['direction']>, string> = {
  row: '',
  col: 'flex-col',
  'row-reverse': 'flex-row-reverse',
  'col-reverse': 'flex-col-reverse',
};

const alignMap: Record<NonNullable<FlexProps['align']>, string> = {
  start: 'items-start',
  end: 'items-end',
  center: 'items-center',
  baseline: 'items-baseline',
  stretch: 'items-stretch',
};

const justifyMap: Record<NonNullable<FlexProps['justify']>, string> = {
  start: 'justify-start',
  end: 'justify-end',
  center: 'justify-center',
  between: 'justify-between',
  around: 'justify-around',
  evenly: 'justify-evenly',
};

const wrapMap: Record<NonNullable<FlexProps['wrap']>, string> = {
  nowrap: '',
  wrap: 'flex-wrap',
  'wrap-reverse': 'flex-wrap-reverse',
};

const gapMap: Record<NonNullable<FlexProps['gap']>, string> = {
  none: '',
  '0': 'gap-0',
  '1': 'gap-1',
  '2': 'gap-2',
  '3': 'gap-3',
  '4': 'gap-4',
  xs: 'gap-1',
  sm: 'gap-2',
  md: 'gap-4',
  lg: 'gap-6',
  xl: 'gap-8',
  '2xl': 'gap-12',
  '3xl': 'gap-16',
  '4xl': 'gap-24',
};

export const Flex = React.forwardRef<HTMLDivElement, FlexProps>(
  ({ className, as: Component = 'div', direction = 'row', align, justify, wrap, gap, ...props }, ref) => {
    return (
      <Component
        ref={ref}
        className={cn(
          'flex',
          directionMap[direction],
          align && alignMap[align],
          justify && justifyMap[justify],
          wrap && wrapMap[wrap],
          gap && gapMap[gap],
          className,
        )}
        {...props}
      />
    );
  },
);
Flex.displayName = 'Flex';
