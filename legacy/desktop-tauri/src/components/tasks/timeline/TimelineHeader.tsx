import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { Text } from '@/components/ui/Text';
import { IconCalendarEvent, IconChevronUp, IconChevronDown, IconMoon } from '@tabler/icons-react';
import { TaskToolbar } from '../TaskToolbar';

interface TimelineHeaderProps {
  taskCount: number;
  isCalendarExpanded: boolean;
  setIsCalendarExpanded: (expanded: boolean) => void;
  isToday: boolean;
  formattedSelectedDate: string;
  lunarDateInfo: string | null;
  isSelectingMode?: boolean;
  onToggleSelectMode?: () => void;
}

export function TimelineHeader({
  taskCount,
  isCalendarExpanded,
  setIsCalendarExpanded,
  isToday,
  formattedSelectedDate,
  lunarDateInfo,
  isSelectingMode,
  onToggleSelectMode
}: TimelineHeaderProps) {
  return (
    <Flex align="center" justify="between" className="mb-6 shrink-0 pr-4">
      <Flex align="center" gap="sm">
        <Button 
          variant="ghost" 
          size="icon" 
          className="text-muted-foreground hover:text-foreground hover:bg-accent group relative overflow-hidden active:scale-95"
          onClick={() => setIsCalendarExpanded(!isCalendarExpanded)}
        >
          <Flex align="center" justify="center" className="absolute inset-0 transition-opacity duration-200 group-hover:opacity-0">
            <IconCalendarEvent className="w-5 h-5" />
          </Flex>
          <Flex align="center" justify="center" className="absolute inset-0 opacity-0 transition-opacity duration-200 group-hover:opacity-100">
            {isCalendarExpanded ? <IconChevronUp className="w-5 h-5" /> : <IconChevronDown className="w-5 h-5" />}
          </Flex>
        </Button>
        <Text size="xl" weight="medium">{isToday ? 'Today' : formattedSelectedDate}</Text>
        <Flex align="center" justify="center" className="min-w-6 h-6 px-1.5 rounded-md bg-background border border-border shadow-sm text-xs font-medium text-foreground">
          {taskCount}
        </Flex>
      </Flex>
      
      <Flex align="center" gap="md">
        {lunarDateInfo && (
          <Flex align="center" gap="xs">
            <IconMoon className="w-3 h-3" />
            <Text size="sm" className="text-muted-foreground">{lunarDateInfo}</Text>
          </Flex>
        )}
        <TaskToolbar 
          buttonVariant="outline"
          hideKanbanView 
          isSelectingMode={isSelectingMode}
          onToggleSelectMode={onToggleSelectMode}
        />
      </Flex>
    </Flex>
  );
}
