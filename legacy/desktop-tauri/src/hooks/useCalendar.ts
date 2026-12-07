import { useState, useMemo } from 'react';
import { formatLunarDayBadge, startOfDayDate } from '@notoplus/tasks';
import { useDesktopLocaleStore } from '@/i18n';

export interface CalendarDay {
  date: Date;
  isCurrentMonth: boolean;
  isToday: boolean;
  lunarText: string;
}

const MONTH_NAMES = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];

export function useCalendar() {
  const [currentDate, setCurrentDate] = useState(new Date());
  const locale = useDesktopLocaleStore((s) => s.locale);

  const currentMonth = currentDate.getMonth();
  const currentYear = currentDate.getFullYear();
  const currentMonthName = MONTH_NAMES[currentMonth];

  const calendarGrid = useMemo(() => {
    const year = currentYear;
    const month = currentMonth;
    const days: CalendarDay[] = [];

    const firstDay = new Date(year, month, 1).getDay();
    const totalDays = new Date(year, month + 1, 0).getDate();
    const prevMonthDays = new Date(year, month, 0).getDate();
    const todayMs = startOfDayDate(new Date()).getTime();

    const getSafeLunarText = (d: Date) => {
      try {
        return formatLunarDayBadge(d, { locale });
      } catch (err) {
        console.warn('[useCalendar] Lunar conversion failed:', err);
        return '';
      }
    };

    for (let i = firstDay - 1; i >= 0; i--) {
      const d = new Date(year, month - 1, prevMonthDays - i);
      days.push({
        date: d,
        isCurrentMonth: false,
        isToday: d.getTime() === todayMs,
        lunarText: getSafeLunarText(d),
      });
    }

    for (let i = 1; i <= totalDays; i++) {
      const d = new Date(year, month, i);
      days.push({
        date: d,
        isCurrentMonth: true,
        isToday: d.getTime() === todayMs,
        lunarText: getSafeLunarText(d),
      });
    }

    let nextMonthDay = 1;
    while (days.length < 42) {
      const d = new Date(year, month + 1, nextMonthDay++);
      days.push({
        date: d,
        isCurrentMonth: false,
        isToday: d.getTime() === todayMs,
        lunarText: getSafeLunarText(d),
      });
    }

    return days;
  }, [currentYear, currentMonth, locale]);

  const nextMonth = () => {
    setCurrentDate(new Date(currentYear, currentMonth + 1, 1));
  };

  const prevMonth = () => {
    setCurrentDate(new Date(currentYear, currentMonth - 1, 1));
  };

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
