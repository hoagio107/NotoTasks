import React from 'react';
import {
  MS_PER_DAY,
  startOfDay,
  startOfDayDate,
} from '@notoplus/tasks';
import {
  AppSwitch,
  AppText,
  IconButton,
  ListItem,
  Row,
  Stack,
  type AppIconName,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';
import { TaskDatePickerInline } from './TaskDatePickerInline';

export interface MainDateTimeContentProps {
  draftStart?: number;
  draftEnd?: number;
  isMultiDay: boolean;
  isLunar: boolean;
  onToggleMultiDay: (enabled: boolean) => void;
  onSelectShortcut: (ts: number) => void;
  onPickCalendarDate: (ts: number | undefined) => void;
}

function computeNextMonthStartMs(): number {
  const d = startOfDayDate(new Date());
  d.setMonth(d.getMonth() + 1);
  d.setDate(1);
  return d.getTime();
}

export const MainDateTimeContent: React.FC<MainDateTimeContentProps> = ({
  draftStart,
  draftEnd,
  isMultiDay,
  isLunar,
  onToggleMultiDay,
  onSelectShortcut,
  onPickCalendarDate,
}) => {
  const t = useAppStrings();
  const todayStart = startOfDay(Date.now());
  const shortcuts: ReadonlyArray<{ id: string; icon: AppIconName; label: string; ts: number }> = [
    { id: 'today', icon: 'sun', label: t.datePicker.shortcutToday, ts: todayStart },
    { id: 'tomorrow', icon: 'sunrise', label: t.datePicker.shortcutTomorrow, ts: todayStart + MS_PER_DAY },
    { id: 'next_week', icon: 'calendar-days', label: t.datePicker.shortcutNextWeek, ts: todayStart + 7 * MS_PER_DAY },
    { id: 'next_month', icon: 'moon', label: t.datePicker.shortcutNextMonth, ts: computeNextMonthStartMs() },
  ];

  return (
    <Stack gap="md" className="p-4">
      <Row justify="around">
        {shortcuts.map((sc) => {
          const isSelected = draftStart !== undefined && startOfDay(draftStart) === sc.ts;
          return (
            <Stack key={sc.id} gap="xs" className="items-center">
              <IconButton
                icon={sc.icon}
                size="md"
                iconSize="sm"
                shape="circle"
                variant={isSelected ? 'softPrimary' : 'secondary'}
                tone={isSelected ? 'primary' : 'muted'}
                accessibilityLabel={sc.label}
                onPress={() => onSelectShortcut(sc.ts)}
              />
              <AppText variant="micro" tone={isSelected ? 'primary' : 'muted'}>
                {sc.label}
              </AppText>
            </Stack>
          );
        })}
      </Row>

      <TaskDatePickerInline
        selectedDate={draftStart}
        selectedEndDate={isMultiDay ? draftEnd : undefined}
        isLunar={isLunar}
        onSelectDate={onPickCalendarDate}
      />

      <ListItem
        title={t.datePicker.multidayLabel}
        leftIcon="calendar-days"
        className="px-0"
        rightNode={<AppSwitch value={isMultiDay} onValueChange={onToggleMultiDay} />}
      />
    </Stack>
  );
};
