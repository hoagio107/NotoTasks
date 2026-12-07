import { IconCheck } from '@tabler/icons-react';
import React, { useState, useEffect, useRef } from 'react';
import { Popover, PopoverContent, PopoverTrigger, PopoverFooter } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/utils';
import type { Reminder } from '@notoplus/tasks';
import {
  TaskReminderCustomSection,
  computeRelativeReminderTime,
  buildCustomReminder,
  formatCustomReminderLabel,
  type CustomReminderUnit,
} from './TaskReminderCustomSection';

const TIMED_PRESETS = [
  { label: 'On time', offset: 0 },
  { label: '5 minutes early', offset: -5 },
  { label: '30 minutes early', offset: -30 },
  { label: '1 hour early', offset: -60 },
  { label: '1 day early', offset: -1440 },
];

const ALL_DAY_PRESETS = [
  { label: 'On the day (09:00)', offset: 540 },
  { label: '1 day early (09:00)', offset: -900 },
  { label: '2 days early (09:00)', offset: -2340 },
  { label: '3 days early (09:00)', offset: -3780 },
  { label: '1 week early (09:00)', offset: -10080 },
];

interface TaskReminderPopoverProps {
  open: boolean;
  reminders: Reminder[];
  scheduledDate?: number;
  taskHasTime?: boolean;
  onChange: (reminders: Reminder[]) => void;
  onOpenChange: (open: boolean) => void;
  children?: React.ReactNode;
}

export function TaskReminderPopover({
  open,
  reminders,
  scheduledDate,
  taskHasTime,
  onChange,
  onOpenChange,
  children,
}: TaskReminderPopoverProps) {
  const [internalReminders, setInternalReminders] = useState<Reminder[]>([]);
  const [view, setView] = useState<'main' | 'custom'>('main');
  const [isConstant, setIsConstant] = useState(false);

  const [customUnit, setCustomUnit] = useState<CustomReminderUnit>('Day');
  const [customValue, setCustomValue] = useState('1');
  const [customTimeStr, setCustomTimeStr] = useState('09:00');

  const prevOpenRef = useRef(false);
  const remindersRef = useRef(reminders);
  remindersRef.current = reminders;

  useEffect(() => {
    if (open && !prevOpenRef.current) {
      setInternalReminders([...remindersRef.current]);
      setView('main');
      setIsConstant(Boolean(remindersRef.current[0]?.constant));
    }
    prevOpenRef.current = open;
  }, [open]);

  const togglePreset = (offset: number) => {
    setInternalReminders((prev) => {
      const existingIdx = prev.findIndex((r) => r.offsetMinutes === offset);
      if (existingIdx >= 0) {
        return prev.filter((_, i) => i !== existingIdx);
      }
      const newReminder: Reminder = {
        id: crypto.randomUUID(),
        type: 'once',
        time: computeRelativeReminderTime(scheduledDate, taskHasTime, offset),
        reminderMode: 'relative',
        offsetMinutes: offset,
        ringtonePath: '',
        constant: isConstant,
      };
      return [...prev, newReminder];
    });
  };

  const presets = taskHasTime ? TIMED_PRESETS : ALL_DAY_PRESETS;

  const handleSaveMain = () => {
    onChange(internalReminders.map((r) => ({ ...r, constant: isConstant })));
    onOpenChange(false);
  };

  const handleSaveCustom = () => {
    const newReminder = buildCustomReminder({
      customUnit,
      customValue,
      customTimeStr,
      scheduledDate,
      taskHasTime,
      isConstant,
    });
    if (!newReminder) return;
    setInternalReminders((prev) => [...prev, newReminder]);
    setView('main');
  };

  const customReminders = internalReminders.filter(
    (r) => !presets.some((p) => p.offset === r.offsetMinutes),
  );

  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      {children && <PopoverTrigger asChild>{children}</PopoverTrigger>}
      <PopoverContent
        align="start"
        className="overflow-y-auto w-72"
        style={{ maxHeight: 'var(--radix-popover-content-available-height)' }}
      >
        {view === 'main' && (
          <Flex direction="col">
            <Flex direction="col" className="pb-2 max-h-64 overflow-y-auto">
              {presets.map((p) => {
                const isSelected = internalReminders.some((r) => r.offsetMinutes === p.offset);
                return (
                  <Flex
                    key={p.offset}
                    align="center"
                    justify="between"
                    className={cn(
                      'px-2 py-1.5 rounded-md cursor-pointer hover:bg-muted/50 transition-colors',
                      isSelected ? 'text-foreground-solid' : 'text-foreground',
                    )}
                    onClick={() => togglePreset(p.offset)}
                  >
                    <Text className="text-sm">{p.label}</Text>
                    {isSelected && <IconCheck className="w-4 h-4" />}
                  </Flex>
                );
              })}

              {customReminders.map((r) => (
                <Flex
                  key={r.id}
                  align="center"
                  justify="between"
                  className="px-2 py-1.5 rounded-md cursor-pointer hover:bg-muted/50 transition-colors text-foreground-solid active:scale-95"
                  onClick={() =>
                    setInternalReminders((prev) => prev.filter((x) => x.id !== r.id))
                  }
                >
                  <Text className="text-sm">{formatCustomReminderLabel(r)}</Text>
                  <IconCheck className="w-4 h-4" />
                </Flex>
              ))}

              <Flex
                align="center"
                justify="between"
                className="px-2 py-1.5 rounded-md cursor-pointer hover:bg-muted/50 transition-colors text-foreground active:scale-95"
                onClick={() => setView('custom')}
              >
                <Text className="text-sm">Custom</Text>
              </Flex>
            </Flex>

            <Box className="h-px bg-border w-full" />

            <Flex align="center" justify="between" className="px-2 py-2">
              <Text className="text-sm text-foreground">Constant Reminder</Text>
              <Switch checked={isConstant} onCheckedChange={setIsConstant} />
            </Flex>

            <PopoverFooter>
              <Button variant="outline" size="sm" onClick={() => onOpenChange(false)}>
                Cancel
              </Button>
              <Button size="sm" onClick={handleSaveMain}>
                Save
              </Button>
            </PopoverFooter>
          </Flex>
        )}

        {view === 'custom' && (
          <TaskReminderCustomSection
            customUnit={customUnit}
            onCustomUnitChange={setCustomUnit}
            customValue={customValue}
            onCustomValueChange={setCustomValue}
            customTimeStr={customTimeStr}
            onCustomTimeStrChange={setCustomTimeStr}
            scheduledDate={scheduledDate}
            onBack={() => setView('main')}
            onSave={handleSaveCustom}
          />
        )}
      </PopoverContent>
    </Popover>
  );
}
