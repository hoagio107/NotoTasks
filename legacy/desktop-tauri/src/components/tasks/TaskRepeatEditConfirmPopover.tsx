import { IconRepeat} from '@tabler/icons-react';




import React from 'react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';


interface TaskRepeatEditConfirmPopoverProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onConfirmInstance: () => void;
  onConfirmBase: () => void;
  children: React.ReactNode;
}

export function TaskRepeatEditConfirmPopover({ open, onOpenChange, onConfirmInstance, onConfirmBase, children }: TaskRepeatEditConfirmPopoverProps) {
  return (
    <Popover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>
        {children}
      </PopoverTrigger>
      <PopoverContent  className="w-80 z-50" side="bottom" align="end">
        <Flex direction="col" className="gap-4">
          <Flex align="start" className="gap-3">
            <Flex
              align="center"
              justify="center"
              className="mt-1 shrink-0 rounded-full bg-background/10 w-8 h-8 text-foreground-solid"
            >
              <IconRepeat strokeWidth={1.5} className="h-4 w-4" />
            </Flex>
            <Flex direction="col" className="flex-1 gap-1">
              <Text size="sm" weight="semibold" className="block text-foreground">
                Edit Repeating Task
              </Text>
              <Text size="xs" className="text-muted-foreground leading-snug">
                This task is part of a repeating series. Edit this occurrence or all future ones?
              </Text>
            </Flex>
          </Flex>

          <Flex direction="col" className="gap-2">
            <Button
              variant="secondary"
              className="w-full justify-start h-auto py-2 px-3 text-left border-border hover:border-ring hover:bg-background/5 transition-colors whitespace-normal active:scale-95"
              onClick={onConfirmInstance}
            >
              <Flex direction="col" gap="xs" className="w-full">
                <Text size="sm" weight="medium" className="text-foreground">This occurrence only</Text>
              </Flex>
            </Button>
            
            <Button
              variant="secondary"
              className="w-full justify-start h-auto py-2 px-3 text-left border-border hover:border-ring hover:bg-background/5 transition-colors whitespace-normal active:scale-95"
              onClick={onConfirmBase}
            >
              <Flex direction="col" gap="xs" className="w-full">
                <Text size="sm" weight="medium" className="text-foreground">All future occurrences</Text>
              </Flex>
            </Button>
          </Flex>
          
        </Flex>
      </PopoverContent>
    </Popover>
  );
}
