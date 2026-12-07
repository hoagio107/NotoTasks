import { IconChevronLeft, IconChevronRight } from '@tabler/icons-react';
import { Box } from '@/components/ui';
import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { ActionArea } from '@/components/ui/ActionArea';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import { Lunar } from 'lunar-javascript';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';

const TRIGGER_HEADER_BTN_CLASS =
  'h-9 px-2 text-foreground text-lg font-semibold hover:bg-muted data-[state=open]:bg-accent data-[state=open]:text-accent-foreground active:scale-95';
const STEP_OUTLINE_BTN_CLASS =
  'h-7 w-7 bg-transparent p-0 opacity-50 hover:opacity-100 active:scale-95';
const GRID_ACTIVE_ITEM_CLASS =
  'bg-primary text-primary-foreground hover:bg-primary hover:text-primary-foreground focus:bg-primary focus:text-primary-foreground';

export interface MonthOptionItem {
  value: number;
  label: string;
  short: string;
}

export function isSameCalendarDate(d1: Date, d2: Date | null): boolean {
  if (!d2) return false;
  return (
    d1.getFullYear() === d2.getFullYear() &&
    d1.getMonth() === d2.getMonth() &&
    d1.getDate() === d2.getDate()
  );
}

interface DatePickerMonthYearHeaderProps {
  isLunar: boolean;
  lunarMonthIndex: number;
  currentMonth: number;
  displayYear: number;
  monthOptions: MonthOptionItem[];
  isMonthOpen: boolean;
  onMonthOpenChange: (open: boolean) => void;
  isYearOpen: boolean;
  onYearOpenChange: (open: boolean) => void;
  monthPopoverYear: number;
  onMonthPopoverYearChange: React.Dispatch<React.SetStateAction<number>>;
  yearRangeStart: number;
  onYearRangeStartChange: React.Dispatch<React.SetStateAction<number>>;
  onPrevMonth: () => void;
  onNextMonth: () => void;
  onSelectCalendarDate: (date: Date) => void;
}

export function DatePickerMonthYearHeader({
  isLunar,
  lunarMonthIndex,
  currentMonth,
  displayYear,
  monthOptions,
  isMonthOpen,
  onMonthOpenChange,
  isYearOpen,
  onYearOpenChange,
  monthPopoverYear,
  onMonthPopoverYearChange,
  yearRangeStart,
  onYearRangeStartChange,
  onPrevMonth,
  onNextMonth,
  onSelectCalendarDate,
}: DatePickerMonthYearHeaderProps) {
  const activeMonthIndex = isLunar ? lunarMonthIndex : currentMonth;

  const selectMonthOption = (optValue: number) => {
    if (isLunar) {
      const solar = Lunar.fromYmd(monthPopoverYear, optValue + 1, 1).getSolar();
      onSelectCalendarDate(new Date(solar.getYear(), solar.getMonth() - 1, solar.getDay()));
    } else {
      onSelectCalendarDate(new Date(monthPopoverYear, optValue, 1));
    }
    onMonthOpenChange(false);
  };

  const selectYearOption = (year: number) => {
    if (isLunar) {
      const solar = Lunar.fromYmd(year, lunarMonthIndex + 1, 1).getSolar();
      onSelectCalendarDate(new Date(solar.getYear(), solar.getMonth() - 1, solar.getDay()));
    } else {
      onSelectCalendarDate(new Date(year, currentMonth, 1));
    }
    onYearOpenChange(false);
  };

  return (
    <Flex className="mb-4 shrink-0" align="center" justify="between">
      <Button variant="secondary" size="sm" className="text-muted-foreground shrink-0 h-9" onClick={onPrevMonth}>
        <IconChevronLeft className="w-5 h-5" />
      </Button>

      <Flex align="center" gap="xs" className="flex-1 justify-center relative">
        <Popover open={isMonthOpen} onOpenChange={onMonthOpenChange}>
          <PopoverTrigger asChild>
            <Button variant="ghost" className={TRIGGER_HEADER_BTN_CLASS}>
              {monthOptions[activeMonthIndex]?.short}
            </Button>
          </PopoverTrigger>
          <PopoverContent className="w-64 p-3" align="center" onCloseAutoFocus={(e) => e.preventDefault()}>
            <Flex align="center" justify="between" className="mb-4">
              <Button variant="outline" className={STEP_OUTLINE_BTN_CLASS} onClick={() => onMonthPopoverYearChange((p) => p - 1)}>
                <IconChevronLeft className="h-4 w-4" />
              </Button>
              <div
                className="text-sm font-medium hover:bg-accent hover:text-accent-foreground active:scale-95 px-2 py-1 rounded-md cursor-pointer transition-colors"
                onClick={() => {
                  onMonthOpenChange(false);
                  onYearOpenChange(true);
                }}
              >
                {monthPopoverYear}
              </div>
              <Button variant="outline" className={STEP_OUTLINE_BTN_CLASS} onClick={() => onMonthPopoverYearChange((p) => p + 1)}>
                <IconChevronRight className="h-4 w-4" />
              </Button>
            </Flex>
            <div className="grid grid-cols-3 gap-1">
              {monthOptions.map((opt) => {
                const isSelected = monthPopoverYear === displayYear && activeMonthIndex === opt.value;
                return (
                  <Button
                    key={opt.value}
                    variant="ghost"
                    className={cn('h-9 w-full text-sm font-normal', isSelected && GRID_ACTIVE_ITEM_CLASS)}
                    onClick={() => selectMonthOption(opt.value)}
                  >
                    {opt.short}
                  </Button>
                );
              })}
            </div>
          </PopoverContent>
        </Popover>

        <Text className="text-foreground text-lg font-semibold -mx-1 mb-0.5 pointer-events-none">,</Text>

        <Popover open={isYearOpen} onOpenChange={onYearOpenChange}>
          <PopoverTrigger asChild>
            <Button variant="ghost" className={TRIGGER_HEADER_BTN_CLASS}>
              {displayYear}
            </Button>
          </PopoverTrigger>
          <PopoverContent className="w-64 p-3" align="center" onCloseAutoFocus={(e) => e.preventDefault()}>
            <Flex align="center" justify="between" className="mb-4">
              <Button variant="outline" className={STEP_OUTLINE_BTN_CLASS} onClick={() => onYearRangeStartChange((p) => p - 12)}>
                <IconChevronLeft className="h-4 w-4" />
              </Button>
              <div className="text-sm font-medium">
                {yearRangeStart} - {yearRangeStart + 11}
              </div>
              <Button variant="outline" className={STEP_OUTLINE_BTN_CLASS} onClick={() => onYearRangeStartChange((p) => p + 12)}>
                <IconChevronRight className="h-4 w-4" />
              </Button>
            </Flex>
            <div className="grid grid-cols-3 gap-1">
              {Array.from({ length: 12 }, (_, i) => yearRangeStart + i).map((year) => (
                <Button
                  key={year}
                  variant="ghost"
                  className={cn('h-9 w-full text-sm font-normal', year === displayYear && GRID_ACTIVE_ITEM_CLASS)}
                  onClick={() => selectYearOption(year)}
                >
                  {year}
                </Button>
              ))}
            </div>
          </PopoverContent>
        </Popover>
      </Flex>

      <Button variant="secondary" size="sm" className="text-muted-foreground shrink-0 h-9" onClick={onNextMonth}>
        <IconChevronRight className="w-5 h-5" />
      </Button>
    </Flex>
  );
}

export interface CalendarGridDayData {
  date: Date;
  isToday: boolean;
  isCurrentMonth: boolean;
  lunarText: string;
}

function getDayCellButtonClass(isSelected: boolean, day: CalendarGridDayData): string {
  if (isSelected) return 'bg-primary text-primary-foreground shadow-sm';
  if (day.isToday) {
    return 'bg-muted text-foreground font-bold hover:bg-muted/80 dark:bg-blue-500/20 dark:text-blue-300 dark:ring-1 dark:ring-inset dark:ring-blue-400/60 dark:hover:bg-blue-500/30 dark:hover:text-blue-200';
  }
  if (day.isCurrentMonth) return 'text-foreground hover:bg-muted dark:hover:bg-white/10';
  return 'text-muted-foreground hover:bg-muted dark:hover:bg-white/10';
}

function getDayCellLunarClass(isSelected: boolean, day: CalendarGridDayData): string {
  if (isSelected) return 'text-primary-foreground/80';
  if (day.isToday) return 'text-current';
  if (day.lunarText.includes('/')) return 'text-foreground';
  return '';
}

export function CalendarDayGridCell({
  day,
  selectedDate,
  selectedEndDate,
  onSelectDate,
}: {
  day: CalendarGridDayData;
  selectedDate: Date | null;
  selectedEndDate: Date | null;
  onSelectDate: (date: Date) => void;
}) {
  const isSelectedStart = isSameCalendarDate(day.date, selectedDate);
  const isSelectedEnd = isSameCalendarDate(day.date, selectedEndDate);
  const isSelected = isSelectedStart || isSelectedEnd;
  const hasDistinctRange = Boolean(
    selectedDate && selectedEndDate && !isSameCalendarDate(selectedDate, selectedEndDate),
  );

  let isBetween = false;
  if (selectedDate && selectedEndDate) {
    const startStripped = new Date(
      selectedDate.getFullYear(),
      selectedDate.getMonth(),
      selectedDate.getDate(),
    );
    const endStripped = new Date(
      selectedEndDate.getFullYear(),
      selectedEndDate.getMonth(),
      selectedEndDate.getDate(),
    );
    isBetween = day.date > startStripped && day.date < endStripped;
  }

  return (
    <Box className="w-full h-10 flex items-center justify-center relative">
      {isBetween && <Box className="absolute inset-0 bg-muted dark:bg-white/10" />}
      {isSelectedStart && hasDistinctRange && (
        <Box className="absolute inset-y-0 right-0 left-1/2 bg-muted dark:bg-white/10" />
      )}
      {isSelectedEnd && hasDistinctRange && (
        <Box className="absolute inset-y-0 left-0 right-1/2 bg-muted dark:bg-white/10" />
      )}

      <ActionArea
        className={cn(
          'w-10 h-10 rounded-md flex flex-col items-center justify-center transition-colors mx-auto relative z-10',
          getDayCellButtonClass(isSelected, day),
        )}
        onClick={() => onSelectDate(day.date)}
      >
        <Text
          className="leading-none mb-0.5 text-current"
          size="sm"
          weight={day.isToday && !isSelected ? 'bold' : 'medium'}
        >
          {day.date.getDate()}
        </Text>
        <Text className={cn('text-xs leading-none opacity-80', getDayCellLunarClass(isSelected, day))}>
          {day.lunarText}
        </Text>
      </ActionArea>
    </Box>
  );
}
