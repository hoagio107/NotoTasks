import { IconArrowBackUp } from '@tabler/icons-react';
import React, { useState, useEffect } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Text } from '@/components/ui/Text';
import { Slider } from '@/components/ui/slider';
import { Button } from '@/components/ui/button';
import { AppTooltip } from '@/components/ui/AppTooltip';

interface LineHeightPopoverProps {
  currentLineHeight: string;
  onSelect: (value: string) => void;
  trigger?: React.ReactNode;
}

export function LineHeightPopover({ currentLineHeight, onSelect, trigger }: LineHeightPopoverProps) {
  const parseLineHeight = (val: string) => {
    if (!val || val === 'normal') return 1.5;
    const num = parseFloat(val);
    return isNaN(num) ? 1.5 : num;
  };

  const [localValue, setLocalValue] = useState(parseLineHeight(currentLineHeight));

  useEffect(() => {
    setLocalValue(parseLineHeight(currentLineHeight));
  }, [currentLineHeight]);

  const displayValue = (currentLineHeight === 'normal' || !currentLineHeight) ? 'Default' : localValue.toFixed(1);

  const updateValue = (val: number[]) => {
    setLocalValue(val[0]);
    onSelect(val[0].toString());
  };

  const resetValue = () => {
    setLocalValue(1.5);
    onSelect('normal');
  };

  return (
    <Popover>
      <PopoverTrigger asChild>
        {trigger || <Button variant="outline">Line Height</Button>}
      </PopoverTrigger>
      <PopoverContent className="w-72 p-4" align="start">
        <div className="flex items-center justify-between mb-4">
          <Text className="text-sm font-medium text-foreground">Line height</Text>
          <Text className="text-sm tabular-nums text-muted-foreground">{displayValue}</Text>
        </div>
        <div className="flex items-center gap-4">
          <Slider 
            value={[localValue]} 
            min={0.5} 
            max={3} 
            step={0.1} 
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
