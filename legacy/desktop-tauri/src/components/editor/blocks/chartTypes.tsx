import type React from 'react';

export type ChartType = 'line' | 'bar' | 'pie' | 'doughnut' | 'radar';

export interface Dataset {
  label: string;
  data: (number | string)[];
  color: string;
}

export interface ChartData {
  labels: string[];
  datasets: Dataset[];
}

export const DEFAULT_COLORS = [
  '#6366f1',
  '#f59e0b',
  '#10b981',
  '#ef4444',
  '#8b5cf6',
  '#06b6d4',
  '#f97316',
  '#84cc16',
  '#ec4899',
  '#14b8a6',
];

export const DEFAULT_DATA: ChartData = {
  labels: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun'],
  datasets: [
    { label: 'Series 1', data: [400, 300, 500, 278, 189, 420], color: DEFAULT_COLORS[0] },
  ],
};

export const CHART_TYPES: { id: ChartType; label: string; icon: React.ReactNode }[] = [
  {
    id: 'line',
    label: 'Line',
    icon: (
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
        <polyline points="3,17 8,10 13,14 21,5" />
      </svg>
    ),
  },
  {
    id: 'bar',
    label: 'Bar',
    icon: (
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
        <rect x="3" y="10" width="4" height="11" />
        <rect x="10" y="6" width="4" height="15" />
        <rect x="17" y="2" width="4" height="19" />
      </svg>
    ),
  },
  {
    id: 'pie',
    label: 'Pie',
    icon: (
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
        <path d="M21.21 15.89A10 10 0 1 1 8 2.83" />
        <path d="M22 12A10 10 0 0 0 12 2v10z" />
      </svg>
    ),
  },
  {
    id: 'doughnut',
    label: 'Donut',
    icon: (
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
        <circle cx="12" cy="12" r="9" />
        <circle cx="12" cy="12" r="4" />
      </svg>
    ),
  },
  {
    id: 'radar',
    label: 'Radar',
    icon: (
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
        <polygon points="12,2 22,9 18,21 6,21 2,9" />
        <polygon points="12,7 17,11 15,17 9,17 7,11" />
      </svg>
    ),
  },
];

export function toNumericValue(v: number | string | undefined): number {
  if (typeof v === 'number') return Number.isFinite(v) ? v : 0;
  if (typeof v === 'string') {
    const parsed = Number.parseFloat(v);
    return Number.isFinite(parsed) ? parsed : 0;
  }
  return 0;
}

export function parseChartData(raw: string): ChartData {
  try {
    const parsed: unknown = JSON.parse(raw);
    if (
      parsed &&
      typeof parsed === 'object' &&
      'labels' in parsed &&
      'datasets' in parsed &&
      Array.isArray((parsed as ChartData).labels) &&
      Array.isArray((parsed as ChartData).datasets)
    ) {
      return parsed as ChartData;
    }
  } catch (err) {
    console.warn('[ChartBlock] Failed to parse chartData JSON, falling back to DEFAULT_DATA:', err);
  }
  return DEFAULT_DATA;
}
