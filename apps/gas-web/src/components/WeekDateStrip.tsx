import { ChevronLeft, ChevronRight } from 'lucide-react';
import type { WeekStripDay } from '@/utils/dateDisplayUtils';

interface WeekDateStripProps {
  days: WeekStripDay[];
  selectedDayMs: number;
  onSelectDay: (timestampMs: number) => void;
  onShiftWeek: (deltaDays: number) => void;
  onJumpToday: () => void;
}

export function WeekDateStrip({
  days,
  selectedDayMs,
  onSelectDay,
  onShiftWeek,
  onJumpToday,
}: WeekDateStripProps) {
  const selectedDate = new Date(selectedDayMs);
  const monthYearLabel = `Tháng ${selectedDate.getMonth() + 1}, ${selectedDate.getFullYear()}`;

  return (
    <div className="rounded-xl border border-slate-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 p-3">
      <div className="flex items-center justify-between mb-2.5 px-1">
        <span className="text-xs font-semibold text-slate-600 dark:text-zinc-300">
          {monthYearLabel}
        </span>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={onJumpToday}
            className="px-2 py-1 text-xs font-medium rounded-md text-blue-600 dark:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-500/10 cursor-pointer"
          >
            Hôm nay
          </button>
          <button
            type="button"
            onClick={() => onShiftWeek(-7)}
            className="p-1 rounded-md text-slate-500 hover:bg-slate-100 dark:hover:bg-zinc-800 cursor-pointer"
            title="Tuần trước"
          >
            <ChevronLeft className="w-4 h-4" />
          </button>
          <button
            type="button"
            onClick={() => onShiftWeek(7)}
            className="p-1 rounded-md text-slate-500 hover:bg-slate-100 dark:hover:bg-zinc-800 cursor-pointer"
            title="Tuần sau"
          >
            <ChevronRight className="w-4 h-4" />
          </button>
        </div>
      </div>

      <div className="grid grid-cols-7 gap-1">
        {days.map((day) => (
          <button
            key={day.dateKey}
            type="button"
            onClick={() => onSelectDay(day.timestampMs)}
            className={`flex flex-col items-center py-2 rounded-lg transition-colors cursor-pointer ${
              day.isSelected
                ? 'bg-blue-600 text-white shadow-xs'
                : day.isToday
                  ? 'bg-blue-50 text-blue-700 dark:bg-blue-500/15 dark:text-blue-300'
                  : 'hover:bg-slate-100 dark:hover:bg-zinc-800/80 text-slate-700 dark:text-zinc-300'
            }`}
          >
            <span
              className={`text-[10px] font-medium ${
                day.isSelected ? 'text-blue-100' : 'text-slate-400 dark:text-zinc-500'
              }`}
            >
              {day.weekdayLabel}
            </span>
            <span className="text-sm font-bold leading-tight mt-0.5">{day.solarDay}</span>
            <span
              className={`text-[10px] leading-tight mt-0.5 ${
                day.isSelected ? 'text-blue-100/90' : 'text-slate-400 dark:text-zinc-500'
              }`}
            >
              {day.lunarLabel}
            </span>
            <span
              className={`w-1.5 h-1.5 rounded-full mt-1 ${
                day.hasTasks
                  ? day.isSelected
                    ? 'bg-white'
                    : 'bg-blue-500'
                  : 'bg-transparent'
              }`}
            />
          </button>
        ))}
      </div>
    </div>
  );
}
