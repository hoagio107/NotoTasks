import { Calendar, Check, Clock, ListChecks, Repeat } from 'lucide-react';
import { startOfDay, type Project, type Task } from '@notoplus/tasks';
import { formatShortDateVi, formatTimeHHmm } from '@/utils/dateDisplayUtils';

const PRIORITY_BORDER: Record<string, string> = {
  urgent: 'border-rose-500 text-rose-500',
  high: 'border-orange-500 text-orange-500',
  medium: 'border-amber-500 text-amber-500',
  low: 'border-sky-500 text-sky-500',
  none: 'border-slate-300 dark:border-zinc-600 text-slate-400',
};

function isTaskOverdue(task: Task, anchorMs?: number): boolean {
  if (task.completed || !anchorMs) return false;
  return task.hasTime ? anchorMs < Date.now() : startOfDay(anchorMs) < startOfDay(Date.now());
}

function resolveProjectDotColor(project?: Project): string {
  if (project?.colorClass?.startsWith('#')) return project.colorClass;
  return project?.color || '#3b82f6';
}

interface TaskMetaBadgesProps {
  task: Task;
  project?: Project;
  subtaskStats?: { completed: number; total: number };
}

function TaskMetaBadges({ task, project, subtaskStats }: TaskMetaBadgesProps) {
  const anchorMs = task.scheduledDate ?? task.dueDate;
  const isOverdue = isTaskOverdue(task, anchorMs);
  const projectColor = resolveProjectDotColor(project);

  return (
    <div className="mt-1.5 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
      {anchorMs && (
        <span
          className={`inline-flex items-center gap-1 ${
            isOverdue
              ? 'text-rose-600 dark:text-rose-400 font-medium'
              : 'text-slate-500 dark:text-zinc-400'
          }`}
        >
          {task.hasTime ? <Clock className="w-3 h-3" /> : <Calendar className="w-3 h-3" />}
          <span>
            {formatShortDateVi(anchorMs)}
            {task.hasTime ? ` · ${formatTimeHHmm(anchorMs)}` : ''}
          </span>
        </span>
      )}

      {task.repeatConfig && (
        <span className="inline-flex items-center gap-1 text-blue-600 dark:text-blue-400">
          <Repeat className="w-3 h-3" />
          <span>{task.repeatConfig.calendarType === 'lunar' ? 'Âm lịch' : 'Lặp lại'}</span>
        </span>
      )}

      {project && (
        <span className="inline-flex items-center gap-1.5 text-slate-500 dark:text-zinc-400">
          <span
            className="w-2 h-2 rounded-full shrink-0"
            style={{ backgroundColor: projectColor }}
          />
          <span className="truncate max-w-32">{project.name}</span>
        </span>
      )}

      {subtaskStats && subtaskStats.total > 0 && (
        <span className="inline-flex items-center gap-1 text-slate-500 dark:text-zinc-400">
          <ListChecks className="w-3 h-3" />
          <span>
            {subtaskStats.completed}/{subtaskStats.total}
          </span>
        </span>
      )}

      {task.tags?.map((tag) => (
        <span
          key={tag}
          className="px-1.5 py-0.5 rounded bg-slate-100 dark:bg-zinc-800 text-slate-600 dark:text-zinc-300 text-[11px]"
        >
          #{tag}
        </span>
      ))}
    </div>
  );
}

interface TaskRowProps {
  task: Task;
  project?: Project;
  subtaskStats?: { completed: number; total: number };
  onToggle: (task: Task) => void;
  onSelect: (task: Task) => void;
}

export function TaskRow({ task, project, subtaskStats, onToggle, onSelect }: TaskRowProps) {
  const isVirtual = Boolean(task.isVirtualOccurrence);
  const checkBorder = PRIORITY_BORDER[task.priority || 'none'] ?? PRIORITY_BORDER.none;

  return (
    <div
      role="button"
      tabIndex={0}
      onClick={() => onSelect(task)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          onSelect(task);
        }
      }}
      className={`group flex items-start gap-3 px-3.5 py-3 rounded-xl border transition-colors cursor-pointer ${
        task.completed
          ? 'border-transparent bg-slate-100/70 dark:bg-zinc-900/50 opacity-70'
          : 'border-slate-200/80 dark:border-zinc-800 bg-white dark:bg-zinc-900 hover:border-blue-300 dark:hover:border-blue-500/40'
      }`}
    >
      <button
        type="button"
        onClick={(e) => {
          e.stopPropagation();
          onToggle(task);
        }}
        title={isVirtual ? 'Lần lặp dự kiến' : 'Đánh dấu hoàn thành'}
        className={`mt-0.5 w-5 h-5 rounded-full border-2 flex items-center justify-center shrink-0 transition-colors cursor-pointer ${
          task.completed
            ? 'bg-emerald-500 border-emerald-500 text-white'
            : `${checkBorder} hover:bg-slate-100 dark:hover:bg-zinc-800`
        }`}
      >
        {task.completed && <Check className="w-3 h-3 stroke-[3]" />}
      </button>

      <div className="flex-1 min-w-0">
        <div
          className={`text-sm font-medium leading-snug break-words ${
            task.completed
              ? 'line-through text-slate-400 dark:text-zinc-500'
              : 'text-slate-900 dark:text-zinc-100'
          }`}
        >
          {task.title}
        </div>
        <TaskMetaBadges task={task} project={project} subtaskStats={subtaskStats} />
      </div>
    </div>
  );
}
