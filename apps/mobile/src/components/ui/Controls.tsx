import React, { useMemo, useRef } from 'react';
import {
  Animated,
  PanResponder,
  ScrollView,
  StyleSheet,
  Switch,
  TouchableOpacity,
  View,
  useColorScheme,
} from 'react-native';
import { getThemeColors, type SemanticTone } from '@/constants/theme';
import { AppIcon } from './AppIcon';
import { AppText } from './AppText';
import { cn } from './utils';

export interface CheckboxProps {
  isChecked: boolean;
  onToggle: () => void;
  tone?: SemanticTone;
  size?: 'sm' | 'md';
  shape?: 'circle' | 'square';
  className?: string;
}

const CHECKBOX_TONE_BORDER: Record<SemanticTone, string> = {
  default: 'border-muted-foreground/60',
  muted: 'border-muted-foreground/50',
  primary: 'border-primary',
  onPrimary: 'border-primary-foreground',
  destructive: 'border-destructive',
  success: 'border-success',
  warning: 'border-warning',
  info: 'border-info',
  accent: 'border-accent-foreground',
};

const FILLED_PRIMARY_CHECK = 'bg-primary border-primary';

const CHECKBOX_TONE_FILL: Record<SemanticTone, string> = {
  default: FILLED_PRIMARY_CHECK,
  muted: 'bg-muted-foreground border-muted-foreground',
  primary: FILLED_PRIMARY_CHECK,
  onPrimary: FILLED_PRIMARY_CHECK,
  destructive: 'bg-destructive border-destructive',
  success: 'bg-success border-success',
  warning: 'bg-warning border-warning',
  info: 'bg-info border-info',
  accent: FILLED_PRIMARY_CHECK,
};

export const Checkbox: React.FC<CheckboxProps> = ({
  isChecked,
  onToggle,
  tone = 'default',
  size = 'md',
  shape = 'square',
  className,
}) => (
  <TouchableOpacity
    activeOpacity={0.7}
    hitSlop={{ top: 10, bottom: 10, left: 10, right: 10 }}
    onPress={onToggle}
    className={cn(
      'items-center justify-center border-2',
      size === 'sm' ? 'w-4 h-4' : 'w-5 h-5',
      shape === 'circle' ? 'rounded-full' : 'rounded-md',
      isChecked ? CHECKBOX_TONE_FILL[tone] : cn('bg-transparent', CHECKBOX_TONE_BORDER[tone]),
      className,
    )}
  >
    {isChecked ? <AppIcon name="check" size="xs" tone="onPrimary" /> : null}
  </TouchableOpacity>
);

export interface AppSwitchProps {
  value: boolean;
  onValueChange: (val: boolean) => void;
  isDisabled?: boolean;
}

export const AppSwitch: React.FC<AppSwitchProps> = ({
  value,
  onValueChange,
  isDisabled = false,
}) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);
  return (
    <Switch
      value={value}
      onValueChange={onValueChange}
      disabled={isDisabled}
      trackColor={{ false: palette.border, true: palette.primary }}
      thumbColor={value ? palette.primaryForeground : palette.background}
    />
  );
};

export interface ScrollableChipBarProps {
  children: React.ReactNode;
  className?: string;
}

export const ScrollableChipBar: React.FC<ScrollableChipBarProps> = ({ children, className }) => (
  <ScrollView
    horizontal
    showsHorizontalScrollIndicator={false}
    keyboardShouldPersistTaps="handled"
    className={className}
  >
    <View className="flex-row items-center gap-2">{children}</View>
  </ScrollView>
);

const DAY_BOX_SIZE_PX = 28;
const DAY_BOX_RADIUS_PX = 6;
const DAY_BOX_BORDER_PX = 1.5;

const dayNumberStyles = StyleSheet.create({
  box: {
    width: DAY_BOX_SIZE_PX,
    height: DAY_BOX_SIZE_PX,
    borderRadius: DAY_BOX_RADIUS_PX,
    borderWidth: DAY_BOX_BORDER_PX,
    alignItems: 'center',
    justifyContent: 'center',
  },
});

export interface DayNumberBoxProps {
  dayNumber: number;
  isSelected: boolean;
  isToday: boolean;
  isCurrentMonth?: boolean;
}

/**
 * Unified calendar day number tile matching Checkbox rounded-square geometry (`borderRadius: 6`).
 * Both `isSelected` and `isToday` share identical shape, size, border width, and corner radius.
 */
export const DayNumberBox: React.FC<DayNumberBoxProps> = ({
  dayNumber,
  isSelected,
  isToday,
  isCurrentMonth = true,
}) => {
  const isFaded = !isCurrentMonth && !isSelected;
  const textTone: SemanticTone = isSelected
    ? 'onPrimary'
    : isToday
      ? 'primary'
      : isCurrentMonth
        ? 'default'
        : 'muted';
  const boxClass = isSelected
    ? 'bg-primary border-primary'
    : isToday
      ? 'bg-primary/15 border-primary'
      : 'bg-transparent border-transparent';

  return (
    <View style={dayNumberStyles.box} className={boxClass}>
      <AppText
        variant="caption"
        weight={isSelected || isToday ? 'bold' : 'medium'}
        tone={textTone}
        isSubtle={isFaded}
      >
        {String(dayNumber)}
      </AppText>
    </View>
  );
};

const SWIPE_CAPTURE_DX = 14;
const SWIPE_DIRECTION_RATIO = 1.3;
const SWIPE_TRIGGER_DX = 42;
const SWIPE_FAST_DX = 20;
const SWIPE_VELOCITY_THRESHOLD = 0.35;
const SWIPE_DRAG_DAMPING = 0.35;
const SWIPE_MAX_DRAG_PX = 48;

export interface SwipeableContainerProps {
  children: React.ReactNode;
  onSwipeLeft?: () => void;
  onSwipeRight?: () => void;
  className?: string;
}

export const SwipeableContainer: React.FC<SwipeableContainerProps> = ({
  children,
  onSwipeLeft,
  onSwipeRight,
  className,
}) => {
  const translateX = useRef(new Animated.Value(0)).current;
  const callbacksRef = useRef({ onSwipeLeft, onSwipeRight });
  callbacksRef.current = { onSwipeLeft, onSwipeRight };

  const panResponder = useMemo(() => {
    const resetPosition = () => {
      Animated.spring(translateX, {
        toValue: 0,
        useNativeDriver: true,
        bounciness: 4,
        speed: 18,
      }).start();
    };
    return PanResponder.create({
      onMoveShouldSetPanResponder: (_evt, gs) =>
        Math.abs(gs.dx) > SWIPE_CAPTURE_DX &&
        Math.abs(gs.dx) > Math.abs(gs.dy) * SWIPE_DIRECTION_RATIO,
      onPanResponderMove: (_evt, gs) => {
        const clamped = Math.max(
          -SWIPE_MAX_DRAG_PX,
          Math.min(SWIPE_MAX_DRAG_PX, gs.dx * SWIPE_DRAG_DAMPING),
        );
        translateX.setValue(clamped);
      },
      onPanResponderRelease: (_evt, gs) => {
        const isLeft =
          gs.dx <= -SWIPE_TRIGGER_DX ||
          (gs.vx <= -SWIPE_VELOCITY_THRESHOLD && gs.dx <= -SWIPE_FAST_DX);
        const isRight =
          gs.dx >= SWIPE_TRIGGER_DX ||
          (gs.vx >= SWIPE_VELOCITY_THRESHOLD && gs.dx >= SWIPE_FAST_DX);
        resetPosition();
        if (isLeft) callbacksRef.current.onSwipeLeft?.();
        else if (isRight) callbacksRef.current.onSwipeRight?.();
      },
      onPanResponderTerminate: resetPosition,
    });
  }, [translateX]);

  return (
    <Animated.View
      {...panResponder.panHandlers}
      style={{ transform: [{ translateX }] }}
      className={className}
    >
      {children}
    </Animated.View>
  );
};

