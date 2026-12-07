import React from 'react';
import { ActivityIndicator, StyleSheet, TouchableOpacity, View, useColorScheme, type AccessibilityRole } from 'react-native';
import { getThemeColors, type SemanticTone } from '@/constants/theme';
import { AppIcon, type AppIconName } from './AppIcon';
import { AppText } from './AppText';
import { cn } from './utils';

export type ButtonVariant =
  | 'primary'
  | 'secondary'
  | 'outline'
  | 'ghost'
  | 'destructive'
  | 'softPrimary'
  | 'softDestructive';

export type ButtonSize = 'xs' | 'sm' | 'md' | 'lg';

const BUTTON_CONTAINER_CLASS: Record<ButtonVariant, string> = {
  primary: 'bg-primary',
  secondary: 'bg-secondary',
  outline: 'bg-background border border-border',
  ghost: 'bg-transparent',
  destructive: 'bg-destructive',
  softPrimary: 'bg-primary/10 border border-primary/20',
  softDestructive: 'bg-destructive/10 border border-destructive/20',
};

const BUTTON_TEXT_TONE: Record<ButtonVariant, SemanticTone> = {
  primary: 'onPrimary',
  secondary: 'default',
  outline: 'default',
  ghost: 'primary',
  destructive: 'onPrimary',
  softPrimary: 'primary',
  softDestructive: 'destructive',
};

const BUTTON_SIZE_CLASS: Record<ButtonSize, string> = {
  xs: 'px-3 py-1.5 rounded-lg min-h-8',
  sm: 'px-3.5 py-2 rounded-xl min-h-10',
  md: 'px-4 py-2.5 rounded-xl min-h-11',
  lg: 'px-5 py-3 rounded-2xl min-h-12',
};

export interface AppButtonProps {
  label?: string;
  children?: React.ReactNode;
  variant?: ButtonVariant;
  size?: ButtonSize;
  icon?: AppIconName;
  isDisabled?: boolean;
  isLoading?: boolean;
  isFullWidth?: boolean;
  onPress?: () => void;
  className?: string;
}

export const AppButton: React.FC<AppButtonProps> = ({
  label,
  children,
  variant = 'primary',
  size = 'md',
  icon,
  isDisabled = false,
  isLoading = false,
  isFullWidth = false,
  onPress,
  className,
}) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);
  const tone = BUTTON_TEXT_TONE[variant];
  const isInactive = isDisabled || isLoading;
  return (
    <TouchableOpacity
      activeOpacity={0.75}
      disabled={isInactive}
      onPress={onPress}
      className={cn(
        'flex-row items-center justify-center gap-2',
        BUTTON_CONTAINER_CLASS[variant],
        BUTTON_SIZE_CLASS[size],
        isFullWidth && 'w-full',
        isInactive && 'opacity-50',
        className,
      )}
    >
      {isLoading ? (
        <ActivityIndicator
          size="small"
          color={tone === 'onPrimary' ? palette.primaryForeground : palette.primary}
        />
      ) : icon ? (
        <AppIcon name={icon} size={size === 'xs' ? 'xs' : 'sm'} tone={tone} />
      ) : null}
      {label ? (
        <AppText
          variant={size === 'xs' ? 'caption' : 'body'}
          weight="semibold"
          tone={tone}
          numberOfLines={1}
          className="shrink"
        >
          {label}
        </AppText>
      ) : (
        children
      )}
    </TouchableOpacity>
  );
};

export interface IconButtonProps {
  icon: AppIconName;
  size?: ButtonSize;
  iconSize?: '2xs' | 'xs' | 'sm' | 'md' | 'lg';
  shape?: 'circle' | 'rounded';
  variant?: 'ghost' | 'secondary' | 'outline' | 'primary' | 'softPrimary' | 'softDestructive';
  tone?: SemanticTone;
  customIconColor?: string;
  isIconFilled?: boolean;
  badgeCount?: number;
  hasDot?: boolean;
  accessibilityLabel?: string;
  isDisabled?: boolean;
  onPress?: () => void;
  className?: string;
}

const ICON_BTN_DIMENSIONS: Record<ButtonSize, string> = {
  xs: 'w-8 h-8',
  sm: 'w-9 h-9',
  md: 'w-10 h-10',
  lg: 'w-12 h-12',
};

const ICON_BTN_RADIUS: Record<NonNullable<IconButtonProps['shape']>, string> = {
  circle: 'rounded-full',
  rounded: 'rounded-xl',
};

const ICON_BTN_VARIANT: Record<NonNullable<IconButtonProps['variant']>, string> = {
  ghost: 'bg-transparent',
  secondary: 'bg-secondary',
  outline: 'bg-background border border-border',
  primary: 'bg-primary',
  softPrimary: 'bg-primary/10 border border-primary/20',
  softDestructive: 'bg-destructive/10',
};

const IconButtonBadge: React.FC<{ badgeCount?: number; hasDot?: boolean }> = ({ badgeCount, hasDot }) => {
  if (badgeCount && badgeCount > 0) {
    return (
      <View className="absolute -top-1 -right-1 min-w-4 h-4 px-1 rounded-full bg-primary items-center justify-center">
        <AppText variant="micro" weight="bold" tone="onPrimary">
          {badgeCount > 9 ? '9+' : String(badgeCount)}
        </AppText>
      </View>
    );
  }
  return hasDot ? <View className="absolute top-1.5 right-1.5 w-2 h-2 rounded-full bg-primary" /> : null;
};

export const IconButton: React.FC<IconButtonProps> = ({
  icon,
  size = 'sm',
  iconSize = 'md',
  shape = 'circle',
  variant = 'ghost',
  tone,
  customIconColor,
  isIconFilled = false,
  badgeCount,
  hasDot = false,
  accessibilityLabel,
  isDisabled = false,
  onPress,
  className,
}) => {
  const defaultTone: SemanticTone =
    variant === 'primary' ? 'onPrimary' : variant === 'softDestructive' ? 'destructive' : 'default';
  const hitSlop = size === 'xs' ? 6 : size === 'sm' ? 4 : undefined;
  return (
    <TouchableOpacity
      activeOpacity={0.7}
      disabled={isDisabled}
      hitSlop={hitSlop}
      accessibilityLabel={accessibilityLabel}
      onPress={onPress}
      className={cn(
        'items-center justify-center',
        ICON_BTN_DIMENSIONS[size],
        ICON_BTN_RADIUS[shape],
        ICON_BTN_VARIANT[variant],
        isDisabled && 'opacity-40',
        className,
      )}
    >
      <AppIcon
        name={icon}
        size={iconSize}
        tone={tone ?? defaultTone}
        customColor={customIconColor}
        isFilled={isIconFilled}
      />
      <IconButtonBadge badgeCount={badgeCount} hasDot={hasDot} />
    </TouchableOpacity>
  );
};

const fabStyles = StyleSheet.create({
  shadow: {
    elevation: 6,
    shadowColor: getThemeColors(false).foreground,
    shadowOffset: { width: 0, height: 4 },
    shadowOpacity: 0.2,
    shadowRadius: 8,
  },
});

export interface FabProps {
  icon?: AppIconName;
  accessibilityLabel: string;
  onPress: () => void;
  className?: string;
}

export const Fab: React.FC<FabProps> = ({ icon = 'plus', accessibilityLabel, onPress, className }) => (
  <TouchableOpacity
    activeOpacity={0.85}
    accessibilityLabel={accessibilityLabel}
    onPress={onPress}
    style={fabStyles.shadow}
    className={cn('absolute bottom-4 right-4 w-14 h-14 rounded-full bg-primary items-center justify-center', className)}
  >
    <AppIcon name={icon} size="lg" tone="onPrimary" />
  </TouchableOpacity>
);

export interface QuickActionDockProps {
  onAddPress: () => void;
  addAccessibilityLabel: string;
  onVoicePress?: () => void;
  voiceAccessibilityLabel?: string;
}

export const QuickActionDock: React.FC<QuickActionDockProps> = ({
  onAddPress,
  addAccessibilityLabel,
  onVoicePress,
  voiceAccessibilityLabel,
}) => {
  if (!onVoicePress) {
    return <Fab accessibilityLabel={addAccessibilityLabel} onPress={onAddPress} />;
  }
  return (
    <View
      pointerEvents="box-none"
      className="absolute bottom-4 right-4 flex-row items-center gap-3"
    >
      <TouchableOpacity
        activeOpacity={0.8}
        accessibilityLabel={voiceAccessibilityLabel ?? addAccessibilityLabel}
        onPress={onVoicePress}
        style={fabStyles.shadow}
        className="w-12 h-12 rounded-full bg-card border border-primary/30 items-center justify-center"
      >
        <AppIcon name="mic" size="md" tone="primary" />
      </TouchableOpacity>
      <TouchableOpacity
        activeOpacity={0.85}
        accessibilityLabel={addAccessibilityLabel}
        onPress={onAddPress}
        style={fabStyles.shadow}
        className="w-14 h-14 rounded-full bg-primary items-center justify-center"
      >
        <AppIcon name="plus" size="lg" tone="onPrimary" />
      </TouchableOpacity>
    </View>
  );
};

export interface PressableRowProps {
  children: React.ReactNode;
  onPress?: () => void;
  onLongPress?: () => void;
  delayLongPress?: number;
  isDisabled?: boolean;
  accessibilityLabel?: string;
  accessibilityRole?: AccessibilityRole;
  className?: string;
}

export const PressableRow: React.FC<PressableRowProps> = ({
  children,
  onPress,
  onLongPress,
  delayLongPress,
  isDisabled = false,
  accessibilityLabel,
  accessibilityRole,
  className,
}) => (
  <TouchableOpacity
    activeOpacity={0.7}
    disabled={isDisabled}
    onPress={onPress}
    onLongPress={onLongPress}
    delayLongPress={delayLongPress}
    accessibilityLabel={accessibilityLabel}
    accessibilityRole={accessibilityRole}
    className={className}
  >
    {children}
  </TouchableOpacity>
);
