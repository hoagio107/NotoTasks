import React from 'react';
import { IconPlus, IconTrash } from '@tabler/icons-react';
import { generateId } from '@notoplus/tasks';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Select, SelectTrigger, SelectValue, SelectContent, SelectItem } from '@/components/ui/select';
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs';
import { Checkbox } from '@/components/ui/checkbox';
import { ActionArea } from '@/components/ui/ActionArea';
import { cn } from '@/lib/utils';
import { CalendarTypeButton } from './CalendarTypeButton';
import type { RepeatCustomFormState } from './RepeatCustomForm';

export const POS_OPTIONS: Array<[string, string]> = [
  ['1', 'First'],
  ['2', 'Second'],
  ['3', 'Third'],
  ['4', 'Fourth'],
  ['5', 'Fifth'],
  ['-1', 'Last'],
];

export const DAY_OPTIONS: Array<[string, string]> = [
  ['1', 'Monday'],
  ['2', 'Tuesday'],
  ['3', 'Wednesday'],
  ['4', 'Thursday'],
  ['5', 'Friday'],
  ['6', 'Saturday'],
  ['0', 'Sunday'],
];

export const POS_MAP = Object.fromEntries(POS_OPTIONS);
export const DAY_MAP = Object.fromEntries(DAY_OPTIONS);

interface RepeatMonthRuleSectionProps {
  calendarType: 'solar' | 'lunar';
  monthTab: 'each' | 'on_the';
  monthEachDays: number[];
  skipWeekends: boolean;
  monthOnTheRows: Array<{ id: string; position: number; day: number }>;
  setState: (patch: Partial<RepeatCustomFormState>) => void;
}

export function RepeatMonthRuleSection({
  calendarType,
  monthTab,
  monthEachDays,
  skipWeekends,
  monthOnTheRows,
  setState,
}: RepeatMonthRuleSectionProps) {
  const updateRow = (id: string, patch: Partial<{ position: number; day: number }>) => {
    setState({
      monthOnTheRows: monthOnTheRows.map((r) => (r.id === id ? { ...r, ...patch } : r)),
    });
  };

  return (
    <Flex direction="col" gap="sm" className="mt-1">
      <Tabs
        value={monthTab}
        onValueChange={(v: 'each' | 'on_the') => setState({ monthTab: v })}
        className="w-full flex-col"
      >
        <TabsList className="w-full grid grid-cols-2 bg-muted p-1 h-8 rounded-lg mb-2">
          <TabsTrigger
            value="each"
            className="rounded-md text-xs h-6 data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-sm hover:bg-accent"
          >
            Each
          </TabsTrigger>
          <TabsTrigger
            value="on_the"
            className="rounded-md text-xs h-6 data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-sm hover:bg-accent"
          >
            On the
          </TabsTrigger>
        </TabsList>

        <TabsContent value="each" className="mt-0">
          <Flex direction="col" gap="sm">
            <Flex align="center" justify="between" className="px-1 mt-1">
              <Text as="label" className="text-xs font-semibold text-muted-foreground">
                Days of the month
              </Text>
              <CalendarTypeButton
                calendarType={calendarType}
                onUpdateCalendarType={(v) => setState({ calendarType: v })}
              />
            </Flex>
            <Box className="grid grid-cols-7 gap-1">
              {Array.from({ length: calendarType === 'lunar' ? 30 : 31 }, (_, i) => i + 1).map(
                (day) => {
                  const isSelected = monthEachDays.includes(day);
                  return (
                    <ActionArea
                      key={`month-day-${day}`}
                      className={cn(
                        'h-7 rounded-md text-xs font-medium transition-colors flex items-center justify-center',
                        isSelected
                          ? 'bg-primary text-primary-foreground'
                          : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                      )}
                      onClick={() =>
                        setState({
                          monthEachDays: isSelected
                            ? monthEachDays.filter((d) => d !== day)
                            : [...monthEachDays, day],
                        })
                      }
                    >
                      {day}
                    </ActionArea>
                  );
                },
              )}
            </Box>
            <Flex align="center" gap="sm" className="mt-1 px-1">
              <Checkbox
                id="month-skip-weekends"
                checked={skipWeekends}
                onCheckedChange={(c) => setState({ skipWeekends: Boolean(c) })}
              />
              <Text
                as="label"
                htmlFor="month-skip-weekends"
                className="text-xs text-foreground font-medium leading-none"
              >
                Skip weekends
              </Text>
            </Flex>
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
            {monthOnTheRows.map((row) => (
              <Flex key={row.id} align="center" gap="sm" className="px-1">
                <Select
                  value={row.position.toString()}
                  onValueChange={(v) => updateRow(row.id, { position: parseInt(v, 10) })}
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
                  onValueChange={(v) => updateRow(row.id, { day: parseInt(v, 10) })}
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
                {monthOnTheRows.length > 1 && (
                  <Button
                    variant="ghost"
                    size="icon"
                    className="h-7 w-7 shrink-0 text-muted-foreground hover:text-destructive"
                    onClick={() =>
                      setState({
                        monthOnTheRows: monthOnTheRows.filter((r) => r.id !== row.id),
                      })
                    }
                  >
                    <IconTrash className="h-3.5 w-3.5" />
                  </Button>
                )}
              </Flex>
            ))}
            <Button
              variant="ghost"
              size="sm"
              className="h-7 justify-start px-2 text-xs text-muted-foreground hover:text-foreground"
              onClick={() =>
                setState({
                  monthOnTheRows: [
                    ...monthOnTheRows,
                    { id: generateId(), position: 1, day: 1 },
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

export { RepeatYearRuleSection } from './RepeatYearRuleSection';
export type { RepeatYearRuleSectionProps } from './RepeatYearRuleSection';

