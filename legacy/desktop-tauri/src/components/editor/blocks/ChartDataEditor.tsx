import { DEFAULT_COLORS, type ChartData } from './chartTypes';

export function ChartDataEditor({
  chartData,
  onChange,
}: {
  chartData: ChartData;
  onChange: (data: ChartData) => void;
}) {
  const updateLabel = (i: number, value: string) => {
    const labels = [...chartData.labels];
    labels[i] = value;
    onChange({ ...chartData, labels });
  };

  const updateCell = (dsIdx: number, rowIdx: number, value: string) => {
    const datasets = chartData.datasets.map((ds, di) =>
      di === dsIdx ? { ...ds, data: ds.data.map((v, ri) => (ri === rowIdx ? value : v)) } : ds,
    );
    onChange({ ...chartData, datasets });
  };

  const updateDatasetLabel = (dsIdx: number, value: string) => {
    const datasets = chartData.datasets.map((ds, di) =>
      di === dsIdx ? { ...ds, label: value } : ds,
    );
    onChange({ ...chartData, datasets });
  };

  const updateDatasetColor = (dsIdx: number, value: string) => {
    const datasets = chartData.datasets.map((ds, di) =>
      di === dsIdx ? { ...ds, color: value } : ds,
    );
    onChange({ ...chartData, datasets });
  };

  const addRow = () => {
    onChange({
      ...chartData,
      labels: [...chartData.labels, `Item ${chartData.labels.length + 1}`],
      datasets: chartData.datasets.map((ds) => ({ ...ds, data: [...ds.data, 0] })),
    });
  };

  const removeRow = (i: number) => {
    if (chartData.labels.length <= 1) return;
    onChange({
      ...chartData,
      labels: chartData.labels.filter((_, li) => li !== i),
      datasets: chartData.datasets.map((ds) => ({
        ...ds,
        data: ds.data.filter((_, ri) => ri !== i),
      })),
    });
  };

  const addDataset = () => {
    const color = DEFAULT_COLORS[chartData.datasets.length % DEFAULT_COLORS.length];
    onChange({
      ...chartData,
      datasets: [
        ...chartData.datasets,
        {
          label: `Series ${chartData.datasets.length + 1}`,
          data: chartData.labels.map(() => 0),
          color,
        },
      ],
    });
  };

  const removeDataset = (dsIdx: number) => {
    if (chartData.datasets.length <= 1) return;
    onChange({
      ...chartData,
      datasets: chartData.datasets.filter((_, di) => di !== dsIdx),
    });
  };

  return (
    <div className="overflow-x-auto rounded-md border border-border">
      <table className="w-full text-xs border-collapse">
        <thead>
          <tr className="bg-muted/60">
            <th className="px-2 py-1.5 text-left font-medium text-muted-foreground border-b border-r border-border w-8">
              #
            </th>
            <th className="px-2 py-1.5 text-left font-medium text-muted-foreground border-b border-r border-border min-w-20">
              Label
            </th>
            {chartData.datasets.map((ds, di) => (
              <th key={`${ds.label}-${di}`} className="px-2 py-1.5 border-b border-r border-border min-w-24">
                <div className="flex items-center gap-1">
                  <input
                    type="color"
                    value={ds.color}
                    onChange={(e) => updateDatasetColor(di, e.target.value)}
                    className="w-4 h-4 rounded cursor-pointer border-none bg-transparent shrink-0"
                    style={{ padding: 0 }}
                  />
                  <input
                    value={ds.label}
                    onChange={(e) => updateDatasetLabel(di, e.target.value)}
                    className="flex-1 min-w-0 bg-transparent outline-none font-medium text-foreground text-xs"
                  />
                  {chartData.datasets.length > 1 && (
                    <button
                      type="button"
                      onClick={() => removeDataset(di)}
                      className="text-muted-foreground hover:text-destructive shrink-0 active:scale-95"
                    >
                      ×
                    </button>
                  )}
                </div>
              </th>
            ))}
            <th className="px-2 py-1.5 border-b border-border w-8">
              <button
                type="button"
                onClick={addDataset}
                className="text-muted-foreground hover:text-foreground font-bold active:scale-95"
                title="Add series"
              >
                +
              </button>
            </th>
          </tr>
        </thead>
        <tbody>
          {chartData.labels.map((label, ri) => (
            <tr key={`row-${ri}`} className="hover:bg-muted/30 group">
              <td className="px-2 py-1 border-b border-r border-border text-muted-foreground text-center">
                {ri + 1}
              </td>
              <td className="border-b border-r border-border p-0">
                <input
                  value={label}
                  onChange={(e) => updateLabel(ri, e.target.value)}
                  className="w-full px-2 py-1 bg-transparent outline-none focus:bg-primary/5 text-foreground"
                />
              </td>
              {chartData.datasets.map((ds, di) => (
                <td key={`col-${di}`} className="border-b border-r border-border p-0">
                  <input
                    type="number"
                    value={ds.data[ri] ?? 0}
                    onChange={(e) => updateCell(di, ri, e.target.value)}
                    className="w-full px-2 py-1 bg-transparent outline-none focus:bg-primary/5 text-foreground text-right"
                  />
                </td>
              ))}
              <td className="border-b border-border text-center">
                <button
                  type="button"
                  onClick={() => removeRow(ri)}
                  className="text-muted-foreground hover:text-destructive opacity-0 group-hover:opacity-100 transition-opacity px-1 active:scale-95"
                  disabled={chartData.labels.length <= 1}
                >
                  ×
                </button>
              </td>
            </tr>
          ))}
        </tbody>
        <tfoot>
          <tr>
            <td colSpan={chartData.datasets.length + 3} className="px-2 py-1">
              <button
                type="button"
                onClick={addRow}
                className="text-xs text-muted-foreground hover:text-foreground flex items-center gap-1 active:scale-95"
              >
                <span className="font-bold">+</span> Add row
              </button>
            </td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
