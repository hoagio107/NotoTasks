import React from 'react';
import {
  FlatList,
  ScrollView,
  SectionList,
  StyleSheet,
  TouchableOpacity,
  View,
  type FlatListProps,
  type ScrollViewProps,
  type SectionListProps,
} from 'react-native';
import type { SemanticTone } from '@/constants/theme';
import { AppIcon, type AppIconName } from './AppIcon';
import { AppText } from './AppText';
import { Dot } from './Indicators';
import { Row, Stack } from './Layout';
import { cn } from './utils';

export interface AppListProps<T> extends FlatListProps<T> {
  hasBottomInset?: boolean;
}

export function AppList<T>({
  hasBottomInset = true,
  contentContainerStyle,
  showsVerticalScrollIndicator = false,
  keyboardShouldPersistTaps = 'handled',
  ...rest
}: AppListProps<T>): React.ReactElement {
  return (
    <FlatList
      showsVerticalScrollIndicator={showsVerticalScrollIndicator}
      keyboardShouldPersistTaps={keyboardShouldPersistTaps}
      contentContainerStyle={
        hasBottomInset ? [{ paddingBottom: 112 }, contentContainerStyle] : contentContainerStyle
      }
      {...rest}
    />
  );
}

export interface AppSectionListProps<ItemT, SectionT> extends SectionListProps<ItemT, SectionT> {
  hasBottomInset?: boolean;
}

export function AppSectionList<ItemT, SectionT>({
  hasBottomInset = true,
  contentContainerStyle,
  showsVerticalScrollIndicator = false,
  stickySectionHeadersEnabled = false,
  keyboardShouldPersistTaps = 'handled',
  ...rest
}: AppSectionListProps<ItemT, SectionT>): React.ReactElement {
  return (
    <SectionList
      showsVerticalScrollIndicator={showsVerticalScrollIndicator}
      stickySectionHeadersEnabled={stickySectionHeadersEnabled}
      keyboardShouldPersistTaps={keyboardShouldPersistTaps}
      contentContainerStyle={
        hasBottomInset ? [{ paddingBottom: 112 }, contentContainerStyle] : contentContainerStyle
      }
      {...rest}
    />
  );
}

export interface AppScrollViewProps extends ScrollViewProps {
  isFlex?: boolean;
}

export const AppScrollView: React.FC<AppScrollViewProps> = ({
  isFlex = true,
  showsVerticalScrollIndicator = false,
  keyboardShouldPersistTaps = 'handled',
  className,
  children,
  ...rest
}) => (
  <ScrollView
    showsVerticalScrollIndicator={showsVerticalScrollIndicator}
    keyboardShouldPersistTaps={keyboardShouldPersistTaps}
    className={cn(isFlex && 'flex-1', className)}
    {...rest}
  >
    {children}
  </ScrollView>
);

export interface SectionHeaderProps {
  title: string;
  count?: number;
  rightText?: string;
  dotTone?: SemanticTone;
  titleTone?: SemanticTone;
  isCollapsible?: boolean;
  isCollapsed?: boolean;
  onPress?: () => void;
  className?: string;
}

const sectionHeaderStyles = StyleSheet.create({
  countBadge: {
    minWidth: 20,
    height: 20,
    borderRadius: 10,
  },
});

export const SectionHeader: React.FC<SectionHeaderProps> = ({
  title,
  count,
  rightText,
  dotTone,
  titleTone = 'muted',
  isCollapsible = false,
  isCollapsed = false,
  onPress,
  className,
}) => {
  const content = (
    <Row justify="between" className={cn('px-4 py-2', className)}>
      <Row gap="sm" isFlex>
        {dotTone ? <Dot tone={dotTone} size="xs" /> : null}
        <AppText variant="label" weight="semibold" tone={titleTone} numberOfLines={1}>
          {title}
        </AppText>
        {typeof count === 'number' ? (
          <View
            style={sectionHeaderStyles.countBadge}
            className="px-1.5 bg-secondary items-center justify-center"
          >
            <AppText variant="micro" weight="semibold" tone="muted">
              {String(count)}
            </AppText>
          </View>
        ) : null}
      </Row>
      <Row gap="xs">
        {rightText ? (
          <AppText variant="caption" tone="muted">
            {rightText}
          </AppText>
        ) : null}
        {isCollapsible ? (
          <AppIcon
            name={isCollapsed ? 'chevron-right' : 'chevron-down'}
            size="xs"
            tone="muted"
          />
        ) : null}
      </Row>
    </Row>
  );

  if (onPress) {
    return (
      <TouchableOpacity activeOpacity={0.7} onPress={onPress}>
        {content}
      </TouchableOpacity>
    );
  }
  return content;
};

export interface ListItemProps {
  title: string;
  subtitle?: string;
  leftIcon?: AppIconName;
  leftIconTone?: SemanticTone;
  leftIconCustomColor?: string;
  isLeftIconFilled?: boolean;
  leftNode?: React.ReactNode;
  rightText?: string;
  rightNode?: React.ReactNode;
  hasChevron?: boolean;
  isSelected?: boolean;
  isDestructive?: boolean;
  onPress?: () => void;
  className?: string;
}

function resolveItemTitleTone(isDestructive: boolean, isSelected: boolean): SemanticTone {
  if (isDestructive) return 'destructive';
  if (isSelected) return 'primary';
  return 'default';
}

interface ListItemTrailingProps {
  rightText?: string;
  rightNode?: React.ReactNode;
  isSelected: boolean;
  hasChevron: boolean;
}

const ListItemTrailing: React.FC<ListItemTrailingProps> = ({
  rightText,
  rightNode,
  isSelected,
  hasChevron,
}) => (
  <Row gap="xs">
    {rightText ? (
      <AppText variant="caption" tone="muted" numberOfLines={1}>
        {rightText}
      </AppText>
    ) : null}
    {rightNode}
    {isSelected && !rightNode ? <AppIcon name="check" size="sm" tone="primary" /> : null}
    {hasChevron ? <AppIcon name="chevron-right" size="sm" tone="muted" /> : null}
  </Row>
);

export const ListItem: React.FC<ListItemProps> = ({
  title,
  subtitle,
  leftIcon,
  leftIconTone = 'muted',
  leftIconCustomColor,
  isLeftIconFilled = false,
  leftNode,
  rightText,
  rightNode,
  hasChevron = false,
  isSelected = false,
  isDestructive = false,
  onPress,
  className,
}) => {
  const titleTone = resolveItemTitleTone(isDestructive, isSelected);
  const iconTone = isDestructive ? 'destructive' : leftIconTone;

  const row = (
    <Row justify="between" gap="md" className={cn('px-4 py-3', isSelected && 'bg-primary/10', className)}>
      <Row gap="md" isFlex>
        {leftNode ??
          (leftIcon ? (
            <AppIcon
              name={leftIcon}
              size="md"
              tone={iconTone}
              customColor={leftIconCustomColor}
              isFilled={isLeftIconFilled}
            />
          ) : null)}
        <Stack isFlex className="gap-0.5">
          <AppText variant="body" weight={isSelected ? 'semibold' : 'medium'} tone={titleTone} numberOfLines={1}>
            {title}
          </AppText>
          {subtitle ? (
            <AppText variant="caption" tone="muted" numberOfLines={2}>
              {subtitle}
            </AppText>
          ) : null}
        </Stack>
      </Row>
      <ListItemTrailing
        rightText={rightText}
        rightNode={rightNode}
        isSelected={isSelected}
        hasChevron={hasChevron}
      />
    </Row>
  );

  if (!onPress) return row;
  return (
    <TouchableOpacity activeOpacity={0.7} onPress={onPress}>
      {row}
    </TouchableOpacity>
  );
};
