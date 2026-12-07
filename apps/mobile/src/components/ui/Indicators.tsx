import React from 'react';
import { ActivityIndicator, Pressable, StyleSheet, View, useColorScheme } from 'react-native';
import { getThemeColors, getToneHexColors, type SemanticTone } from '@/constants/theme';
import { AppIcon, type AppIconName } from './AppIcon';
import { AppText } from './AppText';
import { cn } from './utils';

export interface DotProps {
  tone?: SemanticTone;
  customColor?: string;
  size?: 'xs' | 'sm' | 'md';
  className?: string;
}

const DOT_SIZE_CLASS: Record<NonNullable<DotProps['size']>, string> = {
  xs: 'w-1.5 h-1.5',
  sm: 'w-2 h-2',
  md: 'w-2.5 h-2.5',
};

const DOT_TONE_CLASS: Record<SemanticTone, string> = {
  default: 'bg-foreground',
  muted: 'bg-muted-foreground',
  primary: 'bg-primary',
  onPrimary: 'bg-primary-foreground',
  destructive: 'bg-destructive',
  success: 'bg-success',
  warning: 'bg-warning',
  info: 'bg-info',
  accent: 'bg-accent-foreground',
};

export const Dot: React.FC<DotProps> = ({
  tone = 'primary',
  customColor,
  size = 'sm',
  className,
}) => (
  <View
    className={cn('rounded-full', DOT_SIZE_CLASS[size], !customColor && DOT_TONE_CLASS[tone], className)}
    style={customColor ? { backgroundColor: customColor } : undefined}
  />
);

export interface BadgeProps {
  label: string;
  tone?: 'default' | 'primary' | 'destructive' | 'success' | 'warning' | 'info' | 'muted' | 'accent';
  size?: 'xs' | 'sm';
  icon?: AppIconName;
  className?: string;
}

const BADGE_BG: Record<NonNullable<BadgeProps['tone']>, string> = {
  default: 'bg-secondary',
  primary: 'bg-primary/15',
  destructive: 'bg-destructive/15',
  success: 'bg-success/15',
  warning: 'bg-warning/15',
  info: 'bg-info/15',
  muted: 'bg-muted',
  accent: 'bg-accent',
};

const BADGE_TEXT_TONE: Record<NonNullable<BadgeProps['tone']>, SemanticTone> = {
  default: 'default',
  primary: 'primary',
  destructive: 'destructive',
  success: 'success',
  warning: 'warning',
  info: 'info',
  muted: 'muted',
  accent: 'accent',
};

export const Badge: React.FC<BadgeProps> = ({
  label,
  tone = 'default',
  size = 'sm',
  icon,
  className,
}) => (
  <View
    className={cn(
      'rounded-full flex-row items-center justify-center gap-1.5',
      size === 'xs' ? 'px-2 py-0.5' : 'px-2.5 py-1',
      BADGE_BG[tone],
      className,
    )}
  >
    {icon ? <AppIcon name={icon} size={size === 'xs' ? '2xs' : 'xs'} tone={BADGE_TEXT_TONE[tone]} /> : null}
    <AppText
      variant={size === 'xs' ? 'micro' : 'caption'}
      weight="semibold"
      tone={BADGE_TEXT_TONE[tone]}
    >
      {label}
    </AppText>
  </View>
);

export interface ChipProps {
  label: string;
  icon?: AppIconName;
  dotColor?: string;
  tone?: SemanticTone;
  isSelected?: boolean;
  onPress?: () => void;
  onRemove?: () => void;
  className?: string;
}

export const Chip: React.FC<ChipProps> = ({
  label,
  icon,
  dotColor,
  tone = 'muted',
  isSelected = false,
  onPress,
  onRemove,
  className,
}) => {
  const containerClass = cn(
    'flex-row items-center gap-1.5 rounded-full px-3 py-1.5 border',
    isSelected ? 'bg-primary/15 border-primary/40' : 'bg-card border-border',
    className,
  );
  const effectiveTone: SemanticTone = isSelected ? 'primary' : tone;

  const content = (
    <>
      {dotColor ? <Dot customColor={dotColor} size="xs" /> : null}
      {icon ? <AppIcon name={icon} size="xs" tone={effectiveTone} /> : null}
      <AppText variant="caption" weight={isSelected ? 'semibold' : 'medium'} tone={effectiveTone} numberOfLines={1}>
        {label}
      </AppText>
      {onRemove ? (
        <Pressable onPress={onRemove} hitSlop={6} className="ml-0.5">
          <AppIcon name="x" size="xs" tone="muted" />
        </Pressable>
      ) : null}
    </>
  );

  if (onPress) {
    return (
      <Pressable onPress={onPress} className={containerClass}>
        {content}
      </Pressable>
    );
  }
  return <View className={containerClass}>{content}</View>;
};

export interface ColorSwatchProps {
  customColor: string;
  size?: 'xs' | 'sm' | 'md';
  isSelected?: boolean;
}

const SWATCH_SIZE: Record<NonNullable<ColorSwatchProps['size']>, string> = {
  xs: 'w-2.5 h-2.5',
  sm: 'w-3.5 h-3.5',
  md: 'w-5 h-5',
};

export const ColorSwatch: React.FC<ColorSwatchProps> = ({
  customColor,
  size = 'sm',
  isSelected = false,
}) => (
  <View
    className={cn('rounded-full', SWATCH_SIZE[size], isSelected && 'border-2 border-primary')}
    style={{ backgroundColor: customColor }}
  />
);

export interface ProgressBarProps {
  progress: number;
  tone?: SemanticTone;
  className?: string;
}

const PROGRESS_BAR_BG: Record<SemanticTone, string> = {
  default: 'bg-primary',
  muted: 'bg-muted-foreground',
  primary: 'bg-primary',
  onPrimary: 'bg-primary-foreground',
  destructive: 'bg-destructive',
  success: 'bg-success',
  warning: 'bg-warning',
  info: 'bg-info',
  accent: 'bg-accent-foreground',
};

const progressStyles = StyleSheet.create({
  track: {
    height: 6,
  },
});

export const ProgressBar: React.FC<ProgressBarProps> = ({
  progress,
  tone = 'primary',
  className,
}) => {
  const clamped = Math.max(0, Math.min(1, progress));
  return (
    <View
      style={progressStyles.track}
      className={cn('w-full rounded-full bg-secondary overflow-hidden', className)}
    >
      <View
        className={cn('h-full rounded-full', PROGRESS_BAR_BG[tone])}
        style={{ width: `${Math.round(clamped * 100)}%` }}
      />
    </View>
  );
};

export interface AppSpinnerProps {
  size?: 'small' | 'large';
  tone?: SemanticTone;
}

export const AppSpinner: React.FC<AppSpinnerProps> = ({ size = 'small', tone = 'primary' }) => {
  const isDark = useColorScheme() === 'dark';
  return <ActivityIndicator size={size} color={getToneHexColors(isDark)[tone]} />;
};

export interface EmptyStateProps {
  icon?: AppIconName;
  emoji?: string;
  title: string;
  subtitle?: string;
  actionLabel?: string;
  onAction?: () => void;
  className?: string;
}

export const EmptyState: React.FC<EmptyStateProps> = ({
  icon,
  emoji,
  title,
  subtitle,
  actionLabel,
  onAction,
  className,
}) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);
  return (
    <View className={cn('flex-1 items-center justify-center px-8 py-12', className)}>
      <View className="w-16 h-16 rounded-full bg-secondary items-center justify-center mb-4">
        {emoji ? (
          <AppText variant="emoji">{emoji}</AppText>
        ) : (
          <AppIcon name={icon ?? 'check-square'} size="xl" tone="primary" />
        )}
      </View>
      <AppText variant="subheading" weight="semibold" align="center" className="mb-1.5">
        {title}
      </AppText>
      {subtitle ? (
        <AppText variant="body" tone="muted" align="center" className="leading-5">
          {subtitle}
        </AppText>
      ) : null}
      {actionLabel && onAction ? (
        <Pressable
          onPress={onAction}
          style={{ backgroundColor: palette.primary }}
          className="mt-5 px-4 py-2 rounded-full"
        >
          <AppText variant="body" weight="semibold" tone="onPrimary">
            {actionLabel}
          </AppText>
        </Pressable>
      ) : null}
    </View>
  );
};

