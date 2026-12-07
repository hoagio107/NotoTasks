import { IconChartPie } from '@tabler/icons-react';
import React, { useMemo, useState } from 'react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { ViewToolbar } from '@/components/ui/view-toolbar';
import { useTasksStore, type Task } from '@notoplus/tasks';
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
  LineChart,
  Line,
} from 'recharts';

type DateRange = '7days' | '30days' | 'thisMonth' | 'thisYear';

interface ChartBucket {
  date: string;
  completed: number;
  new: number;
  overdue: number;
}

const DAY_MS = 24 * 60 * 60 * 1000;

const AXIS_PROPS = {
  tick: { fontSize: 12, fill: '#9ca3af', fontFamily: 'Inter, sans-serif' },
  tickLine: false,
  axisLine: { stroke: '#e5e7eb', strokeWidth: 1 },
};

const TOOLTIP_CONTENT_STYLE: React.CSSProperties = {
  backgroundColor: 'hsl(var(--tooltip))',
  color: 'hsl(var(--tooltip-foreground))',
  borderRadius: '8px',
  border: '1px solid hsl(var(--tooltip-border))',
  fontFamily: 'Inter, sans-serif',
  boxShadow: '0 10px 15px -3px rgba(0, 0, 0, 0.25), 0 4px 6px -2px rgba(0, 0, 0, 0.15)',
};

function formatDateBucketKey(date: Date, range: DateRange): string {
  if (range === 'thisYear') {
    return `${date.getFullYear()}-${(date.getMonth() + 1).toString().padStart(2, '0')}`;
  }
  return date.toISOString().split('T')[0];
}

function getDaysToGenerate(range: DateRange): number {
  if (range === '30days' || range === 'thisMonth') return 30;
  if (range === 'thisYear') return 12;
  return 7;
}

function initBuckets(now: Date, range: DateRange, count: number): Record<string, ChartBucket> {
  const dataMap: Record<string, ChartBucket> = {};
  if (range === 'thisYear') {
    for (let i = 11; i >= 0; i--) {
      const d = new Date(now.getFullYear(), now.getMonth() - i, 1);
      const key = formatDateBucketKey(d, range);
      dataMap[key] = { date: key, completed: 0, new: 0, overdue: 0 };
    }
    return dataMap;
  }

  for (let i = count - 1; i >= 0; i--) {
    const d = new Date();
    d.setDate(d.getDate() - i);
    const key = formatDateBucketKey(d, range);
    dataMap[key] = { date: key, completed: 0, new: 0, overdue: 0 };
  }
  return dataMap;
}

function incrementBucketField(
  dataMap: Record<string, ChartBucket>,
  timestamp: number,
  range: DateRange,
  field: 'new' | 'completed' | 'overdue',
) {
  const key = formatDateBucketKey(new Date(timestamp), range);
  if (dataMap[key]) {
    dataMap[key][field] += 1;
  }
}

function recordTaskStats(
  task: Task,
  dataMap: Record<string, ChartBucket>,
  range: DateRange,
  startTimestamp: number,
  nowMs: number,
) {
  if (task.createdAt >= startTimestamp) {
    incrementBucketField(dataMap, task.createdAt, range, 'new');
  }
  if (task.completed && task.updatedAt >= startTimestamp) {
    incrementBucketField(dataMap, task.updatedAt, range, 'completed');
  }
  const isOverdueInRange =
    !task.completed &&
    task.dueDate !== undefined &&
    task.dueDate < nowMs &&
    task.dueDate >= startTimestamp;
  if (isOverdueInRange && task.dueDate !== undefined) {
    incrementBucketField(dataMap, task.dueDate, range, 'overdue');
  }
}

function computeChartBuckets(tasks: Task[], range: DateRange): ChartBucket[] {
  const now = new Date();
  const nowMs = now.getTime();
  const daysToGenerate = getDaysToGenerate(range);
  const dataMap = initBuckets(now, range, daysToGenerate);
  const startTimestamp =
    range === 'thisYear'
      ? new Date(now.getFullYear(), now.getMonth() - 11, 1).getTime()
      : nowMs - daysToGenerate * DAY_MS;

  for (const task of tasks) {
    recordTaskStats(task, dataMap, range, startTimestamp, nowMs);
  }
  return Object.values(dataMap);
}

function formatXAxis(tickItem: string): string {
  if (tickItem.length === 7) {
    const [year, month] = tickItem.split('-');
    const date = new Date(parseInt(year, 10), parseInt(month, 10) - 1, 1);
    return date.toLocaleDateString('en-US', { month: 'short' });
  }
  if (tickItem.length === 10) {
    const [year, month, day] = tickItem.split('-');
    const date = new Date(parseInt(year, 10), parseInt(month, 10) - 1, parseInt(day, 10));
    return date.toLocaleDateString('en-US', { day: 'numeric', month: 'short' });
  }
  return tickItem;
}

function formatYAxis(tickItem: number): string {
  if (tickItem >= 1000) {
    return `${(tickItem / 1000).toFixed(1).replace(/\.0$/, '')}k`;
  }
  return tickItem.toString();
}

function renderChartLegend(props: { payload?: ReadonlyArray<{ value?: unknown; color?: string }> }) {
  return (
    <Box as="ul" className="flex justify-center gap-8 mt-4">
      {props.payload?.map((entry) => (
        <Box
          as="li"
          key={String(entry.value || entry.color)}
          className="flex items-center gap-2 text-sm text-muted-foreground font-inter"
        >
          <Box className="w-3 h-3 rounded-full" style={{ backgroundColor: entry.color }} />
          {String(entry.value ?? '')}
        </Box>
      ))}
    </Box>
  );
}

export function StatisticsView() {
  const tasks = useTasksStore((s) => s.tasks);
  const [range, setRange] = useState<DateRange>('7days');
  const [chartType, setChartType] = useState<'bar' | 'line'>('bar');

  const chartData = useMemo(() => computeChartBuckets(tasks, range), [tasks, range]);

  return (
    <Box className="flex-1 flex flex-col h-full overflow-hidden bg-background relative">
      <ViewToolbar
        className="border-none px-8"
        title={
          <Flex align="center" gap="md">
            <IconChartPie className="w-5 h-5" />
            <Text variant="h3" weight="bold">
              Statistics
            </Text>
          </Flex>
        }
      >
        <Flex align="center" gap="md">
          <Flex className="bg-muted rounded-lg p-1">
            <Button size="sm" variant={range === '7days' ? 'default' : 'ghost'} onClick={() => setRange('7days')}>
              7 Days
            </Button>
            <Button size="sm" variant={range === '30days' ? 'default' : 'ghost'} onClick={() => setRange('30days')}>
              30 Days
            </Button>
            <Button size="sm" variant={range === 'thisYear' ? 'default' : 'ghost'} onClick={() => setRange('thisYear')}>
              Year
            </Button>
          </Flex>
          <Flex className="bg-muted rounded-lg p-1 ml-4">
            <Button size="sm" variant={chartType === 'bar' ? 'default' : 'ghost'} onClick={() => setChartType('bar')}>
              Bar
            </Button>
            <Button size="sm" variant={chartType === 'line' ? 'default' : 'ghost'} onClick={() => setChartType('line')}>
              Line
            </Button>
          </Flex>
        </Flex>
      </ViewToolbar>
      <Box className="w-full h-px bg-border shrink-0" />

      <Box className="flex-1 overflow-y-auto px-8 py-6">
        <Box style={{ height: 400 }} className="w-full p-6 bg-muted border border-border rounded-xl">
          <ResponsiveContainer width="100%" height="100%">
            {chartType === 'bar' ? (
              <BarChart data={chartData} margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
                <CartesianGrid strokeDasharray="3 3" opacity="0.2" />
                <XAxis dataKey="date" tickFormatter={formatXAxis} {...AXIS_PROPS} />
                <YAxis tickFormatter={formatYAxis} {...AXIS_PROPS} />
                <Tooltip contentStyle={TOOLTIP_CONTENT_STYLE} labelFormatter={(label) => formatXAxis(label as string)} />
                <Legend content={renderChartLegend} />
                <Bar dataKey="completed" name="Completed" fill="#10b981" radius={[4, 4, 0, 0]} />
                <Bar dataKey="new" name="New Tasks" fill="#3b82f6" radius={[4, 4, 0, 0]} />
                <Bar dataKey="overdue" name="Overdue" fill="#ef4444" radius={[4, 4, 0, 0]} />
              </BarChart>
            ) : (
              <LineChart data={chartData} margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
                <CartesianGrid strokeDasharray="3 3" opacity="0.2" />
                <XAxis dataKey="date" tickFormatter={formatXAxis} {...AXIS_PROPS} />
                <YAxis tickFormatter={formatYAxis} {...AXIS_PROPS} />
                <Tooltip contentStyle={TOOLTIP_CONTENT_STYLE} labelFormatter={(label) => formatXAxis(label as string)} />
                <Legend content={renderChartLegend} />
                <Line type="monotone" dataKey="completed" name="Completed" stroke="#10b981" strokeWidth={2} />
                <Line type="monotone" dataKey="new" name="New Tasks" stroke="#3b82f6" strokeWidth={2} />
                <Line type="monotone" dataKey="overdue" name="Overdue" stroke="#ef4444" strokeWidth={2} />
              </LineChart>
            )}
          </ResponsiveContainer>
        </Box>
      </Box>
    </Box>
  );
}
