import { useState } from 'react';
import { Check, Plus, X } from 'lucide-react';
import type { Task } from '@notoplus/tasks';

interface TaskSubtasksSectionProps {
  parentId: string;
  subtasks: Task[];
  onAddSubtask: (parentId: string, title: string) => void;
  onToggleSubtask: (subtaskId: string) => void;
  onDeleteSubtask: (subtaskId: string) => void;
}

export function TaskSubtasksSection({
  parentId,
  subtasks,
  onAddSubtask,
  onToggleSubtask,
  onDeleteSubtask,
}: TaskSubtasksSectionProps) {
  const [newSubtaskTitle, setNewSubtaskTitle] = useState('');

  const handleAddSubmit = () => {
    const trimmed = newSubtaskTitle.trim();
    if (!trimmed) return;
    onAddSubtask(parentId, trimmed);
    setNewSubtaskTitle('');
  };

  return (
    <div className="pt-2 border-t border-slate-200 dark:border-zinc-800 space-y-2">
      <span className="block text-xs font-medium text-slate-500 dark:text-zinc-400">
        Công việc con ({subtasks.length})
      </span>
      <div className="space-y-1.5">
        {subtasks.map((sub) => (
          <div
            key={sub.id}
            className="flex items-center gap-2 px-2.5 py-1.5 rounded-lg bg-slate-50 dark:bg-zinc-800/60"
          >
            <button
              type="button"
              onClick={() => onToggleSubtask(sub.id)}
              className={`w-4 h-4 rounded-full border flex items-center justify-center shrink-0 cursor-pointer ${
                sub.completed
                  ? 'bg-emerald-500 border-emerald-500 text-white'
                  : 'border-slate-400 dark:border-zinc-500'
              }`}
            >
              {sub.completed && <Check className="w-2.5 h-2.5 stroke-[3]" />}
            </button>
            <span
              className={`flex-1 text-xs truncate ${
                sub.completed ? 'line-through text-slate-400' : ''
              }`}
            >
              {sub.title}
            </span>
            <button
              type="button"
              onClick={() => onDeleteSubtask(sub.id)}
              className="p-1 text-slate-400 hover:text-rose-500 cursor-pointer"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        ))}
      </div>
      <div className="flex items-center gap-2">
        <input
          type="text"
          value={newSubtaskTitle}
          onChange={(e) => setNewSubtaskTitle(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              handleAddSubmit();
            }
          }}
          placeholder="Thêm công việc con..."
          className="flex-1 px-2.5 py-1.5 text-xs rounded-lg border border-slate-300 dark:border-zinc-700 bg-transparent focus:outline-none focus:ring-2 focus:ring-blue-500"
        />
        <button
          type="button"
          onClick={handleAddSubmit}
          className="p-1.5 rounded-lg bg-slate-100 dark:bg-zinc-800 hover:bg-slate-200 dark:hover:bg-zinc-700 cursor-pointer"
        >
          <Plus className="w-4 h-4" />
        </button>
      </div>
    </div>
  );
}
