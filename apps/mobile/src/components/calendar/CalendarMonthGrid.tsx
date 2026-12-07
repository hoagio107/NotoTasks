import React from 'react';
import { toLocalDateKey } from '@notoplus/tasks';
import {
  AppText,
  CalendarCellBox,
  IconButton,
  Row,
  Stack,
  Surface,
  SwipeableContainer,
} from '@/components/ui';
import type { CalendarDay } from '@/hooks/useCalendar';
import { useAppStrings } from '@/i18n';
import { CalendarDayItem } from './CalendarDayItem';

export interface CalendarMonthGridProps {
  monthName: string;
  year: number;
  days: CalendarDay[];
  selectedDate: Date;
  taskDateKeys?: Set<string>;
  showLunar?: boolean;
  onSelectDate: (date: Date) => void;
  onPrevMonth: () => void;
  onNextMonth: () => void;
}

export const CalendarMonthGrid: React.FC<CalendarMonthGridProps> = ({
  monthName,
  year,
  days,
  selectedDate,
  taskDateKeys,
  showLunar = true,
  onSelectDate,
  onPrevMonth,
  onNextMonth,
}) => {
  const t = useAppStrings();
  const selectedKey = toLocalDateKey(selectedDate);

  return (
    <Surface variant="transparent" radius="none" className="pb-1.5">
      <Row justify="between" className="px-4 py-2">
        <AppText variant="subheading" weight="semibold">
          {`${monthName}, ${year}`}
        </AppText>
        <Row gap="xs">
          <IconButton icon="chevron-left" size="sm" iconSize="sm" onPress={onPrevMonth} />
          <IconButton icon="chevron-right" size="sm" iconSize="sm" onPress={onNextMonth} />
        </Row>
      </Row>

      <Row className="px-2 pb-1">
        {t.calendar.weekdaysShort.map((weekday) => (
          <CalendarCellBox key={weekday}>
            <AppText variant="micro" weight="semibold" tone="muted" isUppercase>
              {weekday}
            </AppText>
          </CalendarCellBox>
        ))}
      </Row>

      <SwipeableContainer onSwipeLeft={onNextMonth} onSwipeRight={onPrevMonth}>
        <Stack className="px-2">
          <Row isWrap align="start">
            {days.map((day) => (
              <CalendarDayItem
                key={day.dateKey}
                day={day}
                isSelected={day.dateKey === selectedKey}
                hasTasks={taskDateKeys?.has(day.dateKey) ?? false}
                showLunar={showLunar}
                onSelect={onSelectDate}
              />
            ))}
          </Row>
        </Stack>
      </SwipeableContainer>
    </Surface>
  );
};
