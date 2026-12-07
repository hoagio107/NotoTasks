import React from 'react';
import { View, useColorScheme } from 'react-native';
import Svg, { Circle, Line, Polyline, Rect, Text as SvgText } from 'react-native-svg';
import { getThemeColors, getToneHexColors, type SemanticTone } from '@/constants/theme';

export interface ChartPoint {
  key: string;
  label: string;
  value: number;
}

export interface ChartProps {
  points: ReadonlyArray<ChartPoint>;
  tone?: SemanticTone;
  height?: number;
}

const CHART_WIDTH = 340;
const PAD_LEFT = 28;
const PAD_RIGHT = 12;
const PAD_TOP = 16;
const PAD_BOTTOM = 26;

function computeChartMetrics(points: ReadonlyArray<ChartPoint>, height: number) {
  const maxRaw = points.reduce((acc, p) => (p.value > acc ? p.value : acc), 0);
  const maxVal = Math.max(4, Math.ceil(maxRaw * 1.15));
  const plotW = CHART_WIDTH - PAD_LEFT - PAD_RIGHT;
  const plotH = height - PAD_TOP - PAD_BOTTOM;
  const labelStride = points.length > 14 ? 5 : points.length > 8 ? 2 : 1;
  return { maxVal, plotW, plotH, labelStride };
}

export const BarChart: React.FC<ChartProps> = ({
  points,
  tone = 'info',
  height = 190,
}) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);
  const { maxVal, plotW, plotH, labelStride } = computeChartMetrics(points, height);
  const barColor = getToneHexColors(isDark)[tone];
  const count = Math.max(1, points.length);
  const slotW = plotW / count;
  const barW = Math.max(4, Math.min(20, slotW * 0.62));
  const ticks = [0, Math.round(maxVal / 2), maxVal];

  return (
    <View className="w-full items-center py-2">
      <Svg width="100%" height={height} viewBox={`0 0 ${CHART_WIDTH} ${height}`}>
        {ticks.map((tick) => {
          const y = PAD_TOP + plotH - (tick / maxVal) * plotH;
          return (
            <React.Fragment key={tick}>
              <Line
                x1={PAD_LEFT}
                y1={y}
                x2={CHART_WIDTH - PAD_RIGHT}
                y2={y}
                stroke={palette.border}
                strokeDasharray="3 3"
                strokeWidth={1}
              />
              <SvgText
                x={PAD_LEFT - 6}
                y={y + 3}
                fontSize={9}
                fill={palette.mutedForeground}
                textAnchor="end"
              >
                {String(tick)}
              </SvgText>
            </React.Fragment>
          );
        })}

        {points.map((pt, idx) => {
          const barH = Math.max(2, (pt.value / maxVal) * plotH);
          const cx = PAD_LEFT + idx * slotW + slotW / 2;
          const y = PAD_TOP + plotH - barH;
          const shouldShowLabel = idx % labelStride === 0 || idx === count - 1;
          return (
            <React.Fragment key={pt.key}>
              <Rect
                x={cx - barW / 2}
                y={y}
                width={barH > 2 ? barW : barW * 0.6}
                height={barH}
                rx={3}
                fill={pt.value > 0 ? barColor : palette.border}
              />
              {shouldShowLabel ? (
                <SvgText
                  x={cx}
                  y={height - 8}
                  fontSize={9}
                  fill={palette.mutedForeground}
                  textAnchor="middle"
                >
                  {pt.label}
                </SvgText>
              ) : null}
            </React.Fragment>
          );
        })}
      </Svg>
    </View>
  );
};

export const LineChart: React.FC<ChartProps> = ({
  points,
  tone = 'info',
  height = 190,
}) => {
  const isDark = useColorScheme() === 'dark';
  const palette = getThemeColors(isDark);
  const { maxVal, plotW, plotH, labelStride } = computeChartMetrics(points, height);
  const strokeColor = getToneHexColors(isDark)[tone];
  const count = Math.max(1, points.length);
  const stepX = count > 1 ? plotW / (count - 1) : 0;
  const ticks = [0, Math.round(maxVal / 2), maxVal];

  const coords = points.map((pt, idx) => ({
    key: pt.key,
    label: pt.label,
    value: pt.value,
    x: PAD_LEFT + (count > 1 ? idx * stepX : plotW / 2),
    y: PAD_TOP + plotH - (pt.value / maxVal) * plotH,
  }));
  const polyPoints = coords.map((c) => `${c.x},${c.y}`).join(' ');

  return (
    <View className="w-full items-center py-2">
      <Svg width="100%" height={height} viewBox={`0 0 ${CHART_WIDTH} ${height}`}>
        {ticks.map((tick) => {
          const y = PAD_TOP + plotH - (tick / maxVal) * plotH;
          return (
            <React.Fragment key={tick}>
              <Line
                x1={PAD_LEFT}
                y1={y}
                x2={CHART_WIDTH - PAD_RIGHT}
                y2={y}
                stroke={palette.border}
                strokeDasharray="3 3"
                strokeWidth={1}
              />
              <SvgText
                x={PAD_LEFT - 6}
                y={y + 3}
                fontSize={9}
                fill={palette.mutedForeground}
                textAnchor="end"
              >
                {String(tick)}
              </SvgText>
            </React.Fragment>
          );
        })}

        {coords.length > 1 ? (
          <Polyline
            points={polyPoints}
            fill="none"
            stroke={strokeColor}
            strokeWidth={2.5}
            strokeLinejoin="round"
            strokeLinecap="round"
          />
        ) : null}

        {coords.map((c, idx) => {
          const shouldShowLabel = idx % labelStride === 0 || idx === count - 1;
          return (
            <React.Fragment key={c.key}>
              <Circle
                cx={c.x}
                cy={c.y}
                r={count > 15 ? 2.5 : 3.5}
                fill={palette.card}
                stroke={strokeColor}
                strokeWidth={2}
              />
              {shouldShowLabel ? (
                <SvgText
                  x={c.x}
                  y={height - 8}
                  fontSize={9}
                  fill={palette.mutedForeground}
                  textAnchor="middle"
                >
                  {c.label}
                </SvgText>
              ) : null}
            </React.Fragment>
          );
        })}
      </Svg>
    </View>
  );
};

