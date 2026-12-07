import React from 'react';
import { StyleSheet, TextInput, TouchableOpacity, View, useColorScheme } from 'react-native';
import { getThemeColors } from '@/constants/theme';
import { AppIcon, type AppIconName } from './AppIcon';
import { cn } from './utils';

export interface AppInputProps {
  value: string;
  onChangeText: (text: string) => void;
  placeholder?: string;
  variant?: 'plain' | 'filled' | 'underline';
  size?: 'sm' | 'md' | 'lg';
  keyboardType?: 'default' | 'numeric';
  returnKeyType?: 'done' | 'search';
  autoCapitalize?: 'none' | 'sentences' | 'words';
  align?: 'left' | 'center';
  isMultiline?: boolean;
  isCompactMultiline?: boolean;
  isAutoFocus?: boolean;
  isStrikethrough?: boolean;
  isDimmed?: boolean;
  leadingIcon?: AppIconName;
  inputRef?: React.RefObject<TextInput | null>;
  onClear?: () => void;
  onFocus?: () => void;
  onBlur?: () => void;
  onSubmitEditing?: () => void;
  className?: string;
}

const SIZE_CLASSES = {
  sm: 'text-sm',
  md: 'text-base',
  lg: 'text-xl font-bold',
} as const;

const CONTAINER_VARIANTS = {
  plain: '',
  filled: 'bg-muted/70 rounded-xl px-3.5 py-2.5 flex-row items-center border border-border/30',
  underline: 'border-b border-border/60 py-2 flex-row items-center',
} as const;

const styles = StyleSheet.create({
  multilineArea: {
    minHeight: 88,
    textAlignVertical: 'top',
  },
  compactWidth: {
    minWidth: 56,
  },
});

function buildInputClass(props: Pick<AppInputProps, 'size' | 'isDimmed' | 'isStrikethrough' | 'align' | 'variant' | 'leadingIcon'>): string {
  return cn(
    SIZE_CLASSES[props.size ?? 'md'],
    props.isDimmed ? 'text-muted-foreground' : 'text-foreground',
    props.isStrikethrough && 'line-through opacity-50',
    props.align === 'center' ? 'text-center' : 'text-left',
    props.variant !== 'plain' ? 'flex-1 p-0' : 'p-0',
    props.leadingIcon && 'ml-2',
  );
}

export const AppInput: React.FC<AppInputProps> = (props) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);
  const variant = props.variant ?? 'plain';
  const keyboardType = props.keyboardType ?? 'default';

  const inputElement = (
    <TextInput
      ref={props.inputRef}
      className={cn(buildInputClass(props), variant === 'plain' && props.className)}
      style={[
        props.isMultiline && !props.isCompactMultiline && variant === 'plain'
          ? styles.multilineArea
          : undefined,
        keyboardType === 'numeric' ? styles.compactWidth : undefined,
      ]}
      placeholder={props.placeholder}
      placeholderTextColor={palette.mutedForeground}
      value={props.value}
      onChangeText={props.onChangeText}
      keyboardType={keyboardType}
      returnKeyType={props.returnKeyType}
      autoCapitalize={props.autoCapitalize ?? 'sentences'}
      multiline={props.isMultiline}
      autoFocus={props.isAutoFocus}
      onFocus={props.onFocus}
      onBlur={props.onBlur}
      onSubmitEditing={props.onSubmitEditing}
    />
  );

  if (variant === 'plain') return inputElement;

  const hasClearButton = Boolean(props.onClear && props.value.length > 0);
  return (
    <View className={cn(CONTAINER_VARIANTS[variant], props.className)}>
      {props.leadingIcon ? <AppIcon name={props.leadingIcon} size="md" tone="muted" /> : null}
      {inputElement}
      {hasClearButton ? (
        <TouchableOpacity onPress={props.onClear} hitSlop={{ top: 8, bottom: 8, left: 8, right: 8 }}>
          <AppIcon name="x" size="sm" tone="muted" />
        </TouchableOpacity>
      ) : null}
    </View>
  );
};
