import { useMemo, useState } from 'react';
import { Lunar } from 'lunar-javascript';
import type { AppLocale } from '@notoplus/core';
import {
  formatLunarDayBadge,
  isSameLocalDay,
  startOfDayDate,
  toLocalDateKey,
} from '@notoplus/tasks';
import { useMobileLocale, useMobileLocaleStore } from '@/i18n';

export interface CalendarDay {
  date: Date;
  dateKey: string;
  isCurrentMonth: boolean;
  isToday: boolean;
  lunarText: string;
  isSpecialLunar: boolean;
}

export function getLunarDisplayText(date: Date, explicitLocale?: AppLocale): string {
  const locale = explicitLocale ?? useMobileLocaleStore.getState().locale;
  return formatLunarDayBadge(date, { locale, shouldAlwaysIncludeMonth: true });
}

function formatGridLunarCell(
  date: Date,
  locale: AppLocale,
): { lunarText: string; isSpecialLunar: boolean } {
  const lunar = Lunar.fromDate(date);
  const day = lunar.getDay();
  return {
    lunarText: formatLunarDayBadge(date, { locale, shouldAlwaysIncludeMonth: false }),
    isSpecialLunar: day === 1 || day === 15,
  };
}

function buildCalendarDay(
  date: Date,
  isCurrentMonth: boolean,
  todayDate: Date,
  locale: AppLocale,
): CalendarDay {
  const { lunarText, isSpecialLunar } = formatGridLunarCell(date, locale);
  return {
    date,
    dateKey: toLocalDateKey(date),
    isCurrentMonth,
    isToday: isSameLocalDay(date, todayDate),
    lunarText,
    isSpecialLunar,
  };
}

export function useCalendar(initialDate?: Date) {
  const { locale, t } = useMobileLocale();
  const [currentDate, setCurrentDate] = useState<Date>(
    () => initialDate ?? startOfDayDate(new Date()),
  );

  const currentMonth = currentDate.getMonth();
  const currentYear = currentDate.getFullYear();
  const currentMonthName = t.calendar.months[currentMonth] ?? t.calendar.months[0];

  const calendarGrid = useMemo(() => {
    const todayDate = startOfDayDate(new Date());
    const firstWeekday = new Date(currentYear, currentMonth, 1).getDay();
    const totalDays = new Date(currentYear, currentMonth + 1, 0).getDate();
    const prevMonthTotal = new Date(currentYear, currentMonth, 0).getDate();
    const days: CalendarDay[] = [];

    for (let i = firstWeekday - 1; i >= 0; i -= 1) {
      days.push(
        buildCalendarDay(
          new Date(currentYear, currentMonth - 1, prevMonthTotal - i),
          false,
          todayDate,
          locale,
        ),
      );
    }
    for (let dayNum = 1; dayNum <= totalDays; dayNum += 1) {
      days.push(
        buildCalendarDay(new Date(currentYear, currentMonth, dayNum), true, todayDate, locale),
      );
    }
    let nextMonthDay = 1;
    while (days.length < 42) {
      days.push(
        buildCalendarDay(
          new Date(currentYear, currentMonth + 1, nextMonthDay),
          false,
          todayDate,
          locale,
        ),
      );
      nextMonthDay += 1;
    }
    return days;
  }, [currentYear, currentMonth, locale]);

  const nextMonth = () => setCurrentDate(new Date(currentYear, currentMonth + 1, 1));
  const prevMonth = () => setCurrentDate(new Date(currentYear, currentMonth - 1, 1));

  return {
    currentDate,
    setCurrentDate,
    currentMonth,
    currentYear,
    currentMonthName,
    calendarGrid,
    nextMonth,
    prevMonth,
  };
}
