import React, { useMemo, useState } from 'react';
import {
  computeTaskStatistics,
  useTasksStore,
  type StatsMetric,
  type StatsTimeframe,
} from '@notoplus/tasks';
import {
  AppScrollView,
  AppText,
  BarChart,
  LineChart,
  Row,
  Screen,
  SegmentedControl,
  Stack,
  Surface,
} from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import type { SemanticTone } from '@/constants/theme';
import { useAppStrings } from '@/i18n';

export interface StatisticsScreenProps {
  onBack?: () => void;
}

type ChartStyle = 'bar' | 'line';

const METRIC_TONE: Record<StatsMetric, SemanticTone> = {
  completed: 'success',
  created: 'info',
  overdue: 'destructive',
};

interface KpiCardProps {
  label: string;
  value: string;
  tone: SemanticTone;
}

const KpiCard: React.FC<KpiCardProps> = ({ label, value, tone }) => (
  <Surface variant="card" radius="xl" className="flex-1 p-3.5 gap-1">
    <AppText variant="caption" tone="muted" numberOfLines={1}>{label}</AppText>
    <AppText variant="title" weight="bold" tone={tone}>{value}</AppText>
  </Surface>
);

export const StatisticsScreen: React.FC<StatisticsScreenProps> = ({ onBack }) => {
  const t = useAppStrings();
  const tasks = useTasksStore((s) => s.tasks);

  const [metric, setMetric] = useState<StatsMetric>('completed');
  const [timeframe, setTimeframe] = useState<StatsTimeframe>('7d');
  const [chartStyle, setChartStyle] = useState<ChartStyle>('bar');

  const stats = useMemo(
    () => computeTaskStatistics(tasks, metric, timeframe, Date.now(), t.calendar.monthsShort),
    [tasks, metric, timeframe, t.calendar.monthsShort],
  );
  const tone = METRIC_TONE[metric];

  return (
    <Screen>
      <WorkspaceSubHeader
        title={t.stats.title}
        subtitle={t.workspace.statsDesc}
        onBack={onBack}
      />

      <AppScrollView className="px-4 pt-3" contentContainerClassName="pb-20">
        <Stack gap="md">
          <Row gap="sm">
            <KpiCard label={t.stats.metricCompleted} value={String(stats.totalCompleted)} tone="success" />
            <KpiCard label={t.stats.kpiPending} value={String(stats.totalPending)} tone="info" />
          </Row>

          <Row gap="sm">
            <KpiCard label={t.stats.metricOverdue} value={String(stats.totalOverdue)} tone="destructive" />
            <KpiCard label={t.stats.kpiCompletionRate} value={`${stats.completionRate}%`} tone="primary" />
          </Row>

          <Surface variant="card" radius="xl" className="p-3.5 gap-3">
            <SegmentedControl
              value={metric}
              onChange={setMetric}
              options={[
                { id: 'completed', label: t.stats.metricCompleted },
                { id: 'created', label: t.stats.metricCreated },
                { id: 'overdue', label: t.stats.metricOverdue },
              ]}
            />
            <SegmentedControl
              size="xs"
              value={timeframe}
              onChange={setTimeframe}
              options={[
                { id: '7d', label: t.stats.range7d },
                { id: '30d', label: t.stats.range30d },
                { id: 'year', label: t.stats.rangeYear },
              ]}
            />
            <SegmentedControl
              size="xs"
              value={chartStyle}
              onChange={setChartStyle}
              options={[
                { id: 'bar', label: t.stats.chartBar, icon: 'bar-chart' },
                { id: 'line', label: t.stats.chartLine, icon: 'trending-up' },
              ]}
            />
            {chartStyle === 'bar' ? (
              <BarChart points={stats.points} tone={tone} />
            ) : (
              <LineChart points={stats.points} tone={tone} />
            )}
          </Surface>
        </Stack>
      </AppScrollView>
    </Screen>
  );
};
