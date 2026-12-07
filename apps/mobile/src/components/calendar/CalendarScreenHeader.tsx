import React from 'react';
import { addDays, startOfDayDate } from '@notoplus/tasks';
import { AppIcon, AppText, Row, Surface } from '@/components/ui';
import { MobileTaskToolbar } from '@/components/tasks/MobileTaskToolbar';
import { getLunarDisplayText } from '@/hooks/useCalendar';
import { useMobileLocale } from '@/i18n';
import { CalendarWeekStrip } from './CalendarWeekStrip';

export interface CalendarScreenHeaderProps {
  selectedDate: Date;
  selectedDayStart: number;
  dayHeader: string;
  taskDateKeys: Set<string>;
  showLunarCalendar: boolean;
  onSelectDate: (date: Date) => void;
  onEnterSelectMode: () => void;
}

export const CalendarScreenHeader: React.FC<CalendarScreenHeaderProps> = ({
  selectedDate,
  selectedDayStart,
  dayHeader,
  taskDateKeys,
  showLunarCalendar,
  onSelectDate,
  onEnterSelectMode,
}) => {
  const { locale, t } = useMobileLocale();

  return (
    <>
      <Surface variant="transparent" radius="none" className="px-4 pt-3 pb-1.5">
        <Row justify="between" gap="sm">
          <AppText variant="title" weight="bold" numberOfLines={1} isFlex>
            {t.calendar.title}
          </AppText>
          <MobileTaskToolbar scope="calendar" onEnterSelectMode={onEnterSelectMode} />
        </Row>
      </Surface>

      <CalendarWeekStrip
        selectedDate={selectedDate}
        taskDateKeys={taskDateKeys}
        showLunar={showLunarCalendar}
        onSelectDate={onSelectDate}
        onJumpToday={() => onSelectDate(startOfDayDate(new Date()))}
        onShiftWeek={(delta) => onSelectDate(startOfDayDate(addDays(selectedDayStart, delta)))}
      />

      <Surface variant="transparent" radius="none" className="px-4 py-2">
        <Row justify="between">
          <AppText variant="subheading" weight="semibold">
            {dayHeader}
          </AppText>
          {showLunarCalendar ? (
            <Row gap="xs">
              <AppIcon name="moon" size="2xs" tone="primary" />
              <AppText variant="caption" tone="primary">
                {`${getLunarDisplayText(selectedDate, locale)} (${t.calendar.lunarShortSuffix})`}
              </AppText>
            </Row>
          ) : null}
        </Row>
      </Surface>
    </>
  );
};
