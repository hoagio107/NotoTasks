import { IconFlag} from '@tabler/icons-react';




import React, { useState } from 'react';
import { Popover, PopoverTrigger, PopoverContent } from '@/components/ui/popover';
import { Button } from '@/components/ui/button';
import { Text } from '@/components/ui/Text';


import { cn } from '@/lib/utils';


export type PriorityValue = 'none' | 'low' | 'medium' | 'high' | 'urgent';

interface TaskPriorityPopoverProps {
  priority: PriorityValue;
  onPriorityChange: (priority: PriorityValue) => void;
  variant?: 'icon' | 'default';
}

const PRIORITIES: { value: PriorityValue; label: string; textColor: string }[] = [
  { value: 'none', label: 'None', textColor: 'text-muted-foreground' },
  { value: 'low', label: 'Low', textColor: 'text-green-500' },
  { value: 'medium', label: 'Medium', textColor: 'text-yellow-500' },
  { value: 'high', label: 'High', textColor: 'text-destructive' },
  { value: 'urgent', label: 'Urgent', textColor: 'text-purple-500' },
];

export function TaskPriorityPopover({
  priority,
  onPriorityChange,
  variant = 'default',
}: TaskPriorityPopoverProps) {
  const [isOpen, setIsOpen] = useState(false);

  const currentPriorityConfig = PRIORITIES.find((p) => p.value === priority) ?? PRIORITIES[0];

  const handleSelectPriority = (val: PriorityValue) => {
    onPriorityChange(val);
    setIsOpen(false);
  };

  const isNone = priority === 'none';

  return (
    <Popover open={isOpen} onOpenChange={setIsOpen}>
      <PopoverTrigger asChild>
        {variant === 'icon' ? (
          <Button
            variant="ghost"
            size="sm"
            className={cn(
              isNone ? 'text-muted-foreground' : currentPriorityConfig.textColor,
              'hover:bg-muted'
            )}
            title={isNone ? `Priority: ${currentPriorityConfig.label}` : currentPriorityConfig.label}
          >
            <IconFlag strokeWidth={1.5} className="w-5 h-5 fill-current" />
          </Button>
        ) : (
          <Button
            variant={isNone ? 'secondary' : 'default'}
            title={isNone ? `Priority: ${currentPriorityConfig.label}` : currentPriorityConfig.label}
            className={cn(
              "flex items-center gap-2",
              !isNone && "bg-primary text-primary-foreground hover:bg-primary/90 data-open:bg-primary data-open:text-primary-foreground data-popup-open:bg-primary data-popup-open:text-primary-foreground"
            )}
          >
            <IconFlag strokeWidth={1.5}
              className={cn('w-4 h-4 fill-current', !isNone ?'-foreground':'')}
            />
            {!isNone && (
              <Text weight="medium" className="text-primary-foreground">
                {currentPriorityConfig.label}
              </Text>
            )}
          </Button>
        )}
      </PopoverTrigger>
      <PopoverContent align="start" className="w-48 p-1 flex flex-col gap-1">
        {PRIORITIES.map((p) => (
          <div
            key={p.value}
            className={cn(
              'relative flex cursor-pointer select-none items-center gap-2 rounded-sm px-2 py-1 text-sm outline-none transition-colors hover:bg-accent hover:text-accent-foreground',
              priority === p.value && 'bg-accent text-accent-foreground'
            )}
            onClick={() => handleSelectPriority(p.value)}
          >
            <IconFlag strokeWidth={1.5} className={cn('w-4 h-4 shrink-0 fill-current', p.textColor)} />
            <Text as="span" className="font-medium">
              {p.label}
            </Text>
          </div>
        ))}
      </PopoverContent>
    </Popover>
  );
}

