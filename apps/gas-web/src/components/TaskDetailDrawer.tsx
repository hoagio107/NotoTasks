import React, { useEffect, useState } from 'react';
import { Repeat, Trash2, X } from 'lucide-react';
import type { Project, RepeatConfig, Task } from '@notoplus/tasks';
import {
  combineDateAndTimeInputs,
  toDateInputValue,
  toTimeInputValue,
} from '@/utils/dateDisplayUtils';
import { TaskSubtasksSection } from './TaskSubtasksSection';

interface TaskDetailDrawerProps {
  task: Task | null;
  subtasks: Task[];
  projects: Project[];
  onClose: () => void;
  onSave: (taskId: string, patch: Partial<Task>) => void;
  onDelete: (taskId: string) => void;
  onAddSubtask: (parentId: string, title: string) => void;
  onToggleSubtask: (subtaskId: string) => void;
  onDeleteSubtask: (subtaskId: string) => void;
}

const REPEAT_OPTIONS: Array<{ value: '' | RepeatConfig['repeatUnit']; label: string }> = [
  { value: '', label: 'Không lặp lại' },
  { value: 'Day', label: 'Hàng ngày' },
  { value: 'Week', label: 'Hàng tuần' },
  { value: 'Month', label: 'Hàng tháng' },
  { value: 'Year', label: 'Hàng năm' },
];

export function TaskDetailDrawer({
  task,
  subtasks,
  projects,
  onClose,
  onSave,
  onDelete,
  onAddSubtask,
  onToggleSubtask,
  onDeleteSubtask,
}: TaskDetailDrawerProps) {
  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [dateStr, setDateStr] = useState('');
  const [timeStr, setTimeStr] = useState('');
  const [priority, setPriority] = useState<NonNullable<Task['priority']>>('none');
  const [projectId, setProjectId] = useState('');
  const [repeatUnit, setRepeatUnit] = useState<'' | RepeatConfig['repeatUnit']>('');
  const [calendarType, setCalendarType] = useState<'solar' | 'lunar'>('solar');

  useEffect(() => {
    if (!task) return;
    setTitle(task.title);
    setDescription(task.description ?? '');
    const anchor = task.scheduledDate ?? task.dueDate;
    setDateStr(toDateInputValue(anchor));
    setTimeStr(task.hasTime ? toTimeInputValue(anchor) : '');
    setPriority(task.priority ?? 'none');
    setProjectId(task.projectId ?? '');
    setRepeatUnit(task.repeatConfig?.repeatUnit ?? '');
    setCalendarType(task.repeatConfig?.calendarType ?? 'solar');
  }, [task]);

  if (!task) return null;

  const activeProjects = projects.filter((p) => p.status !== 'archived');

  const handleSave = (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = title.trim();
    if (!trimmed) return;

    const { timestampMs, hasTime } = combineDateAndTimeInputs(dateStr, timeStr);
    const nextRepeat: RepeatConfig | undefined = repeatUnit
      ? {
          ...(task.repeatConfig ?? { repeatInterval: 1 }),
          repeatUnit,
          repeatInterval: task.repeatConfig?.repeatInterval ?? 1,
          calendarType,
          startDate: timestampMs ?? Date.now(),
        }
      : undefined;

    onSave(task.id, {
      title: trimmed,
      description: description.trim() || undefined,
      scheduledDate: timestampMs,
      dueDate: timestampMs,
      hasTime,
      priority,
      projectId: projectId || undefined,
      repeatConfig: nextRepeat,
    });
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex justify-end bg-black/40 backdrop-blur-xs">
      <div className="w-full max-w-md h-full bg-white dark:bg-zinc-900 border-l border-slate-200 dark:border-zinc-800 flex flex-col shadow-2xl">
        <div className="h-14 px-4 flex items-center justify-between border-b border-slate-200 dark:border-zinc-800">
          <span className="font-semibold text-sm">Chi tiết công việc</span>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-lg text-slate-500 hover:bg-slate-100 dark:hover:bg-zinc-800 cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <form onSubmit={handleSave} className="flex-1 overflow-y-auto p-4 space-y-4">
          <div>
            <label className="block text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
              Tiêu đề
            </label>
            <input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              className="w-full px-3 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-transparent focus:outline-none focus:ring-2 focus:ring-blue-500"
            />
          </div>

          <div>
            <label className="block text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
              Ghi chú
            </label>
            <textarea
              rows={3}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="Thêm mô tả chi tiết..."
              className="w-full px-3 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-transparent focus:outline-none focus:ring-2 focus:ring-blue-500 resize-none"
            />
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
                Ngày thực hiện
              </label>
              <input
                type="date"
                value={dateStr}
                onChange={(e) => setDateStr(e.target.value)}
                className="w-full px-2.5 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-transparent focus:outline-none focus:ring-2 focus:ring-blue-500"
              />
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
                Giờ (tuỳ chọn)
              </label>
              <input
                type="time"
                value={timeStr}
                onChange={(e) => setTimeStr(e.target.value)}
                className="w-full px-2.5 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-transparent focus:outline-none focus:ring-2 focus:ring-blue-500"
              />
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
                Độ ưu tiên
              </label>
              <select
                value={priority}
                onChange={(e) => setPriority(e.target.value as NonNullable<Task['priority']>)}
                className="w-full px-2.5 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-white dark:bg-zinc-900 focus:outline-none"
              >
                <option value="none">Không</option>
                <option value="low">Thấp</option>
                <option value="medium">Trung bình</option>
                <option value="high">Cao</option>
                <option value="urgent">Khẩn cấp</option>
              </select>
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
                Dự án
              </label>
              <select
                value={projectId}
                onChange={(e) => setProjectId(e.target.value)}
                className="w-full px-2.5 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-white dark:bg-zinc-900 focus:outline-none"
              >
                <option value="">Hộp thư</option>
                {activeProjects.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                  </option>
                ))}
              </select>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="flex items-center gap-1 text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
                <Repeat className="w-3 h-3" />
                <span>Lặp lại</span>
              </label>
              <select
                value={repeatUnit}
                onChange={(e) => setRepeatUnit(e.target.value as '' | RepeatConfig['repeatUnit'])}
                className="w-full px-2.5 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-white dark:bg-zinc-900 focus:outline-none"
              >
                {REPEAT_OPTIONS.map((opt) => (
                  <option key={opt.value} value={opt.value}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </div>
            {repeatUnit && (
              <div>
                <label className="block text-xs font-medium text-slate-500 dark:text-zinc-400 mb-1">
                  Loại lịch
                </label>
                <select
                  value={calendarType}
                  onChange={(e) => setCalendarType(e.target.value as 'solar' | 'lunar')}
                  className="w-full px-2.5 py-2 text-sm rounded-lg border border-slate-300 dark:border-zinc-700 bg-white dark:bg-zinc-900 focus:outline-none"
                >
                  <option value="solar">Dương lịch</option>
                  <option value="lunar">Âm lịch</option>
                </select>
              </div>
            )}
          </div>

          <TaskSubtasksSection
            parentId={task.id}
            subtasks={subtasks}
            onAddSubtask={onAddSubtask}
            onToggleSubtask={onToggleSubtask}
            onDeleteSubtask={onDeleteSubtask}
          />

          <div className="pt-4 flex items-center justify-between gap-2 border-t border-slate-200 dark:border-zinc-800">
            <button
              type="button"
              onClick={() => {
                if (confirm('Bạn có chắc muốn xoá công việc này?')) {
                  onDelete(task.id);
                  onClose();
                }
              }}
              className="inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg text-rose-600 hover:bg-rose-50 dark:hover:bg-rose-500/10 cursor-pointer"
            >
              <Trash2 className="w-4 h-4" />
              <span>Xoá</span>
            </button>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={onClose}
                className="px-3.5 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-zinc-700 hover:bg-slate-100 dark:hover:bg-zinc-800 cursor-pointer"
              >
                Huỷ
              </button>
              <button
                type="submit"
                className="px-4 py-2 text-xs font-medium rounded-lg bg-blue-600 text-white hover:bg-blue-700 cursor-pointer"
              >
                Lưu thay đổi
              </button>
            </div>
          </div>
        </form>
      </div>
    </div>
  );
}
