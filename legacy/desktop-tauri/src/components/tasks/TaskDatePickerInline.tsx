import { Box } from '@/components/ui';
import React, { useState, useEffect, forwardRef, useImperativeHandle, useMemo } from 'react';
import { Text } from '@/components/ui/Text';
import { useCalendar } from '@/hooks/useCalendar';
import { Lunar } from 'lunar-javascript';
import {
  DatePickerMonthYearHeader,
  CalendarDayGridCell,
  type MonthOptionItem,
} from './TaskDatePickerInlineParts';

interface TaskDatePickerInlineProps {
  value?: number;
  endDate?: number;
  onChange?: (timestamp: number, endTimestamp?: number) => void;
  isLunar?: boolean;
  isMultiDay?: boolean;
}

export interface TaskDatePickerInlineRef {
  resetView: () => void;
}

const MONTH_NAMES_LIST = [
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

const WEEKDAYS = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];

export const TaskDatePickerInline = forwardRef<TaskDatePickerInlineRef, TaskDatePickerInlineProps>(
  ({ value, endDate, onChange, isLunar = false, isMultiDay = true }, ref) => {
    const [selectedDate, setSelectedDate] = useState<Date | null>(null);
    const [selectedEndDate, setSelectedEndDate] = useState<Date | null>(null);

    const {
      currentDate,
      setCurrentDate,
      currentMonth,
      currentYear,
      calendarGrid,
      nextMonth,
      prevMonth,
    } = useCalendar();

    const lunarDate = useMemo(() => Lunar.fromDate(currentDate), [currentDate]);
    const displayYear = isLunar ? lunarDate.getYear() : currentYear;
    const lunarMonthIndex = Math.abs(lunarDate.getMonth()) - 1;

    const [isMonthOpen, setIsMonthOpen] = useState(false);
    const [isYearOpen, setIsYearOpen] = useState(false);
    const [yearRangeStart, setYearRangeStart] = useState(() => Math.floor(displayYear / 12) * 12);
    const [monthPopoverYear, setMonthPopoverYear] = useState(displayYear);

    useEffect(() => {
      if (isYearOpen) setYearRangeStart(Math.floor(displayYear / 12) * 12);
    }, [isYearOpen, displayYear]);

    useEffect(() => {
      if (isMonthOpen) setMonthPopoverYear(displayYear);
    }, [isMonthOpen, displayYear]);

    useEffect(() => {
      if (value) {
        const d = new Date(value);
        setSelectedDate(new Date(d.getFullYear(), d.getMonth(), d.getDate()));
        setCurrentDate(new Date(d.getFullYear(), d.getMonth(), 1));
      } else {
        setSelectedDate(null);
        setCurrentDate(new Date());
      }

      if (endDate && isMultiDay) {
        const ed = new Date(endDate);
        setSelectedEndDate(new Date(ed.getFullYear(), ed.getMonth(), ed.getDate()));
      } else {
        setSelectedEndDate(null);
      }
    }, [value, endDate, isMultiDay, setCurrentDate]);

    useImperativeHandle(ref, () => ({
      resetView: () => undefined,
    }));

    const monthOptions = useMemo<MonthOptionItem[]>(() => {
      if (isLunar) {
        return Array.from({ length: 12 }, (_, i) => ({
          value: i,
          label: `Month ${i + 1}`,
          short: `Month ${i + 1}`,
        }));
      }
      return MONTH_NAMES_LIST.map((m, idx) => ({
        value: idx,
        label: m,
        short: m.substring(0, 3),
      }));
    }, [isLunar]);

    const handleSelectDate = (date: Date) => {
      const clickedMs = date.getTime();
      if (!isMultiDay || !selectedDate || selectedEndDate) {
        setSelectedDate(date);
        setSelectedEndDate(null);
        onChange?.(clickedMs, undefined);
        return;
      }

      const currentStartMs = selectedDate.getTime();
      if (clickedMs <= currentStartMs) {
        setSelectedDate(date);
        setSelectedEndDate(null);
        onChange?.(clickedMs, undefined);
        return;
      }

      setSelectedEndDate(date);
      onChange?.(currentStartMs, clickedMs);
    };

    return (
      <Box className="w-full" style={{ minWidth: 280 }}>
        <Box className="flex flex-col">
          <DatePickerMonthYearHeader
            isLunar={isLunar}
            lunarMonthIndex={lunarMonthIndex}
            currentMonth={currentMonth}
            displayYear={displayYear}
            monthOptions={monthOptions}
            isMonthOpen={isMonthOpen}
            onMonthOpenChange={setIsMonthOpen}
            isYearOpen={isYearOpen}
            onYearOpenChange={setIsYearOpen}
            monthPopoverYear={monthPopoverYear}
            onMonthPopoverYearChange={setMonthPopoverYear}
            yearRangeStart={yearRangeStart}
            onYearRangeStartChange={setYearRangeStart}
            onPrevMonth={prevMonth}
            onNextMonth={nextMonth}
            onSelectCalendarDate={setCurrentDate}
          />

          <Box className="grid grid-cols-7 mb-2 shrink-0">
            {WEEKDAYS.map((day) => (
              <Text as="span" key={day} className="text-center text-xs font-medium text-muted-foreground">
                {day}
              </Text>
            ))}
          </Box>

          <Box className="grid grid-cols-7 gap-y-2 shrink-0">
            {calendarGrid.map((day) => (
              <CalendarDayGridCell
                key={day.date.toISOString()}
                day={day}
                selectedDate={selectedDate}
                selectedEndDate={selectedEndDate}
                onSelectDate={handleSelectDate}
              />
            ))}
          </Box>
        </Box>
      </Box>
    );
  },
);
TaskDatePickerInline.displayName = 'TaskDatePickerInline';
