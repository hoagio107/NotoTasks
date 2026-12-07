import { IconArrowBackUp } from '@tabler/icons-react';
import React, { useState, useEffect } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Text } from '@/components/ui/Text';
import { Slider } from '@/components/ui/slider';
import { Button } from '@/components/ui/button';
import { AppTooltip } from '@/components/ui/AppTooltip';

interface LetterSpacingPopoverProps {
  modelValue: number;
  onUpdateValue: (value: number) => void;
  onReset: () => void;
  trigger?: React.ReactNode;
}

export function LetterSpacingPopover({ modelValue, onUpdateValue, onReset, trigger }: LetterSpacingPopoverProps) {
  const [localValue, setLocalValue] = useState(modelValue);

  useEffect(() => {
    setLocalValue(modelValue);
  }, [modelValue]);

  const updateValue = (val: number[]) => {
    setLocalValue(val[0]);
    onUpdateValue(val[0]);
  };

  const resetValue = () => {
    setLocalValue(0);
    onReset();
  };

  return (
    <Popover>
      <PopoverTrigger asChild>
        {trigger || <Button variant="outline">Letter Spacing</Button>}
      </PopoverTrigger>
      <PopoverContent className="w-72 p-4" align="start">
        <div className="flex items-center justify-between mb-4">
          <Text className="text-sm font-medium text-foreground">Letter spacing</Text>
          <Text className="text-sm tabular-nums text-muted-foreground">{localValue}px</Text>
        </div>
        <div className="flex items-center gap-4">
          <Slider 
            value={[localValue]} 
            min={-5} 
            max={20} 
            step={0.5} 
            onValueChange={updateValue} 
            className="flex-1"
          />
          <AppTooltip content="Default">
            <Button size="icon" variant="outline" className="w-8 h-8 shrink-0" onClick={resetValue}>
              <IconArrowBackUp size="14" />
            </Button>
          </AppTooltip>
        </div>
      </PopoverContent>
    </Popover>
  );
}
