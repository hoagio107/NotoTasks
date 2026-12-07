import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Button } from '@/components/ui/button';
import { IconChevronLeft, IconChevronRight, IconCalendarEvent } from '@tabler/icons-react';
import { getMonday } from './useTimelineCalendar';
import { TaskDatePickerPopover } from '../TaskDatePickerPopover';

interface TimelineDateNavProps {
  currentMonthYear: string;
  selectedDate: Date;
  isDatePickerOpen: boolean;
  setIsDatePickerOpen: (open: boolean) => void;
  prevWeek: () => void;
  nextWeek: () => void;
  setSelectedDate: (date: Date) => void;
  setCurrentWeekStart: (date: Date) => void;
  handleQuickAction?: (action: 'today' | 'tomorrow' | 'next-week' | 'next-month') => void;
  isSelectingMode?: boolean;
  onToggleSelectMode?: () => void;
}

export function TimelineDateNav({
  currentMonthYear,
  selectedDate,
  isDatePickerOpen,
  setIsDatePickerOpen,
  prevWeek,
  nextWeek,
  setSelectedDate,
  setCurrentWeekStart,
  
}: TimelineDateNavProps) {
  return (
    <Flex justify="between" align="center" className="mb-3 shrink-0">
      <Flex align="center" gap="sm">
        <Button variant="ghost" size="sm" className="w-8 h-8 p-0" onClick={prevWeek}>
          <IconChevronLeft strokeWidth={1.5} className="w-4 h-4" />
        </Button>
        <TaskDatePickerPopover
          open={isDatePickerOpen}
          onOpenChange={setIsDatePickerOpen}
          scheduledDate={selectedDate.getTime()}
          hasTime={false}
          showExtraOptions={false}
          showMultidayToggle={false}
          showFooter={false}
          onChange={(ts) => {
            if (ts) {
              const newDate = new Date(ts);
              setSelectedDate(newDate);
              setCurrentWeekStart(getMonday(newDate));
            }
          }}
          onUpdateReminders={() => {}}
          onUpdateRepeatConfig={() => {}}
          onUpdateDuration={() => {}}
        >
          <Button variant="ghost" size="sm" className="data-[state=open]:bg-accent font-semibold hover:bg-accent active:scale-95">
            <IconCalendarEvent className="w-4 h-4 mr-2" />
            {currentMonthYear}
          </Button>
        </TaskDatePickerPopover>
        <Button variant="ghost" size="sm" className="w-8 h-8 p-0" onClick={nextWeek}>
          <IconChevronRight strokeWidth={1.5} className="w-4 h-4" />
        </Button>
      </Flex>
    </Flex>
  );
}
