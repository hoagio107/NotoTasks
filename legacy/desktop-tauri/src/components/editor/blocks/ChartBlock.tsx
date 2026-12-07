import React, { Suspense, useEffect, useState } from 'react';
import { createReactBlockSpec } from '@blocknote/react';
import { defaultProps } from '@blocknote/core';
import { useNotesStore } from '@/stores/useNotesStore';
import { ChartDataEditor } from './ChartDataEditor';
import {
  CHART_TYPES,
  DEFAULT_DATA,
  parseChartData,
  type ChartData,
  type ChartType,
} from './chartTypes';

const LazyChartRenderer = React.lazy(() => import('./ChartRechartsRenderer'));

function ChartFallback() {
  return (
    <div className="w-full h-full flex items-center justify-center text-xs text-muted-foreground">
      Loading chart…
    </div>
  );
}

interface ChartBlockComponentProps {
  block: {
    id: string;
    props: {
      chartType: string;
      chartData: string;
      chartTitle: string;
      height: string;
    };
  };
  editor: {
    isEditable: boolean;
    updateBlock: (...args: never[]) => unknown;
  };
}

function ChartBlockComponent({ block, editor }: ChartBlockComponentProps) {
  const [isEditing, setIsEditing] = useState(false);
  const [localType, setLocalType] = useState<ChartType>(
    (block.props.chartType as ChartType) || 'bar',
  );
  const [localData, setLocalData] = useState<ChartData>(() =>
    parseChartData(block.props.chartData),
  );
  const [localTitle, setLocalTitle] = useState(block.props.chartTitle);
  const isDarkMode = useNotesStore((s) => s.isDarkMode);

  useEffect(() => {
    setLocalData(parseChartData(block.props.chartData));
    setLocalType((block.props.chartType as ChartType) || 'bar');
    setLocalTitle(block.props.chartTitle);
  }, [block.props.chartData, block.props.chartType, block.props.chartTitle]);

  const handleSave = () => {
    const updater = editor as unknown as {
      updateBlock: (target: unknown, update: unknown) => void;
    };
    updater.updateBlock(block, {
      type: 'chart',
      props: {
        chartType: localType,
        chartData: JSON.stringify(localData),
        chartTitle: localTitle,
      },
    });
    setIsEditing(false);
  };

  const handleCancel = () => {
    setLocalData(parseChartData(block.props.chartData));
    setLocalType((block.props.chartType as ChartType) || 'bar');
    setLocalTitle(block.props.chartTitle);
    setIsEditing(false);
  };

  const chartHeight = Number.parseInt(block.props.height || '320', 10) || 320;

  return (
    <div
      className="relative group w-full my-2 rounded-xl border border-border bg-card transition-all"
      contentEditable={false}
    >
      {isEditing ? (
        <div className="p-4 flex flex-col gap-4">
          <div className="flex items-center gap-2 flex-wrap">
            <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wide mr-1">
              Type
            </span>
            {CHART_TYPES.map((ct) => (
              <button
                key={ct.id}
                type="button"
                onClick={() => setLocalType(ct.id)}
                title={ct.label}
                className={`flex flex-col items-center gap-1 px-3 py-2 rounded-lg border text-xs font-medium transition-all ${
                  localType === ct.id
                    ? 'bg-primary text-primary-foreground border-primary shadow-sm'
                    : 'bg-background border-border text-muted-foreground hover:bg-muted hover:text-foreground'
                }`}
              >
                {ct.icon}
                <span>{ct.label}</span>
              </button>
            ))}

            <div className="ml-auto flex items-center gap-2">
              <span className="text-xs text-muted-foreground">Title</span>
              <input
                value={localTitle}
                onChange={(e) => setLocalTitle(e.target.value)}
                placeholder="Chart title..."
                className="text-sm border border-border rounded-md px-2 py-1 bg-background outline-none focus:ring-1 focus:ring-ring text-foreground"
              />
            </div>
          </div>

          <div className="flex gap-4" style={{ minHeight: `${Math.max(chartHeight, 300)}px` }}>
            <div className="flex-1 min-w-0 bg-muted/30 rounded-lg flex items-center justify-center p-4">
              <div className="w-full h-full" style={{ height: `${Math.max(chartHeight, 280)}px` }}>
                <Suspense fallback={<ChartFallback />}>
                  <LazyChartRenderer type={localType} data={localData} isDark={isDarkMode} />
                </Suspense>
              </div>
            </div>
            <div className="w-72 shrink-0 flex flex-col gap-2">
              <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wide">
                Data
              </span>
              <ChartDataEditor chartData={localData} onChange={setLocalData} />
            </div>
          </div>

          <div className="flex gap-2 justify-end">
            <button
              type="button"
              onClick={handleCancel}
              className="px-4 py-1.5 text-sm rounded-lg border border-border bg-background hover:bg-muted text-foreground transition-colors active:scale-95"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={handleSave}
              className="px-4 py-1.5 text-sm rounded-lg bg-primary text-primary-foreground hover:bg-primary/90 font-medium transition-colors active:scale-95"
            >
              Save
            </button>
          </div>
        </div>
      ) : (
        <div
          className="w-full cursor-pointer"
          onDoubleClick={() => {
            if (editor.isEditable) setIsEditing(true);
          }}
        >
          {localTitle && (
            <div className="px-5 pt-4 pb-1 text-sm font-semibold text-foreground">{localTitle}</div>
          )}
          <div className="px-4 py-4" style={{ height: `${chartHeight}px` }}>
            <Suspense fallback={<ChartFallback />}>
              <LazyChartRenderer type={localType} data={localData} isDark={isDarkMode} />
            </Suspense>
          </div>

          {editor.isEditable && (
            <div className="absolute top-2 right-2 opacity-0 group-hover:opacity-100 transition-opacity">
              <button
                type="button"
                className="bg-background/90 backdrop-blur border border-border rounded-md px-2.5 py-1 text-xs shadow-sm hover:bg-muted font-medium text-foreground active:scale-95"
                onClick={(e) => {
                  e.stopPropagation();
                  setIsEditing(true);
                }}
              >
                Edit Chart
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

export const ChartBlock = createReactBlockSpec(
  {
    type: 'chart',
    propSchema: {
      textAlignment: defaultProps.textAlignment,
      textColor: defaultProps.textColor,
      backgroundColor: defaultProps.backgroundColor,
      chartType: { default: 'bar' as ChartType },
      chartData: { default: JSON.stringify(DEFAULT_DATA) },
      chartTitle: { default: '' },
      height: { default: '320' },
    },
    content: 'none',
  },
  {
    render: (props) => <ChartBlockComponent block={props.block} editor={props.editor} />,
  },
);
