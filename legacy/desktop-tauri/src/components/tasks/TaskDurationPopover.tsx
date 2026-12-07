import React, { useState, useEffect } from 'react';
import { Popover, PopoverContent, PopoverTrigger, PopoverFooter } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import { Input } from '@/components/ui/input';

interface TaskDurationPopoverProps {
  open: boolean;
  duration?: number;
  onChange: (duration?: number) => void;
  onOpenChange: (open: boolean) => void;
  children?: React.ReactNode;
}

const QUICK_OPTIONS = [
  { label: '15m', value: 15 },
  { label: '30m', value: 30 },
  { label: '45m', value: 45 },
  { label: '1h', value: 60 },
  { label: '1h 15m', value: 75 },
  { label: '1h 30m', value: 90 },
  { label: '2h', value: 120 },
];

export function TaskDurationPopover({ open, duration, onChange, onOpenChange, children }: TaskDurationPopoverProps) {
  const [internalDuration, setInternalDuration] = useState<number | undefined>(duration);
  const [customValue, setCustomValue] = useState<string>('');
  const [customUnit, setCustomUnit] = useState<'Minutes' | 'Hours' | 'Days' | 'Weeks'>('Minutes');

  useEffect(() => {
    if (open) {
      setInternalDuration(duration);
      if (duration) {
        if (duration % 10080 === 0) { setCustomValue((duration / 10080).toString()); setCustomUnit('Weeks'); }
        else if (duration % 1440 === 0) { setCustomValue((duration / 1440).toString()); setCustomUnit('Days'); }
        else if (duration % 60 === 0) { setCustomValue((duration / 60).toString()); setCustomUnit('Hours'); }
        else { setCustomValue(duration.toString()); setCustomUnit('Minutes'); }
      } else {
        setCustomValue('');
        setCustomUnit('Minutes');
      }
    }
  }, [open, duration]);

  const handleCustomChange = (val: string, unit: 'Minutes' | 'Hours' | 'Days' | 'Weeks') => {
    setCustomValue(val);
    setCustomUnit(unit);
    
    if (!val) {
      setInternalDuration(undefined);
      return;
    }

    const parsed = parseFloat(val);
    if (!isNaN(parsed) && parsed >= 0) {
      let multiplier = 1;
      if (unit === 'Hours') multiplier = 60;
      else if (unit === 'Days') multiplier = 1440;
      else if (unit === 'Weeks') multiplier = 10080;
      setInternalDuration(Math.round(parsed * multiplier));
    } else {
      setInternalDuration(undefined);
    }
  };

  const handleSave = () => {
    onChange(internalDuration);
    onOpenChange(false);
  };

  const handleClear = () => {
    setInternalDuration(undefined);
    setCustomValue('');
    setCustomUnit('Minutes');
    onChange(undefined);
    onOpenChange(false);
  };

  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>
        {children}
      </PopoverTrigger>
      <PopoverContent 
        side="bottom" 
        align="start" className="w-80 overflow-y-auto"
        style={{ maxHeight: 'var(--radix-popover-content-available-height)' }}
      >
        <Flex direction="col" gap="md">

          {/* Quick Options */}
          <Box>
            <Text className="text-xs font-semibold text-muted-foreground mb-2">Quick Select</Text>
            <Box className="grid grid-cols-4 gap-2">
              {QUICK_OPTIONS.map((opt) => (
                <Button
                  key={opt.value}
                  variant="outline"
                  className={cn(
                    "h-8 text-xs font-medium px-0",
                    internalDuration === opt.value
                      ? "border-ring bg-primary text-primary-foreground"
                      : "border-border text-muted-foreground hover:text-foreground hover:bg-muted bg-transparent"
                  )}
                  onClick={() => {
                    setInternalDuration(opt.value);
                    if (opt.value % 60 === 0) {
                      setCustomValue((opt.value / 60).toString());
                      setCustomUnit('Hours');
                    } else {
                      setCustomValue(opt.value.toString());
                      setCustomUnit('Minutes');
                    }
                  }}
                >
                  {opt.label}
                </Button>
              ))}
            </Box>
          </Box>

          <Box className="h-px w-full bg-muted" />

          {/* Custom Duration */}
          <Box>
            <Text className="text-xs font-semibold text-muted-foreground mb-2">Custom Duration</Text>
            <Flex align="center" gap="sm">
              <Input 
                value={customValue} 
                onChange={(e) => handleCustomChange(e.target.value, customUnit)}
                className="flex-1 text-center"
                placeholder="0"
              />
              <Flex gap="xs">
                {(['Minutes', 'Hours', 'Days', 'Weeks'] as const).map(u => (
                  <Button 
                    key={u}
                    variant="ghost" 
                    size="sm"
                    className={cn(
                      "h-8 px-2 text-xs", 
                      customUnit === u ? "bg-primary text-primary-foreground font-semibold" : "text-muted-foreground hover:text-foreground hover:bg-muted"
                    )}
                    onClick={() => handleCustomChange(customValue, u)}
                  >
                    {u.substring(0, 1)}
                  </Button>
                ))}
              </Flex>
            </Flex>
            <Text className="text-xs text-muted-foreground font-medium block mt-2 text-center">
              Equivalent to {internalDuration ?? 0} mins
            </Text>
          </Box>

          {/* Footer */}
          <PopoverFooter>
            <Button variant="outline" size="sm" onClick={handleClear}>
              Clear
            </Button>
            <Button size="sm" onClick={handleSave}>
              Done
            </Button>
          </PopoverFooter>
        </Flex>
      </PopoverContent>
    </Popover>
  );
}

