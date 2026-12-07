import React, { useMemo, useState } from 'react';
import { Lunar } from 'lunar-javascript';
import { preserveTimeOfDay, startOfDay, toLocalDateKey } from '@notoplus/tasks';
import {
  AppButton,
  AppText,
  CalendarCellBox,
  CalendarRangeCell,
  GridOptionTile,
  IconButton,
  Row,
  Stack,
  Surface,
  type CalendarRangePosition,
} from '@/components/ui';
import { useCalendar } from '@/hooks/useCalendar';
import { useAppStrings } from '@/i18n';

export interface TaskDatePickerInlineProps {
  selectedDate?: number;
  selectedEndDate?: number;
  isLunar?: boolean;
  onSelectDate: (timestamp: number | undefined) => void;
}

type GridViewMode = 'days' | 'months' | 'years';

function computeRangePosition(
  dayTs: number,
  startDay: number | null,
  endDay: number | null,
): CalendarRangePosition {
  if (startDay === null || endDay === null || startDay === endDay) return 'none';
  if (dayTs === startDay) return 'start';
  if (dayTs === endDay) return 'end';
  if (dayTs > startDay && dayTs < endDay) return 'middle';
  return 'none';
}

interface MonthYearPickerGridProps {
  mode: 'months' | 'years';
  displayYear: number;
  activeMonthIndex: number;
  pickerYear: number;
  yearRangeStart: number;
  onStepPickerYear: (delta: number) => void;
  onStepYearRange: (delta: number) => void;
  onOpenYears: () => void;
  onSelectMonth: (monthIdx: number) => void;
  onSelectYear: (year: number) => void;
}

const MonthYearPickerGrid: React.FC<MonthYearPickerGridProps> = ({
  mode,
  displayYear,
  activeMonthIndex,
  pickerYear,
  yearRangeStart,
  onStepPickerYear,
  onStepYearRange,
  onOpenYears,
  onSelectMonth,
  onSelectYear,
}) => {
  const t = useAppStrings();
  const years = useMemo(
    () => Array.from({ length: 12 }, (_, idx) => yearRangeStart + idx),
    [yearRangeStart],
  );

  if (mode === 'months') {
    return (
      <Stack gap="sm">
        <Row justify="between">
          <IconButton icon="chevron-left" size="xs" iconSize="sm" onPress={() => onStepPickerYear(-1)} />
          <AppButton label={String(pickerYear)} variant="ghost" size="xs" onPress={onOpenYears} />
          <IconButton icon="chevron-right" size="xs" iconSize="sm" onPress={() => onStepPickerYear(1)} />
        </Row>
        <Row isWrap>
          {t.calendar.monthsShort.map((label, idx) => (
            <GridOptionTile
              key={label}
              columns={3}
              label={label}
              isSelected={pickerYear === displayYear && activeMonthIndex === idx}
              onPress={() => onSelectMonth(idx)}
            />
          ))}
        </Row>
      </Stack>
    );
  }

  return (
    <Stack gap="sm">
      <Row justify="between">
        <IconButton icon="chevron-left" size="xs" iconSize="sm" onPress={() => onStepYearRange(-12)} />
        <AppText variant="label" weight="semibold">
          {`${yearRangeStart} – ${yearRangeStart + 11}`}
        </AppText>
        <IconButton icon="chevron-right" size="xs" iconSize="sm" onPress={() => onStepYearRange(12)} />
      </Row>
      <Row isWrap>
        {years.map((year) => (
          <GridOptionTile
            key={year}
            columns={3}
            label={String(year)}
            isSelected={year === displayYear}
            onPress={() => onSelectYear(year)}
          />
        ))}
      </Row>
    </Stack>
  );
};

export const TaskDatePickerInline: React.FC<TaskDatePickerInlineProps> = ({
  selectedDate,
  selectedEndDate,
  isLunar = false,
  onSelectDate,
}) => {
  const t = useAppStrings();
  const {
    currentDate,
    setCurrentDate,
    currentMonth,
    currentYear,
    calendarGrid,
    nextMonth,
    prevMonth,
  } = useCalendar(selectedDate ? new Date(selectedDate) : undefined);

  const [gridMode, setGridMode] = useState<GridViewMode>('days');
  const midMonthDate = useMemo(() => new Date(currentYear, currentMonth, 15), [currentYear, currentMonth]);
  const lunarRef = useMemo(() => Lunar.fromDate(midMonthDate), [midMonthDate]);
  const displayYear = isLunar ? lunarRef.getYear() : currentYear;
  const activeMonthIndex = isLunar ? Math.max(0, Math.abs(lunarRef.getMonth()) - 1) : currentMonth;
  const monthLabel = t.calendar.monthsShort[activeMonthIndex] ?? t.calendar.monthsShort[0];

  const [pickerYear, setPickerYear] = useState<number>(displayYear);
  const [yearRangeStart, setYearRangeStart] = useState<number>(Math.floor(displayYear / 12) * 12);

  const selectedStartKey = selectedDate ? toLocalDateKey(selectedDate) : null;
  const selectedEndKey = selectedEndDate ? toLocalDateKey(selectedEndDate) : null;
  const startDayMs = selectedDate !== undefined ? startOfDay(selectedDate) : null;
  const endDayMs = selectedEndDate !== undefined ? startOfDay(selectedEndDate) : null;

  const handleToggleMonths = () => {
    setPickerYear(displayYear);
    setGridMode((prev) => (prev === 'months' ? 'days' : 'months'));
  };

  const handleToggleYears = () => {
    setYearRangeStart(Math.floor(displayYear / 12) * 12);
    setGridMode((prev) => (prev === 'years' ? 'days' : 'years'));
  };

  const handleJumpToMonthYear = (targetYear: number, targetMonthIdx: number) => {
    if (isLunar) {
      try {
        const solar = Lunar.fromYmd(targetYear, targetMonthIdx + 1, 1).getSolar();
        setCurrentDate(new Date(solar.getYear(), solar.getMonth() - 1, solar.getDay()));
      } catch {
        setCurrentDate(new Date(targetYear, targetMonthIdx, 1));
      }
    } else {
      setCurrentDate(new Date(targetYear, targetMonthIdx, 1));
    }
    setGridMode('days');
  };

  const handlePickDay = (pickedDate: Date) => {
    const nextTs = selectedDate
      ? preserveTimeOfDay(pickedDate.getTime(), selectedDate)
      : pickedDate.getTime();
    onSelectDate(nextTs);
  };

  return (
    <Surface variant="card" radius="lg" padding="md" className="gap-3">
      <Row justify="between">
        <IconButton
          icon="chevron-left"
          variant="secondary"
          size="xs"
          iconSize="sm"
          shape="rounded"
          onPress={prevMonth}
        />
        <Row gap="xs">
          <AppButton
            label={monthLabel}
            variant={gridMode === 'months' ? 'softPrimary' : 'ghost'}
            size="xs"
            onPress={handleToggleMonths}
          />
          <AppButton
            label={String(displayYear)}
            variant={gridMode === 'years' ? 'softPrimary' : 'ghost'}
            size="xs"
            onPress={handleToggleYears}
          />
        </Row>
        <IconButton
          icon="chevron-right"
          variant="secondary"
          size="xs"
          iconSize="sm"
          shape="rounded"
          onPress={nextMonth}
        />
      </Row>

      {gridMode === 'days' ? (
        <Stack gap="xs">
          <Row>
            {t.calendar.weekdaysShort.map((weekday) => (
              <CalendarCellBox key={weekday}>
                <AppText variant="micro" weight="semibold" tone="muted">
                  {weekday}
                </AppText>
              </CalendarCellBox>
            ))}
          </Row>
          <Row isWrap align="start">
            {calendarGrid.map((day) => {
              const isSelected = day.dateKey === selectedStartKey || day.dateKey === selectedEndKey;
              const rangePos = computeRangePosition(day.date.getTime(), startDayMs, endDayMs);
              return (
                <CalendarRangeCell
                  key={`${currentDate.getFullYear()}-${currentDate.getMonth()}-${day.dateKey}`}
                  dayNumber={day.date.getDate()}
                  lunarText={day.lunarText}
                  isSelected={isSelected}
                  isToday={day.isToday}
                  isCurrentMonth={day.isCurrentMonth}
                  isSpecialLunar={day.isSpecialLunar}
                  rangePosition={rangePos}
                  onPress={() => handlePickDay(day.date)}
                />
              );
            })}
          </Row>
        </Stack>
      ) : (
        <MonthYearPickerGrid
          mode={gridMode}
          displayYear={displayYear}
          activeMonthIndex={activeMonthIndex}
          pickerYear={pickerYear}
          yearRangeStart={yearRangeStart}
          onStepPickerYear={(delta) => setPickerYear((prev) => prev + delta)}
          onStepYearRange={(delta) => setYearRangeStart((prev) => prev + delta)}
          onOpenYears={handleToggleYears}
          onSelectMonth={(monthIdx) => handleJumpToMonthYear(pickerYear, monthIdx)}
          onSelectYear={(year) => handleJumpToMonthYear(year, activeMonthIndex)}
        />
      )}
    </Surface>
  );
};
