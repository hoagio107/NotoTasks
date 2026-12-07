import React from 'react';
import { StyleSheet, Text } from 'react-native';
import type { SemanticTone } from '@/constants/theme';
import { cn } from './utils';

export type AppTextVariant =
  | 'hero'
  | 'title'
  | 'heading'
  | 'subheading'
  | 'body'
  | 'caption'
  | 'label'
  | 'micro'
  | 'emoji';

export interface AppTextProps {
  variant?: AppTextVariant;
  tone?: SemanticTone;
  weight?: 'normal' | 'medium' | 'semibold' | 'bold';
  align?: 'left' | 'center' | 'right';
  isStrikethrough?: boolean;
  isUppercase?: boolean;
  isSubtle?: boolean;
  isFlex?: boolean;
  numberOfLines?: number;
  className?: string;
  children: React.ReactNode;
}

const VARIANT_CLASSES: Record<AppTextVariant, string> = {
  hero: 'text-3xl font-bold',
  title: 'text-2xl font-bold',
  heading: 'text-xl font-bold',
  subheading: 'text-lg font-semibold',
  body: 'text-base',
  caption: 'text-xs',
  label: 'text-xs font-semibold tracking-wider',
  micro: 'text-xs',
  emoji: 'text-4xl',
};

const TONE_CLASSES: Record<SemanticTone, string> = {
  default: 'text-foreground',
  muted: 'text-muted-foreground',
  primary: 'text-primary',
  onPrimary: 'text-primary-foreground',
  destructive: 'text-destructive',
  success: 'text-success',
  warning: 'text-warning',
  info: 'text-info',
  accent: 'text-accent-foreground',
};

const WEIGHT_CLASSES = {
  normal: 'font-normal',
  medium: 'font-medium',
  semibold: 'font-semibold',
  bold: 'font-bold',
} as const;

const ALIGN_CLASSES = {
  left: 'text-left',
  center: 'text-center',
  right: 'text-right',
} as const;

const styles = StyleSheet.create({
  micro: {
    fontSize: 12,
    lineHeight: 16,
  },
});

export const AppText: React.FC<AppTextProps> = ({
  variant = 'body',
  tone = 'default',
  weight,
  align,
  isStrikethrough = false,
  isUppercase = false,
  isSubtle = false,
  isFlex = false,
  numberOfLines,
  className,
  children,
}) => {
  return (
    <Text
      className={cn(
        VARIANT_CLASSES[variant],
        TONE_CLASSES[tone],
        weight ? WEIGHT_CLASSES[weight] : '',
        align ? ALIGN_CLASSES[align] : '',
        isStrikethrough ? 'line-through' : '',
        isUppercase ? 'uppercase' : '',
        isSubtle ? 'opacity-50' : '',
        isFlex ? 'flex-1' : '',
        className
      )}
      style={variant === 'micro' ? styles.micro : undefined}
      numberOfLines={numberOfLines}
    >
      {children}
    </Text>
  );
};
