import React from 'react';
import { IconPlus, IconTrash } from '@tabler/icons-react';
import { generateId } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Select, SelectTrigger, SelectValue, SelectContent, SelectItem } from '@/components/ui/select';
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs';
import { ActionArea } from '@/components/ui/ActionArea';
import { cn } from '@/lib/utils';
import { CalendarTypeButton } from './CalendarTypeButton';
import { DAY_MAP, DAY_OPTIONS, POS_MAP, POS_OPTIONS } from './RepeatRuleSubTabs';
import type { RepeatCustomFormState } from './RepeatCustomForm';

const MONTHS_SHORT = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const MONTHS_FULL = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
];

const SUB_TAB_TRIGGER_CLASS =
  'rounded-md text-xs h-6 data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-sm hover:bg-accent';

export interface RepeatYearRuleSectionProps {
  calendarType: 'solar' | 'lunar';
  yearTab: 'each' | 'on_the';
  yearEachMonth: number;
  yearEachDays: Record<number, number[]>;
  yearOnTheRows: Array<{ id: string; month: number; position: number; day: number }>;
  setState: (patch: Partial<RepeatCustomFormState>) => void;
}

export function RepeatYearRuleSection({
  calendarType,
  yearTab,
  yearEachMonth,
  yearEachDays,
  yearOnTheRows,
  setState,
}: RepeatYearRuleSectionProps) {
  const updateYearRow = (
    id: string,
    patch: Partial<{ month: number; position: number; day: number }>,
  ) => {
    setState({
      yearOnTheRows: yearOnTheRows.map((r) => (r.id === id ? { ...r, ...patch } : r)),
    });
  };

  const daysInSelectedMonth =
    calendarType === 'lunar'
      ? 30
      : new Date(new Date().getFullYear(), yearEachMonth + 1, 0).getDate();

  return (
    <Flex direction="col" gap="sm" className="mt-1">
      <Tabs
        value={yearTab}
        onValueChange={(v: 'each' | 'on_the') => setState({ yearTab: v })}
        className="w-full flex-col"
      >
        <TabsList className="w-full grid grid-cols-2 bg-muted p-1 h-8 rounded-lg mb-2">
          <TabsTrigger value="each" className={SUB_TAB_TRIGGER_CLASS}>
            Each
          </TabsTrigger>
          <TabsTrigger value="on_the" className={SUB_TAB_TRIGGER_CLASS}>
            On the
          </TabsTrigger>
        </TabsList>

        <TabsContent value="each" className="mt-0">
          <Flex direction="col" gap="sm">
            <Flex align="center" justify="between" className="px-1 mt-1">
              <Text as="label" className="text-xs font-semibold text-muted-foreground">
                Months of the year
              </Text>
              <CalendarTypeButton
                calendarType={calendarType}
                onUpdateCalendarType={(v) => setState({ calendarType: v })}
              />
            </Flex>
            <Box className="grid grid-cols-4 gap-1">
              {MONTHS_SHORT.map((m, i) => (
                <ActionArea
                  key={`year-month-${m}`}
                  className={cn(
                    'h-7 rounded-md text-xs font-medium transition-colors flex items-center justify-center',
                    yearEachMonth === i
                      ? 'bg-primary text-primary-foreground'
                      : 'bg-muted text-foreground hover:bg-accent',
                  )}
                  onClick={() => setState({ yearEachMonth: i })}
                >
                  {m}
                </ActionArea>
              ))}
            </Box>
            <Box className="grid grid-cols-7 gap-1 mt-2">
              {Array.from({ length: daysInSelectedMonth }, (_, i) => i + 1).map((day) => {
                const isSelected = Boolean(yearEachDays[yearEachMonth + 1]?.includes(day));
                return (
                  <ActionArea
                    key={`year-day-${day}`}
                    className={cn(
                      'h-7 rounded-md text-xs font-medium transition-colors flex items-center justify-center',
                      isSelected
                        ? 'bg-primary text-primary-foreground'
                        : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                    )}
                    onClick={() => {
                      const monthDays = yearEachDays[yearEachMonth + 1] || [];
                      setState({
                        yearEachDays: {
                          ...yearEachDays,
                          [yearEachMonth + 1]: isSelected
                            ? monthDays.filter((d) => d !== day)
                            : [...monthDays, day],
                        },
                      });
                    }}
                  >
                    {day}
                  </ActionArea>
                );
              })}
            </Box>
          </Flex>
        </TabsContent>

        <TabsContent value="on_the" className="mt-0">
          <Flex direction="col" gap="sm">
            <Flex align="center" justify="between" className="px-1 mt-1">
              <Text as="label" className="text-xs font-semibold text-muted-foreground">
                Specific rules
              </Text>
              <CalendarTypeButton
                calendarType={calendarType}
                onUpdateCalendarType={(v) => setState({ calendarType: v })}
              />
            </Flex>
            {yearOnTheRows.map((row) => (
              <Box key={row.id} className="px-1 space-y-1.5 border-b border-border/40 pb-2 last:border-b-0">
                <Flex align="center" gap="sm">
                  <Select
                    value={row.month.toString()}
                    onValueChange={(v) => updateYearRow(row.id, { month: parseInt(v, 10) })}
                  >
                    <SelectTrigger className="flex-1 h-8 border-border">
                      <SelectValue>{MONTHS_FULL[row.month - 1]}</SelectValue>
                    </SelectTrigger>
                    <SelectContent>
                      {MONTHS_FULL.map((m, i) => (
                        <SelectItem key={m} value={(i + 1).toString()}>
                          {m}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                  {yearOnTheRows.length > 1 && (
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7 shrink-0 text-muted-foreground hover:text-destructive"
                      onClick={() =>
                        setState({
                          yearOnTheRows: yearOnTheRows.filter((r) => r.id !== row.id),
                        })
                      }
                    >
                      <IconTrash className="h-3.5 w-3.5" />
                    </Button>
                  )}
                </Flex>
                <Flex align="center" gap="sm">
                  <Select
                    value={row.position.toString()}
                    onValueChange={(v) => updateYearRow(row.id, { position: parseInt(v, 10) })}
                  >
                    <SelectTrigger className="flex-1 h-8 border-border">
                      <SelectValue>{POS_MAP[row.position.toString()]}</SelectValue>
                    </SelectTrigger>
                    <SelectContent>
                      {POS_OPTIONS.map(([v, label]) => (
                        <SelectItem key={v} value={v}>
                          {label}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                  <Select
                    value={row.day.toString()}
                    onValueChange={(v) => updateYearRow(row.id, { day: parseInt(v, 10) })}
                  >
                    <SelectTrigger className="flex-1 h-8 border-border">
                      <SelectValue>{DAY_MAP[row.day.toString()]}</SelectValue>
                    </SelectTrigger>
                    <SelectContent>
                      {DAY_OPTIONS.map(([v, label]) => (
                        <SelectItem key={v} value={v}>
                          {label}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </Flex>
              </Box>
            ))}
            <Button
              variant="ghost"
              size="sm"
              className="h-7 justify-start px-2 text-xs text-muted-foreground hover:text-foreground"
              onClick={() =>
                setState({
                  yearOnTheRows: [
                    ...yearOnTheRows,
                    { id: generateId(), month: yearEachMonth + 1, position: 1, day: 1 },
                  ],
                })
              }
            >
              <IconPlus className="mr-1 h-3.5 w-3.5" /> Add rule
            </Button>
          </Flex>
        </TabsContent>
      </Tabs>
    </Flex>
  );
}
