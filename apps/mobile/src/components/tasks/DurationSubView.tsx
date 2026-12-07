import React, { useMemo, useState } from 'react';
import {
  AppInput,
  AppText,
  Divider,
  GridOptionTile,
  Row,
  SegmentedControl,
  Stack,
  Surface,
  type SegmentedOption,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

export type DurationUnit = 'M' | 'H' | 'D' | 'W';

const UNIT_MINUTES: Record<DurationUnit, number> = {
  M: 1,
  H: 60,
  D: 1440,
  W: 10080,
};

function deriveInitialCustomState(duration?: number): { value: string; unit: DurationUnit } {
  if (!duration || duration <= 0) return { value: '', unit: 'M' };
  if (duration % UNIT_MINUTES.W === 0) return { value: String(duration / UNIT_MINUTES.W), unit: 'W' };
  if (duration % UNIT_MINUTES.D === 0) return { value: String(duration / UNIT_MINUTES.D), unit: 'D' };
  if (duration % UNIT_MINUTES.H === 0) return { value: String(duration / UNIT_MINUTES.H), unit: 'H' };
  return { value: String(duration), unit: 'M' };
}

export interface DurationSubViewProps {
  duration?: number;
  onChangeDuration: (duration?: number) => void;
  onSelectQuick: (duration: number) => void;
}

export const DurationSubView: React.FC<DurationSubViewProps> = ({
  duration,
  onChangeDuration,
  onSelectQuick,
}) => {
  const t = useAppStrings();
  const initial = useMemo(() => deriveInitialCustomState(duration), [duration]);
  const [customVal, setCustomVal] = useState<string>(initial.value);
  const [customUnit, setCustomUnit] = useState<DurationUnit>(initial.unit);

  const quickOptions = useMemo(
    () => [
      { label: t.duration.min15, minutes: 15 },
      { label: t.duration.min30, minutes: 30 },
      { label: t.duration.min45, minutes: 45 },
      { label: t.duration.hour1, minutes: 60 },
      { label: t.duration.hour1Quarter, minutes: 75 },
      { label: t.duration.hour1Half, minutes: 90 },
      { label: t.duration.hour2, minutes: 120 },
    ],
    [t.duration],
  );

  const unitOptions: ReadonlyArray<SegmentedOption<DurationUnit>> = useMemo(
    () => [
      { id: 'M', label: t.duration.unitShort.M },
      { id: 'H', label: t.duration.unitShort.H },
      { id: 'D', label: t.duration.unitShort.D },
      { id: 'W', label: t.duration.unitShort.W },
    ],
    [t.duration.unitShort],
  );

  const parsedNum = Number.parseInt(customVal, 10);
  const computedMins = !Number.isNaN(parsedNum) && parsedNum > 0
    ? parsedNum * UNIT_MINUTES[customUnit]
    : undefined;

  const handleChangeText = (raw: string) => {
    const cleaned = raw.replace(/[^0-9]/g, '');
    setCustomVal(cleaned);
    const num = Number.parseInt(cleaned, 10);
    if (!Number.isNaN(num) && num > 0) {
      onChangeDuration(num * UNIT_MINUTES[customUnit]);
    } else if (!cleaned) {
      onChangeDuration(undefined);
    }
  };

  const handleChangeUnit = (nextUnit: DurationUnit) => {
    setCustomUnit(nextUnit);
    const num = Number.parseInt(customVal, 10);
    if (!Number.isNaN(num) && num > 0) {
      onChangeDuration(num * UNIT_MINUTES[nextUnit]);
    }
  };

  return (
    <Stack gap="md" className="p-4">
      <Stack gap="xs">
        <AppText variant="label" tone="muted">
          {t.duration.quickOptionsLabel}
        </AppText>
        <Row isWrap>
          {quickOptions.map((opt) => (
            <GridOptionTile
              key={opt.minutes}
              columns={4}
              label={opt.label}
              isSelected={duration === opt.minutes}
              onPress={() => {
                setCustomVal(String(opt.minutes));
                setCustomUnit('M');
                onSelectQuick(opt.minutes);
              }}
            />
          ))}
        </Row>
      </Stack>

      <Divider />

      <Stack gap="sm">
        <AppText variant="label" tone="muted">
          {t.duration.customSectionLabel}
        </AppText>
        <Row gap="sm">
          <AppInput
            value={customVal}
            onChangeText={handleChangeText}
            placeholder={t.duration.customValuePlaceholder}
            keyboardType="numeric"
            variant="filled"
            className="flex-1"
          />
          <SegmentedControl
            size="xs"
            isCompact
            value={customUnit}
            onChange={handleChangeUnit}
            options={unitOptions}
          />
        </Row>
        {computedMins !== undefined ? (
          <Surface variant="primarySoft" radius="md" padding="xs">
            <AppText variant="caption" weight="medium" tone="primary" align="center">
              {t.duration.equivalentLabel(computedMins)}
            </AppText>
          </Surface>
        ) : null}
      </Stack>
    </Stack>
  );
};
