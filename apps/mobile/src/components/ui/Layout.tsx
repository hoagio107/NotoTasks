import React from 'react';
import { ScrollView, StyleSheet, View, useColorScheme } from 'react-native';
import { type Edge, useSafeAreaInsets } from 'react-native-safe-area-context';
import { StatusBar } from 'expo-status-bar';
import { getThemeColors } from '@/constants/theme';
import { useKeyboardInset } from './useKeyboardInset';
import { cn } from './utils';

export const AppStatusBar: React.FC = () => <StatusBar style="auto" />;

export type SpacingSize = 'none' | 'xs' | 'sm' | 'md' | 'lg';

const PAD_CLASS: Record<SpacingSize, string> = {
  none: '',
  xs: 'p-1.5',
  sm: 'p-3',
  md: 'p-4',
  lg: 'p-6',
};

const GAP_CLASS: Record<SpacingSize, string> = {
  none: '',
  xs: 'gap-1.5',
  sm: 'gap-2.5',
  md: 'gap-3.5',
  lg: 'gap-5',
};

export interface ScreenProps {
  children: React.ReactNode;
  tone?: 'background' | 'card';
  edges?: ReadonlyArray<Edge>;
  isScrollable?: boolean;
  isKeyboardAvoiding?: boolean;
  className?: string;
  contentClassName?: string;
}

const DEFAULT_SCREEN_EDGES: ReadonlyArray<Edge> = ['top', 'left', 'right'];

const layoutStyles = StyleSheet.create({
  bottomDock: {
    flexShrink: 0,
    borderTopWidth: StyleSheet.hairlineWidth,
    elevation: 6,
    shadowOffset: { width: 0, height: -2 },
    shadowOpacity: 0.04,
    shadowRadius: 6,
  },
});

export const Screen: React.FC<ScreenProps> = ({
  children,
  tone = 'background',
  edges = DEFAULT_SCREEN_EDGES,
  isScrollable = false,
  isKeyboardAvoiding = true,
  className,
  contentClassName,
}) => {
  const insets = useSafeAreaInsets();
  const { keyboardHeight, isKeyboardVisible } = useKeyboardInset(isKeyboardAvoiding, false);
  const bgClass = tone === 'card' ? 'bg-card' : 'bg-background';
  const baseBottom = edges.includes('bottom') ? insets.bottom : 0;
  const safeStyle = {
    paddingTop: edges.includes('top') ? insets.top : 0,
    paddingBottom: isKeyboardVisible ? keyboardHeight : baseBottom,
    paddingLeft: edges.includes('left') ? insets.left : 0,
    paddingRight: edges.includes('right') ? insets.right : 0,
  };

  const body = isScrollable ? (
    <ScrollView
      className={cn('flex-1', contentClassName)}
      keyboardShouldPersistTaps="handled"
      showsVerticalScrollIndicator={false}
    >
      {children}
    </ScrollView>
  ) : (
    <View className={cn('flex-1', contentClassName)}>{children}</View>
  );

  return (
    <View collapsable={false} style={safeStyle} className={cn('flex-1', bgClass, className)}>
      {body}
    </View>
  );
};

export interface BottomSafeAreaProps {
  children: React.ReactNode;
  tone?: 'background' | 'card';
  isHiddenOnKeyboard?: boolean;
  className?: string;
}

export const BottomSafeArea: React.FC<BottomSafeAreaProps> = ({
  children,
  tone = 'card',
  isHiddenOnKeyboard = true,
  className,
}) => {
  const insets = useSafeAreaInsets();
  const isDark = useColorScheme() === 'dark';
  const { isKeyboardVisible } = useKeyboardInset(isHiddenOnKeyboard, false);
  if (isHiddenOnKeyboard && isKeyboardVisible) return null;
  const palette = getThemeColors(isDark);
  const bgColor = tone === 'card' ? palette.card : palette.background;

  return (
    <View
      collapsable={false}
      style={[
        layoutStyles.bottomDock,
        {
          backgroundColor: bgColor,
          borderTopColor: palette.border,
          shadowColor: palette.foreground,
          paddingBottom: Math.max(insets.bottom, 8),
          paddingLeft: insets.left,
          paddingRight: insets.right,
        },
      ]}
      className={cn('w-full', className)}
    >
      {children}
    </View>
  );
};

export interface BoxProps {
  children?: React.ReactNode;
  padding?: SpacingSize;
  isFlex?: boolean;
  className?: string;
}

export const Box: React.FC<BoxProps> = ({
  children,
  padding = 'none',
  isFlex = false,
  className,
}) => (
  <View className={cn(isFlex && 'flex-1', PAD_CLASS[padding], className)}>{children}</View>
);

export interface RowProps {
  children?: React.ReactNode;
  align?: 'start' | 'center' | 'end' | 'stretch';
  justify?: 'start' | 'center' | 'end' | 'between' | 'around';
  gap?: SpacingSize;
  isWrap?: boolean;
  isFlex?: boolean;
  className?: string;
}

const ALIGN_CLASS: Record<NonNullable<RowProps['align']>, string> = {
  start: 'items-start',
  center: 'items-center',
  end: 'items-end',
  stretch: 'items-stretch',
};

const JUSTIFY_CLASS: Record<NonNullable<RowProps['justify']>, string> = {
  start: 'justify-start',
  center: 'justify-center',
  end: 'justify-end',
  between: 'justify-between',
  around: 'justify-around',
};

export const Row: React.FC<RowProps> = ({
  children,
  align = 'center',
  justify = 'start',
  gap = 'none',
  isWrap = false,
  isFlex = false,
  className,
}) => (
  <View
    className={cn(
      'flex-row',
      ALIGN_CLASS[align],
      JUSTIFY_CLASS[justify],
      GAP_CLASS[gap],
      isWrap && 'flex-wrap',
      isFlex && 'flex-1',
      className,
    )}
  >
    {children}
  </View>
);

export interface StackProps {
  children?: React.ReactNode;
  gap?: SpacingSize;
  isFlex?: boolean;
  className?: string;
}

export const Stack: React.FC<StackProps> = ({
  children,
  gap = 'none',
  isFlex = false,
  className,
}) => <View className={cn(GAP_CLASS[gap], isFlex && 'flex-1', className)}>{children}</View>;

export type SurfaceVariant =
  | 'card'
  | 'muted'
  | 'secondary'
  | 'primary'
  | 'primarySoft'
  | 'destructiveSoft'
  | 'warningSoft'
  | 'successSoft'
  | 'infoSoft'
  | 'accentSoft'
  | 'outline'
  | 'transparent';

export type GroupedPosition = 'single' | 'first' | 'middle' | 'last';

const SURFACE_VARIANT_CLASS: Record<SurfaceVariant, string> = {
  card: 'bg-card border border-border/35',
  muted: 'bg-muted',
  secondary: 'bg-secondary',
  primary: 'bg-primary',
  primarySoft: 'bg-primary/10 border border-primary/20',
  destructiveSoft: 'bg-destructive/10 border border-destructive/25',
  warningSoft: 'bg-warning/10 border border-warning/25',
  successSoft: 'bg-success/10 border border-success/25',
  infoSoft: 'bg-info/10 border border-info/25',
  accentSoft: 'bg-accent/60 border border-border/60',
  outline: 'bg-background border border-border',
  transparent: 'bg-transparent',
};

const RADIUS_CLASS: Record<NonNullable<SurfaceProps['radius']>, string> = {
  none: 'rounded-none',
  sm: 'rounded-lg',
  md: 'rounded-xl',
  lg: 'rounded-2xl',
  xl: 'rounded-2xl',
  full: 'rounded-full',
};

const GROUPED_CLASS: Record<GroupedPosition, string> = {
  single: 'rounded-2xl border border-border/35',
  first: 'rounded-t-2xl border-t border-x border-border/35',
  middle: 'rounded-none border-x border-border/35',
  last: 'rounded-b-2xl border-b border-x border-border/35',
};

export interface SurfaceProps {
  children?: React.ReactNode;
  variant?: SurfaceVariant;
  radius?: 'none' | 'sm' | 'md' | 'lg' | 'xl' | 'full';
  padding?: SpacingSize;
  groupedPosition?: GroupedPosition;
  className?: string;
}

export const Surface: React.FC<SurfaceProps> = ({
  children,
  variant = 'card',
  radius = 'lg',
  padding = 'none',
  groupedPosition,
  className,
}) => (
  <View
    className={cn(
      SURFACE_VARIANT_CLASS[variant],
      groupedPosition ? GROUPED_CLASS[groupedPosition] : RADIUS_CLASS[radius],
      PAD_CLASS[padding],
      className,
    )}
  >
    {children}
  </View>
);

export interface DividerProps {
  inset?: 'none' | 'sm' | 'md';
  className?: string;
}

const INSET_CLASS: Record<NonNullable<DividerProps['inset']>, string> = {
  none: '',
  sm: 'mx-3',
  md: 'mx-4',
};

export const Divider: React.FC<DividerProps> = ({ inset = 'none', className }) => (
  <View className={cn('h-px bg-border/45', INSET_CLASS[inset], className)} />
);

const calendarStyles = StyleSheet.create({
  cellWidth: {
    width: '14.2857%',
  },
});

export interface CalendarCellBoxProps {
  children?: React.ReactNode;
  className?: string;
}

export const CalendarCellBox: React.FC<CalendarCellBoxProps> = ({ children, className }) => (
  <View style={calendarStyles.cellWidth} className={cn('items-center justify-center', className)}>
    {children}
  </View>
);
