import { Box } from "@/components/ui";
import React, { useState, useEffect } from 'react';
import { Surface } from '@/components/ui/surface/Surface';
import { Button } from '@/components/ui/button';
import { TaskTimePickerInline } from './TaskTimePickerInline';

interface TaskTimePickerProps {
  value?: number;
  hasTime?: boolean;
  selectedDate: Date | null;
  onChange?: (timestamp: number, hasTime: boolean) => void;
  onClose?: () => void;
}

export function TaskTimePicker({
  value,
  hasTime,
  selectedDate,
  onChange,
  onClose,
}: TaskTimePickerProps) {
  const [internalValue, setInternalValue] = useState<number | undefined>(value);
  const [internalHasTime, setInternalHasTime] = useState<boolean>(!!hasTime);

  useEffect(() => {
    setInternalValue(value);
    setInternalHasTime(!!hasTime);
  }, [value, hasTime]);

  const handleTimeChange = (timestamp: number, newHasTime: boolean) => {
    setInternalValue(timestamp);
    setInternalHasTime(newHasTime);
  };

  const handleClearTime = () => {
    onChange?.(value ?? Date.now(), false);
    onClose?.();
  };

  const handleSave = () => {
    const finalValue = internalValue ?? (selectedDate ? selectedDate.getTime() : Date.now());
    onChange?.(finalValue, internalHasTime || true);
    onClose?.();
  };

  return (
    <Surface className="h-full flex flex-col" variant="default" radius="none">
      <Box className="flex-1">
        <TaskTimePickerInline
          value={internalValue}
          hasTime={internalHasTime}
          selectedDate={selectedDate}
          onChange={handleTimeChange}
        />
      </Box>

      {/* Footer */}
      <Surface className="border-border/80 pt-5 mt-auto p-6" border="default" borderPosition="top" align="center" gap="md">
        {hasTime && (
          <Button variant="ghost" className="text-muted-foreground hover:text-foreground px-3 mr-auto active:scale-95" onClick={handleClearTime}>
            Clear Time
          </Button>
        )}
        <Button variant="secondary" className={`flex-1 ${!hasTime ? 'ml-auto' : ''}`} onClick={onClose}>
          Cancel
        </Button>
        <Button variant="default" className="flex-1 !bg-primary !text-primary-foreground hover:!bg-primary/90 hover:opacity-90 border-transparent active:scale-95" onClick={handleSave}>
          OK
        </Button>
      </Surface>
    </Surface>
  );
}

