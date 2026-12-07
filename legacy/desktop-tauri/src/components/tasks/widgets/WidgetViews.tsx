import {
  IconChevronLeft,
  IconChevronRight,
  IconMoon,
  IconCalendarEvent,
} from '@tabler/icons-react';
import React, { useState, useMemo } from 'react';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Text } from '@/components/ui/Text';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Popover, PopoverTrigger, PopoverContent } from '@/components/ui/popover';
import { Calendar } from '@/components/ui/calendar';
import { CalendarDayItem } from '../CalendarDayItem';
import { WidgetTaskItem } from './WidgetTaskItem';
import { TaskToolbar } from '../TaskToolbar';
import {
  formatLunarDayBadge,
  startOfDay,
  startOfDayDate,
  useTasksStore,
  type Task,
} from '@notoplus/tasks';
import { useTranslation } from '@/i18n';
import {
  groupWidgetTasksIntoTimeBlocks,
  WidgetTimeBlockList,
} from './widgetViewTimeBlocks';

const DAYS_OF_WEEK = ['SUN', 'MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT'];

function getMonday(d: Date): Date {
  const date = startOfDayDate(d);
  const day = date.getDay();
  const diff = date.getDate() - day + (day === 0 ? -6 : 1);
  date.setDate(diff);
  return startOfDayDate(date);
}

export function WidgetTimelineView({
  tasks,
  showCompleted,
  defaultMode = 'week',
  widgetId,
}: {
  tasks: Task[];
  showCompleted: boolean;
  defaultMode?: 'week' | 'month';
  widgetId?: string;
}) {
  const showLunarCalendar = useTasksStore((s) => s.showLunarCalendar);
  const groupByTimeBlock = useTasksStore((s) => s.groupByTimeBlock);
  const { locale, t } = useTranslation();

  const [isDatePickerOpen, setIsDatePickerOpen] = useState(false);
  const viewMode = defaultMode;

  const today = useMemo(() => startOfDayDate(new Date()), []);
  const [selectedDate, setSelectedDate] = useState<Date>(() => new Date(today));
  const [currentWeekStart, setCurrentWeekStart] = useState<Date>(() => getMonday(today));

  const weekDays = useMemo(() => {
    return Array.from({ length: 7 }, (_, i) => {
      const d = new Date(currentWeekStart);
      d.setDate(d.getDate() + i);
      return {
        date: d,
        dayName: DAYS_OF_WEEK[d.getDay()],
        dateNum: d.getDate(),
      };
    });
  }, [currentWeekStart]);

  const currentMonthYear = useMemo(
    () => selectedDate.toLocaleDateString('en-US', { month: 'short', year: 'numeric' }),
    [selectedDate],
  );

  const formattedSelectedDate = useMemo(
    () =>
      selectedDate.toLocaleDateString('en-US', {
        weekday: 'long',
        month: 'short',
        day: 'numeric',
      }),
    [selectedDate],
  );

  const lunarDateInfo = useMemo(() => {
    if (!showLunarCalendar) return null;
    try {
      const badge = formatLunarDayBadge(selectedDate, { locale, shouldAlwaysIncludeMonth: true });
      return `${t.tasks.lunarPrefix} ${badge}`;
    } catch (e) {
      console.error(e);
      return null;
    }
  }, [selectedDate, showLunarCalendar, locale, t.tasks.lunarPrefix]);

  const isSelected = (d: Date) => d.getTime() === selectedDate.getTime();
  const isToday = (d: Date) => d.getTime() === today.getTime();

  const shiftWeek = (deltaDays: number) => {
    const nextWeekStart = new Date(currentWeekStart);
    nextWeekStart.setDate(nextWeekStart.getDate() + deltaDays);
    setCurrentWeekStart(nextWeekStart);

    const nextSelected = new Date(selectedDate);
    nextSelected.setDate(nextSelected.getDate() + deltaDays);
    setSelectedDate(nextSelected);
  };

  const handleQuickAction = (action: 'today' | 'tomorrow' | 'next-week' | 'next-month') => {
    const d = startOfDayDate(new Date());
    if (action === 'tomorrow') d.setDate(d.getDate() + 1);
    else if (action === 'next-week') d.setDate(d.getDate() + 7);
    else if (action === 'next-month') d.setMonth(d.getMonth() + 1);

    setSelectedDate(d);
    setCurrentWeekStart(getMonday(d));
    setIsDatePickerOpen(false);
  };

  const tasksForSelectedDate = useMemo(() => {
    const currentMs = selectedDate.getTime();
    return tasks
      .filter((task) => {
        if (!task.scheduledDate) return false;
        if (!showCompleted && task.completed) return false;
        const startMs = startOfDay(task.scheduledDate);
        const endMs = startOfDay(task.dueDate ?? task.scheduledDate);
        return currentMs >= startMs && currentMs <= endMs;
      })
      .sort((a, b) => (a.scheduledDate ?? 0) - (b.scheduledDate ?? 0));
  }, [tasks, selectedDate, showCompleted]);

  const timeBlocks = useMemo(() => {
    if (!groupByTimeBlock) return null;
    return groupWidgetTasksIntoTimeBlocks(tasksForSelectedDate, selectedDate);
  }, [tasksForSelectedDate, groupByTimeBlock, selectedDate]);

  return (
    <Box className="px-3 pt-2 h-full flex flex-col overflow-hidden">
      <Flex align="center" justify="between" className="mb-4 shrink-0">
        <Flex align="center" gap="xs">
          <Button variant="ghost" size="sm" className="w-8 h-8 p-0" onClick={() => shiftWeek(-7)}>
            <IconChevronLeft strokeWidth={1.5} className="w-4 h-4" />
          </Button>
          <Popover open={isDatePickerOpen} onOpenChange={setIsDatePickerOpen}>
            <PopoverTrigger asChild>
              <Button
                variant="ghost"
                size="sm"
                className="data-[state=open]:bg-accent font-semibold px-2 hover:bg-accent active:scale-95"
              >
                <IconCalendarEvent className="w-4 h-4 mr-2" />
                {currentMonthYear}
              </Button>
            </PopoverTrigger>
            <PopoverContent className="w-auto flex" align="center">
              <Flex direction="col" className="p-3 border-r border-border gap-1 shrink-0 bg-muted rounded-l-md">
                <Text size="xs" weight="medium" className="mb-2 text-muted-foreground px-2">
                  Quick actions
                </Text>
                <Button variant="ghost" size="sm" className="justify-start text-sm font-medium" onClick={() => handleQuickAction('today')}>
                  Today
                </Button>
                <Button variant="ghost" size="sm" className="justify-start text-sm font-medium" onClick={() => handleQuickAction('tomorrow')}>
                  Tomorrow
                </Button>
                <Button variant="ghost" size="sm" className="justify-start text-sm font-medium" onClick={() => handleQuickAction('next-week')}>
                  Next week
                </Button>
                <Button variant="ghost" size="sm" className="justify-start text-sm font-medium" onClick={() => handleQuickAction('next-month')}>
                  Next month
                </Button>
              </Flex>
              <Calendar
                mode="single"
                selected={selectedDate}
                onSelect={(date) => {
                  if (date) {
                    setSelectedDate(date);
                    setCurrentWeekStart(getMonday(date));
                    setIsDatePickerOpen(false);
                  }
                }}
                initialFocus
                className="bg-muted rounded-r-md"
              />
            </PopoverContent>
          </Popover>
          <Button variant="ghost" size="sm" className="w-8 h-8 p-0" onClick={() => shiftWeek(7)}>
            <IconChevronRight strokeWidth={1.5} className="w-4 h-4" />
          </Button>
        </Flex>
        <TaskToolbar hideKanbanView hideProjectFilter />
      </Flex>

      {viewMode === 'week' && (
        <Box className="shrink-0 transition-all duration-300 mb-2">
          <Box className="grid grid-cols-7 gap-1">
            {weekDays.map((day) => (
              <CalendarDayItem
                key={day.date.toISOString()}
                day={day}
                selected={isSelected(day.date)}
                isToday={isToday(day.date)}
                showLunar={showLunarCalendar}
                onSelect={() => setSelectedDate(day.date)}
              />
            ))}
          </Box>
        </Box>
      )}

      {viewMode === 'month' && (
        <Box className="shrink-0 mb-1 flex justify-center bg-transparent">
          <Calendar
            mode="single"
            selected={selectedDate}
            month={currentWeekStart}
            onMonthChange={(date) => setCurrentWeekStart(getMonday(date))}
            onSelect={(date) => {
              if (date) {
                setSelectedDate(date);
                setCurrentWeekStart(getMonday(date));
              }
            }}
            className="w-full !bg-transparent rounded-xl"
            classNames={{
              month_caption: 'hidden',
              nav: 'hidden',
              months: 'w-full',
              month: 'w-full flex flex-col gap-2',
              weekdays: 'flex w-full mb-3',
              weekday: 'text-muted-foreground flex-1 font-medium text-[0.85rem] text-center',
              week: 'flex w-full mt-1',
              day: 'flex-1 relative p-0 text-center',
            }}
          />
        </Box>
      )}

      <Flex align="center" gap="md" className="mb-4 shrink-0 px-1">
        <Text size="md" weight="medium">
          {isToday(selectedDate) ? 'Today' : formattedSelectedDate}
        </Text>
        <Badge variant="secondary" className="px-2">
          {tasksForSelectedDate.length}
        </Badge>
        {lunarDateInfo && (
          <Flex align="center" gap="xs" className="ml-auto">
            <IconMoon className="w-3 h-3" />
            <Text size="xs" className="text-muted-foreground">
              {lunarDateInfo}
            </Text>
          </Flex>
        )}
      </Flex>

      <Box className="flex-1 overflow-y-auto pb-4 pr-1 no-scrollbar">
        {tasksForSelectedDate.length === 0 ? (
          <Text size="sm" className="text-muted-foreground italic text-center mt-8">
            No tasks
          </Text>
        ) : timeBlocks ? (
          <WidgetTimeBlockList blocks={timeBlocks} allTasks={tasks} widgetId={widgetId} />
        ) : (
          <Flex direction="col" gap="sm">
            {tasksForSelectedDate.map((task, idx) => (
              <WidgetTaskItem
                key={task.id}
                task={task}
                allTasks={tasks}
                widgetId={widgetId}
                isLastItem={idx === tasksForSelectedDate.length - 1}
              />
            ))}
          </Flex>
        )}
      </Box>
    </Box>
  );
}
