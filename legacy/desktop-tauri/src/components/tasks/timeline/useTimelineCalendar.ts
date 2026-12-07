import { useState, useMemo, useCallback } from 'react';
import { formatLunarDayBadge, startOfDayDate } from '@notoplus/tasks';
import { useTranslation } from '@/i18n';

export function getMonday(d: Date): Date {
  const date = startOfDayDate(d);
  const day = date.getDay();
  const diff = date.getDate() - day + (day === 0 ? -6 : 1);
  date.setDate(diff);
  return startOfDayDate(date);
}

const DAYS_OF_WEEK = ['SUN', 'MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT'];

export function useTimelineCalendar(showLunarCalendar: boolean) {
  const { locale, intlLocale, t } = useTranslation();
  const today = useMemo(() => startOfDayDate(new Date()), []);

  const [selectedDate, setSelectedDate] = useState<Date>(new Date(today));
  const [currentWeekStart, setCurrentWeekStart] = useState<Date>(getMonday(new Date(today)));
  const [isDatePickerOpen, setIsDatePickerOpen] = useState(false);
  const [isCalendarExpanded, setIsCalendarExpanded] = useState(false);

  const weekDays = useMemo(() => {
    const days = [];
    for (let i = 0; i < 7; i++) {
      const d = new Date(currentWeekStart);
      d.setDate(d.getDate() + i);
      days.push({
        date: d,
        dayName: DAYS_OF_WEEK[d.getDay()],
        dateNum: d.getDate(),
        isCurrentMonth: true,
      });
    }
    return days;
  }, [currentWeekStart]);

  const monthDays = useMemo(() => {
    const days = [];
    const monthStart = new Date(selectedDate);
    monthStart.setDate(1);
    const startDate = getMonday(monthStart);

    for (let i = 0; i < 42; i++) {
      const d = new Date(startDate);
      d.setDate(d.getDate() + i);
      days.push({
        date: d,
        dayName: DAYS_OF_WEEK[d.getDay()],
        dateNum: d.getDate(),
        isCurrentMonth: d.getMonth() === monthStart.getMonth(),
      });
    }
    return days;
  }, [selectedDate]);

  const currentMonthYear = useMemo(
    () => selectedDate.toLocaleDateString(intlLocale, { month: 'short', year: 'numeric' }),
    [selectedDate, intlLocale],
  );

  const formattedSelectedDate = useMemo(
    () => selectedDate.toLocaleDateString(intlLocale, { weekday: 'long', month: 'short', day: 'numeric' }),
    [selectedDate, intlLocale],
  );

  const lunarDateInfo = useMemo(() => {
    if (!showLunarCalendar) return null;
    try {
      const badge = formatLunarDayBadge(selectedDate, { locale, shouldAlwaysIncludeMonth: true });
      return `${t.tasks.lunarPrefix} ${badge}`;
    } catch (err) {
      console.error('[useTimelineCalendar] Lunar info failed:', err);
      return null;
    }
  }, [selectedDate, showLunarCalendar, locale, t.tasks.lunarPrefix]);

  const isSelected = useCallback(
    (d: Date) => d.getTime() === selectedDate.getTime(),
    [selectedDate],
  );

  const isToday = useCallback((d: Date) => d.getTime() === today.getTime(), [today]);

  const prevWeek = useCallback(() => {
    const d = new Date(currentWeekStart);
    d.setDate(d.getDate() - 7);
    setCurrentWeekStart(d);

    const s = new Date(selectedDate);
    s.setDate(s.getDate() - 7);
    setSelectedDate(s);
  }, [currentWeekStart, selectedDate]);

  const nextWeek = useCallback(() => {
    const d = new Date(currentWeekStart);
    d.setDate(d.getDate() + 7);
    setCurrentWeekStart(d);

    const s = new Date(selectedDate);
    s.setDate(s.getDate() + 7);
    setSelectedDate(s);
  }, [currentWeekStart, selectedDate]);

  const prevMonth = useCallback(() => {
    const d = new Date(currentWeekStart);
    d.setMonth(d.getMonth() - 1);
    setCurrentWeekStart(getMonday(d));

    const s = new Date(selectedDate);
    s.setMonth(s.getMonth() - 1);
    setSelectedDate(s);
  }, [currentWeekStart, selectedDate]);

  const nextMonth = useCallback(() => {
    const d = new Date(currentWeekStart);
    d.setMonth(d.getMonth() + 1);
    setCurrentWeekStart(getMonday(d));

    const s = new Date(selectedDate);
    s.setMonth(s.getMonth() + 1);
    setSelectedDate(s);
  }, [currentWeekStart, selectedDate]);

  const handleQuickAction = useCallback(
    (action: 'today' | 'tomorrow' | 'next-week' | 'next-month') => {
      const d = startOfDayDate(new Date());
      if (action === 'tomorrow') d.setDate(d.getDate() + 1);
      else if (action === 'next-week') d.setDate(d.getDate() + 7);
      else if (action === 'next-month') d.setMonth(d.getMonth() + 1);

      setSelectedDate(d);
      setCurrentWeekStart(getMonday(d));
      setIsDatePickerOpen(false);
    },
    [],
  );

  return {
    today,
    selectedDate,
    setSelectedDate,
    currentWeekStart,
    setCurrentWeekStart,
    isDatePickerOpen,
    setIsDatePickerOpen,
    isCalendarExpanded,
    setIsCalendarExpanded,
    weekDays,
    monthDays,
    currentMonthYear,
    formattedSelectedDate,
    lunarDateInfo,
    isSelected,
    isToday,
    prevWeek,
    nextWeek,
    prevMonth,
    nextMonth,
    handleQuickAction,
  };
}
