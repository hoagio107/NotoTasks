import { IconChevronLeft } from '@tabler/icons-react';
import React, { useMemo } from 'react';
import { startOfDayDate, type Reminder } from '@notoplus/tasks';
import { PopoverFooter } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Select, SelectTrigger, SelectValue, SelectContent, SelectItem } from '@/components/ui/select';
import { Input } from '@/components/ui/input';

export type CustomReminderUnit = 'Minute' | 'Hour' | 'Day' | 'Week';

const UNIT_MINUTES: Record<CustomReminderUnit, number> = {
  Minute: 1,
  Hour: 60,
  Day: 1440,
  Week: 10080,
};

const ADVANCE_LABELS: Record<CustomReminderUnit, string> = {
  Minute: 'Minutes in advance',
  Hour: 'Hours in advance',
  Day: 'Days in advance',
  Week: 'Weeks in advance',
};

export function computeRelativeReminderTime(
  scheduledDate: number | undefined,
  taskHasTime: boolean | undefined,
  offsetMinutes: number,
): number {
  if (!scheduledDate) return 0;
  const d = taskHasTime ? new Date(scheduledDate) : startOfDayDate(scheduledDate);
  d.setMinutes(d.getMinutes() + offsetMinutes);
  return d.getTime();
}

export function formatCustomReminderLabel(reminder: Reminder): string {
  if (reminder.reminderMode === 'relative') {
    const mins = Math.abs(reminder.offsetMinutes ?? 0);
    if (mins >= 1440 && mins % 1440 === 0) return `Custom: ${mins / 1440} day(s) ahead`;
    if (mins >= 60 && mins % 60 === 0) return `Custom: ${mins / 60} hour(s) ahead`;
    return `Custom: ${mins} min ahead`;
  }
  const dt = new Date(reminder.time ?? 0);
  const datePart = dt.toLocaleDateString([], { day: '2-digit', month: '2-digit', year: 'numeric' });
  const timePart = dt.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  return `Custom: ${datePart} at ${timePart}`;
}

export function buildCustomReminder(params: {
  customUnit: CustomReminderUnit;
  customValue: string;
  customTimeStr: string;
  scheduledDate?: number;
  taskHasTime?: boolean;
  isConstant: boolean;
}): Reminder | null {
  const { customUnit, customValue, customTimeStr, scheduledDate, taskHasTime, isConstant } = params;
  const val = parseInt(customValue, 10);
  if (Number.isNaN(val) || val < 0) return null;

  const offsetMins = val * UNIT_MINUTES[customUnit];
  const shouldUseTimeStr = (customUnit === 'Day' || customUnit === 'Week') && Boolean(customTimeStr);

  if (taskHasTime && shouldUseTimeStr) {
    const d = new Date(scheduledDate ?? Date.now());
    const daysDelta = customUnit === 'Week' ? val * 7 : val;
    d.setDate(d.getDate() - daysDelta);
    const [hh, mm] = customTimeStr.split(':').map(Number);
    d.setHours(hh, mm, 0, 0);
    return {
      id: crypto.randomUUID(),
      type: 'once',
      time: d.getTime(),
      reminderMode: 'absolute',
      ringtonePath: '',
      constant: isConstant,
    };
  }

  let finalOffset = -offsetMins;
  if (!taskHasTime && shouldUseTimeStr) {
    const [hh, mm] = customTimeStr.split(':').map(Number);
    finalOffset = -offsetMins + hh * 60 + mm;
  }

  return {
    id: crypto.randomUUID(),
    type: 'once',
    time: computeRelativeReminderTime(scheduledDate, taskHasTime, finalOffset),
    reminderMode: 'relative',
    offsetMinutes: finalOffset,
    ringtonePath: '',
    constant: isConstant,
  };
}

function formatCustomPreview(
  customUnit: CustomReminderUnit,
  customValue: string,
  customTimeStr: string,
  scheduledDate?: number,
): { baseText: string; timeDateStr: string } {
  const val = parseInt(customValue, 10);
  if (Number.isNaN(val) || val < 0) return { baseText: '', timeDateStr: '' };
  const unitText = val === 1 ? customUnit.toLowerCase() : `${customUnit.toLowerCase()}s`;
  const baseText = `${val} ${unitText} ahead`;

  const refDate = scheduledDate ? new Date(scheduledDate) : new Date();
  if (customUnit === 'Day') refDate.setDate(refDate.getDate() - val);
  else if (customUnit === 'Week') refDate.setDate(refDate.getDate() - val * 7);
  else if (customUnit === 'Hour') refDate.setHours(refDate.getHours() - val);
  else refDate.setMinutes(refDate.getMinutes() - val);

  if ((customUnit === 'Day' || customUnit === 'Week') && customTimeStr) {
    const [hh, mm] = customTimeStr.split(':').map(Number);
    if (!Number.isNaN(hh) && !Number.isNaN(mm)) {
      refDate.setHours(hh, mm, 0, 0);
    }
  }

  const timeStr = refDate.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  const dateStr = refDate.toLocaleDateString([], { month: 'short', day: 'numeric', year: 'numeric' });
  return { baseText, timeDateStr: `Remind at ${timeStr} on ${dateStr}.` };
}

interface TaskReminderCustomSectionProps {
  customUnit: CustomReminderUnit;
  onCustomUnitChange: (unit: CustomReminderUnit) => void;
  customValue: string;
  onCustomValueChange: (val: string) => void;
  customTimeStr: string;
  onCustomTimeStrChange: (val: string) => void;
  scheduledDate?: number;
  onBack: () => void;
  onSave: () => void;
}

export function TaskReminderCustomSection({
  customUnit,
  onCustomUnitChange,
  customValue,
  onCustomValueChange,
  customTimeStr,
  onCustomTimeStrChange,
  scheduledDate,
  onBack,
  onSave,
}: TaskReminderCustomSectionProps) {
  const preview = useMemo(
    () => formatCustomPreview(customUnit, customValue, customTimeStr, scheduledDate),
    [customUnit, customValue, customTimeStr, scheduledDate],
  );

  return (
    <Flex direction="col">
      <Flex
        align="center"
        gap="sm"
        className="px-2 py-2 cursor-pointer hover:bg-muted/30 transition-colors rounded-lg active:scale-95"
        onClick={onBack}
      >
        <Box className="text-muted-foreground leading-none flex items-center justify-center">
          <IconChevronLeft className="w-4 h-4" />
        </Box>
        <Text className="text-sm font-medium">Back</Text>
      </Flex>

      <Box className="px-1 py-3">
        <Select value={customUnit} onValueChange={(v: CustomReminderUnit) => onCustomUnitChange(v)}>
          <SelectTrigger className="w-full h-9 bg-background border-border hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground active:scale-95">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="Minute">Minute</SelectItem>
            <SelectItem value="Hour">Hour</SelectItem>
            <SelectItem value="Day">Day</SelectItem>
            <SelectItem value="Week">Week</SelectItem>
          </SelectContent>
        </Select>

        <Flex align="center" justify="between" className="mt-5">
          <Text className="text-sm text-foreground">{ADVANCE_LABELS[customUnit]}</Text>
          <Input
            value={customValue}
            onChange={(e) => onCustomValueChange(e.target.value)}
            className="w-24 text-center"
          />
        </Flex>

        {(customUnit === 'Day' || customUnit === 'Week') && (
          <Flex align="center" justify="between" className="mt-4">
            <Text className="text-sm text-foreground">Remind me at</Text>
            <Input
              value={customTimeStr}
              onChange={(e) => onCustomTimeStrChange(e.target.value)}
              className="w-24 text-center"
            />
          </Flex>
        )}

        <Box className="mt-6 bg-muted/50 p-3 rounded-lg border border-border/50">
          <Text className="block text-xs font-medium text-muted-foreground mb-1">
            {preview.baseText}
          </Text>
          <Text className="block text-sm font-medium text-foreground-solid">
            {preview.timeDateStr}
          </Text>
        </Box>
      </Box>

      <PopoverFooter>
        <Button variant="outline" size="sm" onClick={onBack}>
          Cancel
        </Button>
        <Button size="sm" onClick={onSave}>
          Save
        </Button>
      </PopoverFooter>
    </Flex>
  );
}
