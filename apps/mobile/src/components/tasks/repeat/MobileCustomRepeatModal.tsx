import React, { useEffect, useMemo, useState } from 'react';
import type { RepeatConfig } from '@notoplus/tasks';
import {
  AppSwitch,
  AppText,
  BottomSheetModal,
  Divider,
  IconButton,
  ListItem,
  ModalActionFooter,
  NumberStepper,
  Row,
  SegmentedControl,
  Stack,
  Surface,
  type SegmentedOption,
} from '@/components/ui';
import { TaskDatePickerInline } from '@/components/tasks/TaskDatePickerInline';
import { formatRepeatConfigSummary } from '@/constants/tasks';
import { useMobileLocale } from '@/i18n';
import {
  MonthRuleSection,
  RepeatEndSection,
  WeekRuleSection,
  YearRuleSection,
} from './RepeatRuleSections';

export interface MobileCustomRepeatModalProps {
  isVisible: boolean;
  initialConfig?: RepeatConfig;
  anchorDate?: number;
  onClose: () => void;
  onSave: (config: RepeatConfig) => void;
}

function buildInitialRepeatConfig(initial?: RepeatConfig, anchorDate?: number): RepeatConfig {
  const baseDate = new Date(anchorDate ?? Date.now());
  if (initial) {
    return {
      ...initial,
      startDate: initial.startDate ?? baseDate.getTime(),
      yearEachRows: initial.yearEachRows?.length
        ? initial.yearEachRows
        : [{ id: String(baseDate.getMonth() + 1), month: baseDate.getMonth() + 1, days: [baseDate.getDate()] }],
    };
  }
  return {
    repeatUnit: 'Week',
    repeatInterval: 1,
    startDate: baseDate.getTime(),
    selectedWeekDays: [baseDate.getDay()],
    selectedMonthDays: [baseDate.getDate()],
    yearRepeatMode: 'each',
    yearEachRows: [{ id: String(baseDate.getMonth() + 1), month: baseDate.getMonth() + 1, days: [baseDate.getDate()] }],
    calendarType: 'solar',
    endMode: 'never',
  };
}

const RepeatRuleDetailsCard: React.FC<{
  config: RepeatConfig;
  anchorDate?: number;
  onPatch: (patch: Partial<RepeatConfig>) => void;
}> = ({ config, anchorDate, onPatch }) => {
  const { t } = useMobileLocale();
  const showSkipWeekends =
    config.repeatUnit === 'Day' ||
    (config.repeatUnit === 'Month' && (config.monthRepeatMode ?? 'each') === 'each');
  const showMissingDay = config.repeatUnit === 'Month' || config.repeatUnit === 'Year';

  return (
    <Surface variant="card" radius="lg" padding="md">
      <Stack gap="sm">
        {config.repeatUnit === 'Week' ? (
          <WeekRuleSection
            selectedWeekDays={
              config.selectedWeekDays ?? [new Date(anchorDate ?? Date.now()).getDay()]
            }
            onChange={(selectedWeekDays) => onPatch({ selectedWeekDays })}
          />
        ) : null}

        {config.repeatUnit === 'Month' ? (
          <MonthRuleSection config={config} onPatch={onPatch} />
        ) : null}

        {config.repeatUnit === 'Year' ? (
          <YearRuleSection config={config} onPatch={onPatch} />
        ) : null}

        {showSkipWeekends ? (
          <>
            {config.repeatUnit !== 'Day' ? <Divider /> : null}
            <ListItem
              title={t.repeat.skipWeekends}
              className="px-0 py-1"
              rightNode={
                <AppSwitch
                  value={Boolean(config.skipWeekends)}
                  onValueChange={(val) => onPatch({ skipWeekends: val })}
                />
              }
            />
          </>
        ) : null}

        {showMissingDay ? (
          <>
            <Divider />
            <Stack gap="xs">
              <AppText variant="caption" tone="muted">
                {t.repeat.missingDayLabel}
              </AppText>
              <SegmentedControl
                size="xs"
                value={config.missingDayStrategy ?? 'skip'}
                onChange={(strategy) => onPatch({ missingDayStrategy: strategy })}
                options={[
                  { id: 'skip', label: t.repeat.missingSkip },
                  { id: 'notify', label: t.repeat.missingNotify },
                ]}
              />
            </Stack>
          </>
        ) : null}
      </Stack>
    </Surface>
  );
};

export const MobileCustomRepeatModal: React.FC<MobileCustomRepeatModalProps> = ({
  isVisible,
  initialConfig,
  anchorDate,
  onClose,
  onSave,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const [config, setConfig] = useState<RepeatConfig>(() =>
    buildInitialRepeatConfig(initialConfig, anchorDate),
  );
  const [isStartPickerOpen, setIsStartPickerOpen] = useState(false);

  useEffect(() => {
    if (!isVisible) return;
    setConfig(buildInitialRepeatConfig(initialConfig, anchorDate));
    setIsStartPickerOpen(false);
  }, [isVisible, initialConfig, anchorDate]);

  const patchConfig = (patch: Partial<RepeatConfig>) => {
    setConfig((prev) => ({ ...prev, ...patch }));
  };

  const unitOptions: ReadonlyArray<SegmentedOption<RepeatConfig['repeatUnit']>> = useMemo(
    () => [
      { id: 'Day', label: t.repeat.unitLabel.Day },
      { id: 'Week', label: t.repeat.unitLabel.Week },
      { id: 'Month', label: t.repeat.unitLabel.Month },
      { id: 'Year', label: t.repeat.unitLabel.Year },
    ],
    [t.repeat.unitLabel],
  );

  const isLunar = (config.calendarType ?? 'solar') === 'lunar';
  const startDateLabel = config.startDate
    ? new Date(config.startDate).toLocaleDateString(intlLocale)
    : t.common.none;

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.repeat.customTitle}
      isScrollable
      heightPreset="tall"
      headerRight={
        <IconButton
          icon={isLunar ? 'moon' : 'sun'}
          size="sm"
          iconSize="sm"
          variant={isLunar ? 'softPrimary' : 'ghost'}
          tone={isLunar ? 'primary' : 'muted'}
          accessibilityLabel={isLunar ? t.repeat.lunar : t.repeat.solar}
          onPress={() => patchConfig({ calendarType: isLunar ? 'solar' : 'lunar' })}
        />
      }
      footer={
        <ModalActionFooter
          cancelLabel={t.common.cancel}
          confirmLabel={t.common.save}
          onCancel={onClose}
          onConfirm={() => {
            onSave(config);
            onClose();
          }}
        />
      }
    >
      <Stack gap="sm" className="p-4">
        <Surface variant="primarySoft" radius="lg" padding="sm">
          <AppText variant="caption" weight="semibold" tone="primary">
            {formatRepeatConfigSummary(config)}
          </AppText>
        </Surface>

        <Surface variant="card" radius="lg" padding="md">
          <Stack gap="sm">
            <ListItem
              title={t.repeat.fromLabel}
              leftIcon="calendar"
              rightText={startDateLabel}
              hasChevron
              className="px-0 py-1"
              onPress={() => setIsStartPickerOpen((prev) => !prev)}
            />
            {isStartPickerOpen ? (
              <TaskDatePickerInline
                selectedDate={config.startDate}
                isLunar={isLunar}
                onSelectDate={(ts) => {
                  if (ts !== undefined) patchConfig({ startDate: ts });
                  setIsStartPickerOpen(false);
                }}
              />
            ) : null}
            <Divider />
            <Row justify="between">
              <AppText variant="body" weight="medium">
                {t.repeat.everyLabel}
              </AppText>
              <NumberStepper
                value={config.repeatInterval}
                min={1}
                max={99}
                onChange={(val) => patchConfig({ repeatInterval: val })}
              />
            </Row>
            <SegmentedControl
              size="xs"
              value={config.repeatUnit}
              onChange={(repeatUnit) => patchConfig({ repeatUnit })}
              options={unitOptions}
            />
          </Stack>
        </Surface>

        <RepeatRuleDetailsCard config={config} anchorDate={anchorDate} onPatch={patchConfig} />

        <Surface variant="card" radius="lg" padding="md">
          <RepeatEndSection config={config} onPatch={patchConfig} />
        </Surface>
      </Stack>
    </BottomSheetModal>
  );
};
