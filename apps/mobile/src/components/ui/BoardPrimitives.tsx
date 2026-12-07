import React from 'react';
import { ScrollView, StyleSheet, View } from 'react-native';
import { cn } from './utils';

const boardStyles = StyleSheet.create({
  scrollContent: {
    paddingHorizontal: 16,
    paddingBottom: 24,
    gap: 12,
  },
  column: {
    width: 276,
  },
});

export interface KanbanBoardScrollProps {
  children: React.ReactNode;
  className?: string;
}

export const KanbanBoardScroll: React.FC<KanbanBoardScrollProps> = ({
  children,
  className,
}) => (
  <ScrollView
    horizontal
    showsHorizontalScrollIndicator={false}
    contentContainerStyle={boardStyles.scrollContent}
    className={cn('flex-1', className)}
  >
    {children}
  </ScrollView>
);

export interface KanbanColumnShellProps {
  header: React.ReactNode;
  footer?: React.ReactNode;
  children: React.ReactNode;
}

export const KanbanColumnShell: React.FC<KanbanColumnShellProps> = ({
  header,
  footer,
  children,
}) => (
  <View
    style={boardStyles.column}
    className="rounded-2xl bg-secondary/70 border border-border/60 p-3 max-h-full"
  >
    <View className="pb-2.5">{header}</View>
    <ScrollView showsVerticalScrollIndicator={false} className="flex-1">
      <View className="gap-2 pb-2">{children}</View>
    </ScrollView>
    {footer ? <View className="pt-2 border-t border-border/50">{footer}</View> : null}
  </View>
);

