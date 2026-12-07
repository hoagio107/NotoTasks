import React from 'react';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { CalendarDayItem } from '../CalendarDayItem';
import { cn } from '@/lib/utils';

interface DayInfo {
  date: Date;
  dayName: string;
  dateNum: number;
  isCurrentMonth: boolean;
}

interface TimelineCalendarGridProps {
  isCalendarExpanded: boolean;
  weekDays: DayInfo[];
  monthDays: DayInfo[];
  showLunarCalendar: boolean;
  isSelected: (d: Date) => boolean;
  isToday: (d: Date) => boolean;
  onSelectDate: (date: Date) => void;
}

export function TimelineCalendarGrid({
  isCalendarExpanded,
  weekDays,
  monthDays,
  showLunarCalendar,
  isSelected,
  isToday,
  onSelectDate
}: TimelineCalendarGridProps) {
  return (
    <Box className="shrink-0 transition-all duration-300 mb-6 w-full">
      <Box className="grid grid-cols-7 gap-2 mb-3">
        {['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'].map((dayName) => (
          <Text key={dayName} size="xs" weight="medium" className="text-muted-foreground text-center">
            {dayName}
          </Text>
        ))}
      </Box>
      <Box className="grid grid-cols-7 gap-x-2 gap-y-2">
        {(isCalendarExpanded ? monthDays : weekDays).map(day => (
          <Box key={day.date.toISOString()} className={cn("transition-opacity", isCalendarExpanded && !day.isCurrentMonth ? "opacity-40" : "")}>
            <CalendarDayItem 
              day={day}
              selected={isSelected(day.date)}
              isToday={isToday(day.date)}
              showLunar={showLunarCalendar}
              onSelect={() => onSelectDate(day.date)}
            />
          </Box>
        ))}
      </Box>
    </Box>
  );
}
