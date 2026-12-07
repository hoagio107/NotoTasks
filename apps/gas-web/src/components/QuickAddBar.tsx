import React, { useState } from 'react';
import { Flag, Plus, Sparkles } from 'lucide-react';
import { parseNaturalTaskCommand, type Project, type Task } from '@notoplus/tasks';

const PRIORITIES: Array<{ value: NonNullable<Task['priority']>; label: string }> = [
  { value: 'none', label: 'Không' },
  { value: 'low', label: 'Thấp' },
  { value: 'medium', label: 'Trung bình' },
  { value: 'high', label: 'Cao' },
  { value: 'urgent', label: 'Khẩn cấp' },
];

interface QuickAddBarProps {
  defaultScheduledDate?: number;
  defaultProjectId?: string;
  projects: Project[];
  onAdd: (draft: {
    title: string;
    scheduledDate?: number;
    dueDate?: number;
    hasTime?: boolean;
    priority?: Task['priority'];
    projectId?: string;
    tags?: string[];
    repeatConfig?: Task['repeatConfig'];
  }) => void;
}

export function QuickAddBar({
  defaultScheduledDate,
  defaultProjectId,
  projects,
  onAdd,
}: QuickAddBarProps) {
  const [title, setTitle] = useState('');
  const [priority, setPriority] = useState<NonNullable<Task['priority']>>('none');
  const [projectId, setProjectId] = useState<string>(defaultProjectId ?? '');
  const [isSmartParseEnabled, setIsSmartParseEnabled] = useState(true);

  const activeProjects = projects.filter((p) => p.status !== 'archived');

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const raw = title.trim();
    if (!raw) return;

    const effectiveProjectId = projectId || defaultProjectId || undefined;

    if (isSmartParseEnabled) {
      const parsed = parseNaturalTaskCommand(raw, Date.now(), {
        knownProjects: activeProjects.map((p) => ({ id: p.id, name: p.name })),
      });
      const scheduled = parsed.scheduledDate ?? defaultScheduledDate;
      onAdd({
        title: parsed.title || raw,
        scheduledDate: scheduled,
        dueDate: parsed.dueDate ?? scheduled,
        hasTime: parsed.hasTime,
        priority: parsed.priority && parsed.priority !== 'none' ? parsed.priority : priority,
        projectId: parsed.projectId ?? effectiveProjectId,
        tags: parsed.tags,
        repeatConfig: parsed.repeatConfig,
      });
    } else {
      onAdd({
        title: raw,
        scheduledDate: defaultScheduledDate,
        dueDate: defaultScheduledDate,
        hasTime: false,
        priority,
        projectId: effectiveProjectId,
      });
    }

    setTitle('');
    setPriority('none');
  };

  return (
    <form
      onSubmit={handleSubmit}
      className="rounded-xl border border-slate-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 p-2.5 shadow-xs space-y-2"
    >
      <div className="flex items-center gap-2">
        <input
          type="text"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          placeholder='Thêm công việc mới... (VD: "Họp nhóm ngày mai 9h #work")'
          className="flex-1 bg-transparent px-2 py-1.5 text-sm text-slate-900 dark:text-zinc-100 placeholder:text-slate-400 dark:placeholder:text-zinc-500 focus:outline-none"
        />
        <button
          type="submit"
          disabled={!title.trim()}
          className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg bg-blue-600 text-white text-sm font-medium hover:bg-blue-700 disabled:opacity-40 cursor-pointer shrink-0"
        >
          <Plus className="w-4 h-4" />
          <span className="hidden sm:inline">Thêm</span>
        </button>
      </div>

      <div className="flex flex-wrap items-center gap-2 px-1 pt-1 border-t border-slate-100 dark:border-zinc-800/80 text-xs">
        <button
          type="button"
          onClick={() => setIsSmartParseEnabled((v) => !v)}
          className={`inline-flex items-center gap-1 px-2 py-1 rounded-md border transition-colors cursor-pointer ${
            isSmartParseEnabled
              ? 'border-blue-200 bg-blue-50 text-blue-700 dark:border-blue-500/30 dark:bg-blue-500/10 dark:text-blue-300'
              : 'border-slate-200 dark:border-zinc-700 text-slate-500 dark:text-zinc-400'
          }`}
          title="Tự động nhận diện ngày, giờ, #tag và độ ưu tiên tiếng Việt"
        >
          <Sparkles className="w-3.5 h-3.5" />
          <span>Phân tích thông minh</span>
        </button>

        <label className="inline-flex items-center gap-1 px-2 py-1 rounded-md border border-slate-200 dark:border-zinc-700 text-slate-600 dark:text-zinc-300">
          <Flag className="w-3 h-3" />
          <select
            value={priority}
            onChange={(e) => setPriority(e.target.value as NonNullable<Task['priority']>)}
            className="bg-transparent focus:outline-none cursor-pointer"
          >
            {PRIORITIES.map((p) => (
              <option key={p.value} value={p.value} className="bg-white dark:bg-zinc-900">
                Ưu tiên: {p.label}
              </option>
            ))}
          </select>
        </label>

        {!defaultProjectId && activeProjects.length > 0 && (
          <select
            value={projectId}
            onChange={(e) => setProjectId(e.target.value)}
            className="px-2 py-1 rounded-md border border-slate-200 dark:border-zinc-700 bg-transparent text-slate-600 dark:text-zinc-300 focus:outline-none cursor-pointer max-w-44"
          >
            <option value="" className="bg-white dark:bg-zinc-900">
              Hộp thư (Không dự án)
            </option>
            {activeProjects.map((p) => (
              <option key={p.id} value={p.id} className="bg-white dark:bg-zinc-900">
                {p.name}
              </option>
            ))}
          </select>
        )}
      </div>
    </form>
  );
}
