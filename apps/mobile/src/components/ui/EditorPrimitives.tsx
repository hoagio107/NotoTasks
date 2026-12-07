import React, { useState } from 'react';
import {
  Image,
  ScrollView,
  StyleSheet,
  Text,
  TouchableOpacity,
  View,
  useColorScheme,
} from 'react-native';
import { getThemeColors } from '@/constants/theme';
import { IconButton } from './Actions';
import { AppIcon, type AppIconName } from './AppIcon';
import { AppText } from './AppText';
import { cn } from './utils';

export interface EditorToolbarAction {
  key: string;
  icon: AppIconName;
  accessibilityLabel: string;
  isActive?: boolean;
  onPress: () => void;
}

export interface EditorToolbarProps {
  actions: ReadonlyArray<EditorToolbarAction>;
  className?: string;
}

/**
 * Obsidian-style horizontal scrollable formatting bar (icon-only, unified with NotoTasks).
 */
export const EditorToolbar: React.FC<EditorToolbarProps> = ({ actions, className }) => (
  <View className={cn('bg-card border-t border-border/60 py-1.5', className)}>
    <ScrollView
      horizontal
      showsHorizontalScrollIndicator={false}
      keyboardShouldPersistTaps="always"
      contentContainerClassName="px-2 gap-1 items-center"
    >
      {actions.map((action) => (
        <IconButton
          key={action.key}
          icon={action.icon}
          size="sm"
          iconSize="sm"
          shape="rounded"
          variant={action.isActive ? 'softPrimary' : 'ghost'}
          tone={action.isActive ? 'primary' : 'default'}
          accessibilityLabel={action.accessibilityLabel}
          onPress={action.onPress}
        />
      ))}
    </ScrollView>
  </View>
);

export interface AppImageProps {
  uri: string;
  caption?: string;
  onPress?: () => void;
  className?: string;
}

const imgStyles = StyleSheet.create({
  preview: {
    width: '100%',
    height: 210,
    borderRadius: 12,
  },
});

export const AppImage: React.FC<AppImageProps> = ({ uri, caption, onPress, className }) => {
  const [hasError, setHasError] = useState(false);

  if (!uri || hasError) {
    return (
      <View className={cn('rounded-xl bg-muted/60 border border-border/50 p-4 items-center gap-1', className)}>
        <AppIcon name="image" size="md" tone="muted" />
        {caption ? (
          <AppText variant="caption" tone="muted" numberOfLines={1}>
            {caption}
          </AppText>
        ) : null}
      </View>
    );
  }

  return (
    <TouchableOpacity activeOpacity={0.85} disabled={!onPress} onPress={onPress} className={className}>
      <Image
        source={{ uri }}
        style={imgStyles.preview}
        resizeMode="cover"
        onError={() => setHasError(true)}
      />
      {caption ? (
        <AppText variant="caption" tone="muted" align="center" className="mt-1">
          {caption}
        </AppText>
      ) : null}
    </TouchableOpacity>
  );
};

export interface RichInlineSegment {
  key: string;
  kind: 'text' | 'link' | 'wikiLink' | 'hashtag';
  text: string;
  href?: string;
  noteId?: string;
  tag?: string;
  isBold?: boolean;
  isItalic?: boolean;
  isStrike?: boolean;
  isUnderline?: boolean;
  isCode?: boolean;
}

export interface InlineRichTextProps {
  segments: ReadonlyArray<RichInlineSegment>;
  variant?: 'body' | 'h1' | 'h2' | 'h3' | 'quote';
  isStrikethrough?: boolean;
  isMuted?: boolean;
  onPressWikiLink?: (noteId: string, title: string) => void;
  onPressTag?: (tag: string) => void;
  onPressLink?: (href: string) => void;
}

const VARIANT_FONT_CLASS: Record<NonNullable<InlineRichTextProps['variant']>, string> = {
  body: 'text-base leading-6 text-foreground',
  h1: 'text-2xl leading-8 font-bold text-foreground',
  h2: 'text-xl leading-7 font-bold text-foreground',
  h3: 'text-lg leading-6 font-semibold text-foreground',
  quote: 'text-base leading-6 italic text-muted-foreground',
};

const richStyles = StyleSheet.create({
  bold: { fontWeight: '700' },
  italic: { fontStyle: 'italic' },
  underline: { textDecorationLine: 'underline' },
  strike: { textDecorationLine: 'line-through' },
  code: { fontFamily: 'monospace' },
});

export const InlineRichText: React.FC<InlineRichTextProps> = ({
  segments,
  variant = 'body',
  isStrikethrough = false,
  isMuted = false,
  onPressWikiLink,
  onPressTag,
  onPressLink,
}) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);

  return (
    <Text
      className={cn(
        VARIANT_FONT_CLASS[variant],
        isMuted && 'text-muted-foreground',
        isStrikethrough && 'line-through text-muted-foreground',
      )}
    >
      {segments.map((seg) => {
        if (seg.kind === 'wikiLink') {
          return (
            <Text
              key={seg.key}
              style={{ color: palette.primary, fontWeight: '600', textDecorationLine: 'underline' }}
              onPress={() => onPressWikiLink?.(seg.noteId ?? '', seg.text)}
            >
              {seg.text}
            </Text>
          );
        }
        if (seg.kind === 'hashtag') {
          return (
            <Text
              key={seg.key}
              style={{ color: palette.info, fontWeight: '600' }}
              onPress={() => onPressTag?.(seg.tag ?? seg.text.replace(/^#+/, ''))}
            >
              {seg.text}
            </Text>
          );
        }
        if (seg.kind === 'link') {
          return (
            <Text
              key={seg.key}
              style={{ color: palette.primary, textDecorationLine: 'underline' }}
              onPress={() => {
                if (seg.href) onPressLink?.(seg.href);
              }}
            >
              {seg.text}
            </Text>
          );
        }
        return (
          <Text
            key={seg.key}
            style={[
              seg.isBold ? richStyles.bold : undefined,
              seg.isItalic ? richStyles.italic : undefined,
              seg.isUnderline ? richStyles.underline : undefined,
              seg.isStrike ? richStyles.strike : undefined,
              seg.isCode
                ? [richStyles.code, { backgroundColor: palette.muted, color: palette.primary }]
                : undefined,
            ]}
          >
            {seg.text}
          </Text>
        );
      })}
    </Text>
  );
};
