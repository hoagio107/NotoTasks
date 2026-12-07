import { useMemo } from 'react';
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  Legend,
  Line,
  LineChart,
  Pie,
  PieChart,
  PolarAngleAxis,
  PolarGrid,
  PolarRadiusAxis,
  Radar,
  RadarChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import {
  DEFAULT_COLORS,
  toNumericValue,
  type ChartData,
  type ChartType,
} from './chartTypes';

export interface ChartRechartsRendererProps {
  type: ChartType;
  data: ChartData;
  isDark?: boolean;
}

export default function ChartRechartsRenderer({
  type,
  data,
  isDark = false,
}: ChartRechartsRendererProps) {
  const textColor = isDark ? 'rgba(255,255,255,0.72)' : 'rgba(0,0,0,0.65)';
  const gridColor = isDark ? 'rgba(255,255,255,0.12)' : 'rgba(0,0,0,0.08)';

  const tooltipContentStyle = useMemo(
    () => ({
      backgroundColor: isDark ? '#1e1e2e' : '#ffffff',
      color: isDark ? '#e2e8f0' : '#1a202c',
      borderColor: isDark ? '#334155' : '#e2e8f0',
      borderRadius: 8,
      fontSize: 12,
    }),
    [isDark],
  );

  const tabularRows = useMemo(
    () =>
      data.labels.map((label, rowIndex) => {
        const record: Record<string, string | number> = { label };
        data.datasets.forEach((ds, dsIndex) => {
          record[`series_${dsIndex}`] = toNumericValue(ds.data[rowIndex]);
        });
        return record;
      }),
    [data],
  );

  const pieSlices = useMemo(() => {
    const primarySeries = data.datasets[0];
    return data.labels.map((label, idx) => ({
      name: label,
      value: Math.max(0, toNumericValue(primarySeries?.data[idx])),
      fill: DEFAULT_COLORS[idx % DEFAULT_COLORS.length],
    }));
  }, [data]);

  if (type === 'pie' || type === 'doughnut') {
    return (
      <ResponsiveContainer width="100%" height="100%">
        <PieChart>
          <Pie
            data={pieSlices}
            dataKey="value"
            nameKey="name"
            cx="50%"
            cy="50%"
            innerRadius={type === 'doughnut' ? '52%' : 0}
            outerRadius="78%"
            paddingAngle={type === 'doughnut' ? 2 : 0}
          >
            {pieSlices.map((slice, idx) => (
              <Cell key={`slice-${slice.name}-${idx}`} fill={slice.fill} />
            ))}
          </Pie>
          <Tooltip contentStyle={tooltipContentStyle} />
          <Legend wrapperStyle={{ color: textColor, fontSize: 12 }} />
        </PieChart>
      </ResponsiveContainer>
    );
  }

  if (type === 'radar') {
    return (
      <ResponsiveContainer width="100%" height="100%">
        <RadarChart data={tabularRows}>
          <PolarGrid stroke={gridColor} />
          <PolarAngleAxis dataKey="label" tick={{ fill: textColor, fontSize: 12 }} />
          <PolarRadiusAxis tick={{ fill: textColor, fontSize: 10 }} stroke={gridColor} />
          <Tooltip contentStyle={tooltipContentStyle} />
          <Legend wrapperStyle={{ color: textColor, fontSize: 12 }} />
          {data.datasets.map((ds, di) => (
            <Radar
              key={`radar-${ds.label}-${di}`}
              name={ds.label}
              dataKey={`series_${di}`}
              stroke={ds.color}
              fill={ds.color}
              fillOpacity={0.25}
              strokeWidth={2}
            />
          ))}
        </RadarChart>
      </ResponsiveContainer>
    );
  }

  if (type === 'line') {
    return (
      <ResponsiveContainer width="100%" height="100%">
        <LineChart data={tabularRows} margin={{ top: 8, right: 16, left: 0, bottom: 4 }}>
          <CartesianGrid strokeDasharray="3 3" stroke={gridColor} />
          <XAxis dataKey="label" tick={{ fill: textColor, fontSize: 11 }} stroke={gridColor} />
          <YAxis tick={{ fill: textColor, fontSize: 11 }} stroke={gridColor} />
          <Tooltip contentStyle={tooltipContentStyle} />
          <Legend wrapperStyle={{ color: textColor, fontSize: 12 }} />
          {data.datasets.map((ds, di) => (
            <Line
              key={`line-${ds.label}-${di}`}
              type="monotone"
              name={ds.label}
              dataKey={`series_${di}`}
              stroke={ds.color}
              strokeWidth={2}
              dot={{ r: 4, fill: ds.color }}
              activeDot={{ r: 6 }}
            />
          ))}
        </LineChart>
      </ResponsiveContainer>
    );
  }

  return (
    <ResponsiveContainer width="100%" height="100%">
      <BarChart data={tabularRows} margin={{ top: 8, right: 16, left: 0, bottom: 4 }}>
        <CartesianGrid strokeDasharray="3 3" stroke={gridColor} />
        <XAxis dataKey="label" tick={{ fill: textColor, fontSize: 11 }} stroke={gridColor} />
        <YAxis tick={{ fill: textColor, fontSize: 11 }} stroke={gridColor} />
        <Tooltip contentStyle={tooltipContentStyle} />
        <Legend wrapperStyle={{ color: textColor, fontSize: 12 }} />
        {data.datasets.map((ds, di) => (
          <Bar
            key={`bar-${ds.label}-${di}`}
            name={ds.label}
            dataKey={`series_${di}`}
            fill={ds.color}
            radius={[4, 4, 0, 0]}
          />
        ))}
      </BarChart>
    </ResponsiveContainer>
  );
}
