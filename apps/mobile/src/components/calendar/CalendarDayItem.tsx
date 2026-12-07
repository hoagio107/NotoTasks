import React from 'react';
import { AppText, Box, CalendarCellBox, DayNumberBox, Dot, PressableRow } from '@/components/ui';
import type { SemanticTone } from '@/constants/theme';
import type { CalendarDay } from '@/hooks/useCalendar';

export interface CalendarDayItemProps {
  day: CalendarDay;
  isSelected: boolean;
  hasTasks?: boolean;
  showLunar?: boolean;
  onSelect: (date: Date) => void;
}

function getLunarTone(day: CalendarDay, isSelected: boolean): SemanticTone {
  if (isSelected) return 'primary';
  if (day.isSpecialLunar && day.isCurrentMonth) return 'destructive';
  return 'muted';
}

export const CalendarDayItem: React.FC<CalendarDayItemProps> = ({
  day,
  isSelected,
  hasTasks = false,
  showLunar = true,
  onSelect,
}) => {
  const isFaded = !day.isCurrentMonth && !isSelected;

  return (
    <CalendarCellBox className="py-1">
      <PressableRow onPress={() => onSelect(day.date)} className="w-full items-center gap-0.5 py-0.5">
        <DayNumberBox
          dayNumber={day.date.getDate()}
          isSelected={isSelected}
          isToday={day.isToday}
          isCurrentMonth={day.isCurrentMonth}
        />
        {showLunar ? (
          <AppText
            variant="micro"
            tone={getLunarTone(day, isSelected)}
            isSubtle={isFaded}
            numberOfLines={1}
          >
            {day.lunarText}
          </AppText>
        ) : null}
        <Box className="mt-0.5 items-center justify-center">
          <Dot
            tone={isSelected ? 'primary' : 'info'}
            size="xs"
            className={hasTasks ? undefined : 'opacity-0'}
          />
        </Box>
      </PressableRow>
    </CalendarCellBox>
  );
};
