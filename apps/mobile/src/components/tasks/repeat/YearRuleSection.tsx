import React, { useMemo, useState } from 'react';
import { generateId } from '@notoplus/core';
import type { RepeatConfig } from '@notoplus/tasks';
import {
  AppButton,
  AppText,
  Chip,
  Divider,
  GridOptionTile,
  IconButton,
  Row,
  SegmentedControl,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

const WEEKDAY_INDICES = [1, 2, 3, 4, 5, 6, 0] as const;
const POSITION_KEYS = [1, 2, 3, 4, 5, -1] as const;
const MONTHS_1_TO_12 = Array.from({ length: 12 }, (_, i) => i + 1);

type YearOnTheRow = NonNullable<RepeatConfig['yearOnTheRows']>[number];

export interface YearRuleSectionProps {
  config: RepeatConfig;
  onPatch: (patch: Partial<RepeatConfig>) => void;
}

function getDaysCountForMonth(month: number, isLunar: boolean): number {
  if (isLunar) return 30;
  return new Date(new Date().getFullYear(), month, 0).getDate();
}

const YearOnTheEditor: React.FC<{
  rows: YearOnTheRow[];
  activeMonth: number;
  onChangeRows: (rows: YearOnTheRow[]) => void;
}> = ({ rows, activeMonth, onChangeRows }) => {
  const t = useAppStrings();
  const updateRow = (id: string, patch: Partial<Omit<YearOnTheRow, 'id'>>) => {
    onChangeRows(rows.map((r) => (r.id === id ? { ...r, ...patch } : r)));
  };

  return (
    <Stack gap="sm">
      {rows.map((row, idx) => (
        <Stack key={row.id} gap="xs">
          {idx > 0 ? <Divider /> : null}
          <Row justify="between">
            <AppText variant="caption" weight="semibold" tone="muted">
              {t.calendar.months[row.month - 1] ?? `T${row.month}`}
            </AppText>
            {rows.length > 1 ? (
              <IconButton
                icon="trash"
                size="xs"
                iconSize="xs"
                tone="destructive"
                onPress={() => onChangeRows(rows.filter((r) => r.id !== row.id))}
              />
            ) : null}
          </Row>
          <Row isWrap>
            {MONTHS_1_TO_12.map((m) => (
              <GridOptionTile
                key={m}
                columns={4}
                label={t.calendar.monthsShort[m - 1] ?? `T${m}`}
                isSelected={row.month === m}
                onPress={() => updateRow(row.id, { month: m })}
              />
            ))}
          </Row>
          <Row isWrap gap="xs">
            {POSITION_KEYS.map((pos) => (
              <Chip
                key={pos}
                label={t.repeat.positions[String(pos)] ?? String(pos)}
                isSelected={row.position === pos}
                onPress={() => updateRow(row.id, { position: pos })}
              />
            ))}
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
          onChangeRows([...rows, { id: generateId(), month: activeMonth, position: 1, day: 1 }])
        }
      />
    </Stack>
  );
};

export const YearRuleSection: React.FC<YearRuleSectionProps> = ({ config, onPatch }) => {
  const t = useAppStrings();
  const mode = config.yearRepeatMode ?? 'each';
  const isLunar = config.calendarType === 'lunar';
  const [activeMonth, setActiveMonth] = useState<number>(
    () => config.yearEachRows?.[0]?.month ?? new Date().getMonth() + 1,
  );

  const eachRows = useMemo(
    () => config.yearEachRows ?? [{ id: '1', month: activeMonth, days: [1] }],
    [config.yearEachRows, activeMonth],
  );
  const activeMonthDays = eachRows.find((r) => r.month === activeMonth)?.days ?? [];
  const onTheRows = config.yearOnTheRows?.length
    ? config.yearOnTheRows
    : [{ id: generateId(), month: activeMonth, position: 1, day: 1 }];

  const selectedDateChips = useMemo(() => {
    const items: Array<{ month: number; day: number }> = [];
    for (const row of eachRows) {
      for (const day of row.days) items.push({ month: row.month, day });
    }
    return items.sort((a, b) => a.month - b.month || a.day - b.day);
  }, [eachRows]);

  const monthDaysList = Array.from(
    { length: getDaysCountForMonth(activeMonth, isLunar) },
    (_, i) => i + 1,
  );

  const toggleMonthDay = (targetMonth: number, targetDay: number) => {
    const currentRowDays = eachRows.find((r) => r.month === targetMonth)?.days ?? [];
    const hasDay = currentRowDays.includes(targetDay);
    if (hasDay && selectedDateChips.length <= 1) return;
    const nextDays = hasDay
      ? currentRowDays.filter((d) => d !== targetDay)
      : [...currentRowDays, targetDay].sort((a, b) => a - b);
    const otherRows = eachRows.filter((r) => r.month !== targetMonth);
    const nextRows =
      nextDays.length > 0
        ? [...otherRows, { id: String(targetMonth), month: targetMonth, days: nextDays }]
        : otherRows;
    onPatch({ yearRepeatMode: 'each', yearEachRows: nextRows });
  };

  return (
    <Stack gap="sm">
      <SegmentedControl
        size="xs"
        value={mode}
        onChange={(nextMode) => onPatch({ yearRepeatMode: nextMode })}
        options={[
          { id: 'each', label: t.repeat.monthModeEach },
          { id: 'on_the', label: t.repeat.monthModeOnThe },
        ]}
      />

      {mode === 'each' ? (
        <Stack gap="sm">
          {selectedDateChips.length > 0 ? (
            <Row isWrap gap="xs">
              {selectedDateChips.map((item) => (
                <Chip
                  key={`${item.month}-${item.day}`}
                  label={`${item.day}/${item.month}`}
                  isSelected={item.month === activeMonth}
                  onPress={() => setActiveMonth(item.month)}
                  onRemove={
                    selectedDateChips.length > 1
                      ? () => toggleMonthDay(item.month, item.day)
                      : undefined
                  }
                />
              ))}
            </Row>
          ) : null}

          <Row isWrap>
            {MONTHS_1_TO_12.map((m) => {
              const countInMonth = eachRows.find((r) => r.month === m)?.days.length ?? 0;
              return (
                <GridOptionTile
                  key={m}
                  columns={4}
                  label={
                    countInMonth > 0
                      ? `${t.calendar.monthsShort[m - 1] ?? `T${m}`} (${countInMonth})`
                      : (t.calendar.monthsShort[m - 1] ?? `T${m}`)
                  }
                  isSelected={activeMonth === m}
                  isEmphasized={countInMonth > 0 && activeMonth !== m}
                  onPress={() => setActiveMonth(m)}
                />
              );
            })}
          </Row>

          <Divider />

          <Row isWrap>
            {monthDaysList.map((day) => (
              <GridOptionTile
                key={day}
                columns={7}
                label={String(day)}
                isSelected={activeMonthDays.includes(day)}
                onPress={() => toggleMonthDay(activeMonth, day)}
              />
            ))}
          </Row>
        </Stack>
      ) : (
        <YearOnTheEditor
          rows={onTheRows}
          activeMonth={activeMonth}
          onChangeRows={(yearOnTheRows) => onPatch({ yearRepeatMode: 'on_the', yearOnTheRows })}
        />
      )}
    </Stack>
  );
};
