import React from 'react';
import { StyleSheet, TouchableOpacity, View } from 'react-native';
import { AppText } from './AppText';
import { DayNumberBox } from './Controls';
import { cn } from './utils';

export type CalendarRangePosition = 'none' | 'start' | 'middle' | 'end';

const pickerStyles = StyleSheet.create({
  cell7: { width: '14.2857%' },
  cell4: { width: '25%' },
  cell3: { width: '33.3333%' },
  dayNumberRow: {
    width: '100%',
    height: 28,
    alignItems: 'center',
    justifyContent: 'center',
    position: 'relative',
  },
  rangeStrip: {
    position: 'absolute',
    top: 0,
    bottom: 0,
  },
  rangeFull: {
    left: 0,
    right: 0,
  },
  rangeStart: {
    left: '50%',
    right: 0,
  },
  rangeEnd: {
    left: 0,
    right: '50%',
  },
  tileRadius: {
    borderRadius: 8,
  },
});

export interface CalendarRangeCellProps {
  dayNumber: number;
  lunarText: string;
  isSelected: boolean;
  isToday: boolean;
  isCurrentMonth: boolean;
  isSpecialLunar: boolean;
  rangePosition?: CalendarRangePosition;
  onPress: () => void;
}

export const CalendarRangeCell: React.FC<CalendarRangeCellProps> = ({
  dayNumber,
  lunarText,
  isSelected,
  isToday,
  isCurrentMonth,
  isSpecialLunar,
  rangePosition = 'none',
  onPress,
}) => {
  const rangeStripStyle =
    rangePosition === 'middle'
      ? pickerStyles.rangeFull
      : rangePosition === 'start'
        ? pickerStyles.rangeStart
        : rangePosition === 'end'
          ? pickerStyles.rangeEnd
          : null;

  return (
    <View style={pickerStyles.cell7} className="py-1 items-center justify-center">
      <TouchableOpacity
        activeOpacity={0.7}
        onPress={onPress}
        className="w-full items-center gap-0.5"
      >
        <View style={pickerStyles.dayNumberRow}>
          {rangeStripStyle ? (
            <View
              pointerEvents="none"
              style={[pickerStyles.rangeStrip, rangeStripStyle]}
              className="bg-primary/20"
            />
          ) : null}
          <DayNumberBox
            dayNumber={dayNumber}
            isSelected={isSelected}
            isToday={isToday}
            isCurrentMonth={isCurrentMonth}
          />
        </View>
        <AppText
          variant="micro"
          tone={isSpecialLunar && isCurrentMonth ? 'destructive' : 'muted'}
        >
          {lunarText}
        </AppText>
      </TouchableOpacity>
    </View>
  );
};

export interface GridOptionTileProps {
  columns: 3 | 4 | 7;
  label: string;
  isSelected?: boolean;
  isEmphasized?: boolean;
  onPress: () => void;
}

export const GridOptionTile: React.FC<GridOptionTileProps> = ({
  columns,
  label,
  isSelected = false,
  isEmphasized = false,
  onPress,
}) => {
  const widthStyle =
    columns === 3 ? pickerStyles.cell3 : columns === 4 ? pickerStyles.cell4 : pickerStyles.cell7;

  return (
    <View style={widthStyle} className="p-0.5">
      <TouchableOpacity
        activeOpacity={0.75}
        onPress={onPress}
        style={pickerStyles.tileRadius}
        className={cn(
          'py-2 px-1 items-center justify-center border',
          isSelected
            ? 'bg-primary border-primary'
            : isEmphasized
              ? 'bg-primary/10 border-primary/40'
              : 'bg-secondary/60 border-transparent',
        )}
      >
        <AppText
          variant="caption"
          weight={isSelected ? 'semibold' : 'medium'}
          tone={isSelected ? 'onPrimary' : isEmphasized ? 'primary' : 'default'}
          numberOfLines={1}
        >
          {label}
        </AppText>
      </TouchableOpacity>
    </View>
  );
};
