import React from 'react';
import { generateId } from '@notoplus/core';
import type { RepeatConfig } from '@notoplus/tasks';
import {
  AppButton,
  AppText,
  Chip,
  Divider,
  GridOptionTile,
  IconButton,
  NumberStepper,
  Row,
  SegmentedControl,
  Stack,
} from '@/components/ui';
import { TaskDatePickerInline } from '@/components/tasks/TaskDatePickerInline';
import { useAppStrings } from '@/i18n';

export { YearRuleSection, type YearRuleSectionProps } from './YearRuleSection';

const WEEKDAY_INDICES = [0, 1, 2, 3, 4, 5, 6] as const;
const SOLAR_MONTH_DAYS = Array.from({ length: 31 }, (_, i) => i + 1);
const LUNAR_MONTH_DAYS = Array.from({ length: 30 }, (_, i) => i + 1);
const POSITION_KEYS = [1, 2, 3, 4, 5, -1] as const;

export interface WeekRuleSectionProps {
  selectedWeekDays: number[];
  onChange: (days: number[]) => void;
}

export const WeekRuleSection: React.FC<WeekRuleSectionProps> = ({ selectedWeekDays, onChange }) => {
  const t = useAppStrings();
  const toggleDay = (day: number) => {
    const hasDay = selectedWeekDays.includes(day);
    if (hasDay && selectedWeekDays.length > 1) {
      onChange(selectedWeekDays.filter((d) => d !== day));
    } else if (!hasDay) {
      onChange([...selectedWeekDays, day].sort((a, b) => a - b));
    }
  };

  return (
    <Row isWrap>
      {WEEKDAY_INDICES.map((dayIdx) => (
        <GridOptionTile
          key={dayIdx}
          columns={7}
          label={t.calendar.weekdaysShort[dayIdx] ?? String(dayIdx)}
          isSelected={selectedWeekDays.includes(dayIdx)}
          onPress={() => toggleDay(dayIdx)}
        />
      ))}
    </Row>
  );
};

export interface MonthRuleSectionProps {
  config: RepeatConfig;
  onPatch: (patch: Partial<RepeatConfig>) => void;
}

export const MonthRuleSection: React.FC<MonthRuleSectionProps> = ({ config, onPatch }) => {
  const t = useAppStrings();
  const mode = config.monthRepeatMode ?? 'each';
  const monthDays = config.selectedMonthDays?.length ? config.selectedMonthDays : [1];
  const onTheRows = config.monthOnTheRows?.length
    ? config.monthOnTheRows
    : [{ id: generateId(), position: 1, day: 1 }];

  const toggleMonthDay = (day: number) => {
    const hasDay = monthDays.includes(day);
    const next =
      hasDay && monthDays.length > 1
        ? monthDays.filter((d) => d !== day)
        : hasDay
          ? monthDays
          : [...monthDays, day].sort((a, b) => a - b);
    onPatch({ selectedMonthDays: next });
  };

  const updateRow = (id: string, patch: Partial<{ position: number; day: number }>) => {
    onPatch({
      monthRepeatMode: 'on_the',
      monthOnTheRows: onTheRows.map((r) => (r.id === id ? { ...r, ...patch } : r)),
    });
  };

  return (
    <Stack gap="sm">
      <SegmentedControl
        value={mode}
        onChange={(nextMode) => onPatch({ monthRepeatMode: nextMode })}
        options={[
          { id: 'each', label: t.repeat.monthModeEach },
          { id: 'on_the', label: t.repeat.monthModeOnThe },
        ]}
      />
      {mode === 'each' ? (
        <Stack gap="xs">
          <AppText variant="caption" tone="muted">
            {t.repeat.daysOfMonthLabel}
          </AppText>
          <Row isWrap>
            {(config.calendarType === 'lunar' ? LUNAR_MONTH_DAYS : SOLAR_MONTH_DAYS).map((d) => (
              <GridOptionTile
                key={d}
                columns={7}
                label={String(d)}
                isSelected={monthDays.includes(d)}
                onPress={() => toggleMonthDay(d)}
              />
            ))}
          </Row>
        </Stack>
      ) : (
        <Stack gap="sm">
          <AppText variant="caption" tone="muted">
            {t.repeat.specificRulesLabel}
          </AppText>
          {onTheRows.map((row, idx) => (
            <Stack key={row.id} gap="xs">
              {idx > 0 ? <Divider /> : null}
              <Row justify="between">
                <Row isWrap gap="xs" isFlex>
                  {POSITION_KEYS.map((pos) => (
                    <Chip
                      key={pos}
                      label={t.repeat.positions[String(pos)] ?? String(pos)}
                      isSelected={row.position === pos}
                      onPress={() => updateRow(row.id, { position: pos })}
                    />
                  ))}
                </Row>
                {onTheRows.length > 1 ? (
                  <IconButton
                    icon="trash"
                    size="xs"
                    iconSize="xs"
                    tone="destructive"
                    onPress={() =>
                      onPatch({ monthOnTheRows: onTheRows.filter((r) => r.id !== row.id) })
                    }
                  />
                ) : null}
              </Row>
              <Row isWrap gap="xs">
                {WEEKDAY_INDICES.map((dayIdx) => (
                  <Chip
                    key={dayIdx}
                    label={t.calendar.weekdaysShort[dayIdx] ?? String(dayIdx)}
                    isSelected={row.day === dayIdx}
                    onPress={() => updateRow(row.id, { day: dayIdx })}
                  />
                ))}
              </Row>
            </Stack>
          ))}
          <AppButton
            label={t.repeat.addRuleAction}
            icon="plus"
            variant="ghost"
            size="xs"
            onPress={() =>
              onPatch({
                monthRepeatMode: 'on_the',
                monthOnTheRows: [...onTheRows, { id: generateId(), position: 1, day: 1 }],
              })
            }
          />
        </Stack>
      )}
    </Stack>
  );
};

export interface RepeatEndSectionProps {
  config: RepeatConfig;
  onPatch: (patch: Partial<RepeatConfig>) => void;
}

export const RepeatEndSection: React.FC<RepeatEndSectionProps> = ({ config, onPatch }) => {
  const t = useAppStrings();
  const endMode = config.endMode ?? 'never';

  return (
    <Stack gap="sm">
      <AppText variant="label" tone="muted">
        {t.repeat.endLabel}
      </AppText>
      <SegmentedControl
        size="xs"
        value={endMode}
        onChange={(next) =>
          onPatch({
            endMode: next,
            endOccurrences:
              next === 'occurrences' ? (config.endOccurrences ?? 10) : config.endOccurrences,
          })
        }
        options={[
          { id: 'never', label: t.repeat.endNever },
          { id: 'date', label: t.repeat.endOnDate },
          { id: 'occurrences', label: t.repeat.endAfterCount },
        ]}
      />
      {endMode === 'occurrences' ? (
        <Row justify="between">
          <AppText variant="body">{t.repeat.occurrencesUnit}</AppText>
          <NumberStepper
            value={config.endOccurrences ?? 10}
            min={1}
            max={999}
            onChange={(val) => onPatch({ endOccurrences: val })}
          />
        </Row>
      ) : null}
      {endMode === 'date' ? (
        <TaskDatePickerInline
          selectedDate={config.endDate}
          isLunar={config.calendarType === 'lunar'}
          onSelectDate={(ts) => onPatch({ endDate: ts })}
        />
      ) : null}
    </Stack>
  );
};
