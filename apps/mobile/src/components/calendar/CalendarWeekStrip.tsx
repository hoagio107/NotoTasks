import React, { useMemo } from 'react';
import { Lunar } from 'lunar-javascript';
import type { AppLocale } from '@notoplus/core';
import {
  addDays,
  formatLunarDayBadge,
  isSameLocalDay,
  startOfDayDate,
  toLocalDateKey,
} from '@notoplus/tasks';
import {
  AppText,
  CalendarCellBox,
  Dot,
  IconButton,
  PressableRow,
  Row,
  Surface,
  SwipeableContainer,
} from '@/components/ui';
import type { CalendarDay } from '@/hooks/useCalendar';
import { useMobileLocale } from '@/i18n';
import { CalendarDayItem } from './CalendarDayItem';

export interface CalendarWeekStripProps {
  selectedDate: Date;
  taskDateKeys?: Set<string>;
  showLunar?: boolean;
  onSelectDate: (date: Date) => void;
  onJumpToday: () => void;
  onShiftWeek: (deltaDays: number) => void;
}

function buildWeekDays(anchorDate: Date, locale: AppLocale): CalendarDay[] {
  const todayDate = startOfDayDate(new Date());
  const dayOfWeek = anchorDate.getDay();
  const sundayStart = addDays(anchorDate.getTime(), -dayOfWeek);
  const days: CalendarDay[] = [];

  for (let offset = 0; offset < 7; offset++) {
    const d = startOfDayDate(addDays(sundayStart, offset));
    const lunar = Lunar.fromDate(d);
    const lDay = lunar.getDay();
    days.push({
      date: d,
      dateKey: toLocalDateKey(d),
      isCurrentMonth: true,
      isToday: isSameLocalDay(d, todayDate),
      lunarText: formatLunarDayBadge(d, { locale, shouldAlwaysIncludeMonth: false }),
      isSpecialLunar: lDay === 1 || lDay === 15,
    });
  }
  return days;
}

export const CalendarWeekStrip: React.FC<CalendarWeekStripProps> = ({
  selectedDate,
  taskDateKeys,
  showLunar = true,
  onSelectDate,
  onJumpToday,
  onShiftWeek,
}) => {
  const { locale, t } = useMobileLocale();
  const weekDays = useMemo(() => buildWeekDays(selectedDate, locale), [selectedDate, locale]);
  const selectedKey = toLocalDateKey(selectedDate);
  const isTodaySelected = isSameLocalDay(selectedDate, startOfDayDate(new Date()));
  const monthLabel = t.calendar.months[selectedDate.getMonth()] ?? '';

  return (
    <Surface variant="transparent" radius="none" className="pb-1.5">
      <Row justify="between" className="px-4 py-2">
        <PressableRow onPress={onJumpToday} className="py-1 pr-2">
          <Row gap="xs">
            <AppText variant="subheading" weight="semibold">
              {`${monthLabel}, ${selectedDate.getFullYear()}`}
            </AppText>
            {!isTodaySelected ? <Dot tone="primary" size="xs" /> : null}
          </Row>
        </PressableRow>
        <Row gap="xs">
          <IconButton icon="chevron-left" size="sm" iconSize="sm" onPress={() => onShiftWeek(-7)} />
          <IconButton icon="chevron-right" size="sm" iconSize="sm" onPress={() => onShiftWeek(7)} />
        </Row>
      </Row>

      <SwipeableContainer
        onSwipeLeft={() => onShiftWeek(7)}
        onSwipeRight={() => onShiftWeek(-7)}
      >
        <Row className="px-2 pb-1">
          {t.calendar.weekdaysShort.map((weekday) => (
            <CalendarCellBox key={weekday}>
              <AppText variant="micro" weight="semibold" tone="muted" isUppercase>
                {weekday}
              </AppText>
            </CalendarCellBox>
          ))}
        </Row>

        <Row className="px-2">
          {weekDays.map((day) => (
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
      </SwipeableContainer>
    </Surface>
  );
};
