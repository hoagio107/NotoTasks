import React from 'react';
import { Pressable, View } from 'react-native';
import { COLOR_SWATCH_PALETTE } from '@/constants/theme';
import { AppIcon, type AppIconName } from './AppIcon';
import { AppText } from './AppText';
import { cn } from './utils';

export interface SegmentedOption<T extends string = string> {
  id: T;
  label: string;
  icon?: AppIconName;
}

export interface SegmentedControlProps<T extends string = string> {
  options: ReadonlyArray<SegmentedOption<T>>;
  value: T;
  onChange: (nextValue: T) => void;
  size?: 'xs' | 'sm';
  isCompact?: boolean;
  className?: string;
}

export function SegmentedControl<T extends string>({
  options,
  value,
  onChange,
  size = 'sm',
  isCompact = false,
  className,
}: SegmentedControlProps<T>) {
  return (
    <View
      className={cn(
        'flex-row items-center rounded-xl bg-secondary p-1 gap-1',
        className,
      )}
    >
      {options.map((opt) => {
        const isActive = opt.id === value;
        return (
          <Pressable
            key={opt.id}
            onPress={() => onChange(opt.id)}
            className={cn(
              'flex-row items-center justify-center gap-1.5 rounded-xl',
              !isCompact && 'flex-1',
              isCompact ? 'px-2.5 py-2' : size === 'xs' ? 'px-2.5 py-1.5' : 'px-3 py-2',
              isActive ? 'bg-card border border-border/60' : 'bg-transparent',
            )}
          >
            {opt.icon ? (
              <AppIcon
                name={opt.icon}
                size="xs"
                tone={isActive ? 'primary' : 'muted'}
              />
            ) : null}
            <AppText
              variant={size === 'xs' ? 'micro' : 'caption'}
              weight={isActive ? 'semibold' : 'medium'}
              tone={isActive ? 'primary' : 'muted'}
              numberOfLines={1}
            >
              {opt.label}
            </AppText>
          </Pressable>
        );
      })}
    </View>
  );
}

export interface NumberStepperProps {
  value: number;
  min?: number;
  max?: number;
  onChange: (nextValue: number) => void;
}

export const NumberStepper: React.FC<NumberStepperProps> = ({
  value,
  min = 1,
  max = 999,
  onChange,
}) => {
  const canDecrement = value > min;
  const canIncrement = value < max;

  return (
    <View className="flex-row items-center rounded-xl border border-border bg-secondary/60 overflow-hidden">
      <Pressable
        disabled={!canDecrement}
        onPress={() => onChange(Math.max(min, value - 1))}
        className={cn('px-3 py-1.5 items-center justify-center', !canDecrement && 'opacity-40')}
      >
        <AppText variant="body" weight="bold">
          −
        </AppText>
      </Pressable>
      <View className="px-3 py-1.5 bg-card border-x border-border/60 min-w-10 items-center">
        <AppText variant="body" weight="semibold">
          {String(value)}
        </AppText>
      </View>
      <Pressable
        disabled={!canIncrement}
        onPress={() => onChange(Math.min(max, value + 1))}
        className={cn('px-3 py-1.5 items-center justify-center', !canIncrement && 'opacity-40')}
      >
        <AppText variant="body" weight="bold">
          +
        </AppText>
      </Pressable>
    </View>
  );
};

export interface ColorPalettePickerProps {
  selectedColor: string;
  onSelectColor: (color: string) => void;
  colors?: readonly string[];
}

export const ColorPalettePicker: React.FC<ColorPalettePickerProps> = ({
  selectedColor,
  onSelectColor,
  colors = COLOR_SWATCH_PALETTE,
}) => (
  <View className="flex-row flex-wrap gap-2.5 py-1">
    {colors.map((hex) => {
      const isSelected = selectedColor.toLowerCase() === hex.toLowerCase();
      return (
        <Pressable
          key={hex}
          onPress={() => onSelectColor(hex)}
          style={{ backgroundColor: hex }}
          className={cn(
            'w-8 h-8 rounded-full items-center justify-center',
            isSelected && 'border-2 border-foreground',
          )}
        >
          {isSelected ? <AppIcon name="check" size="xs" customColor="#ffffff" /> : null}
        </Pressable>
      );
    })}
  </View>
);

