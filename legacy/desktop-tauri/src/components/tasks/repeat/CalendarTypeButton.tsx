import React from 'react';
import { IconSun, IconMoon } from '@tabler/icons-react';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';

interface CalendarTypeButtonProps {
  calendarType: 'solar' | 'lunar';
  onUpdateCalendarType: (val: 'solar' | 'lunar') => void;
}

export function CalendarTypeButton({ calendarType, onUpdateCalendarType }: CalendarTypeButtonProps) {
  return (
    <Button
      variant="ghost"
      size="sm"
      className="h-7 text-xs rounded-full px-3 text-muted-foreground hover:text-foreground hover:bg-muted active:scale-95"
      onClick={() => onUpdateCalendarType(calendarType === 'solar' ? 'lunar' : 'solar')}
    >
      {calendarType === 'solar' ? (
        <Flex align="center" gap="sm">
          <IconSun className="w-4 h-4 -primary" /> Solar
        </Flex>
      ) : (
        <Flex align="center" gap="sm">
          <IconMoon className="w-4 h-4 -primary" /> Lunar
        </Flex>
      )}
    </Button>
  );
}
