import React, { useState } from 'react';
import {
  AlertCircle,
  CalendarDays,
  Check,
  Cloud,
  CloudOff,
  Inbox,
  Plus,
  X,
} from 'lucide-react';
import type { Project } from '@notoplus/tasks';
import { useGasSyncStore } from '@/services/gasStorageAdapter';
import { ProjectIconBadge } from './ProjectIconBadge';

export type NavView =
  | { kind: 'timeline' }
  | { kind: 'inbox' }
  | { kind: 'overdue' }
  | { kind: 'project'; projectId: string };

const PROJECT_COLORS = [
  '#3b82f6',
  '#10b981',
  '#f59e0b',
  '#ef4444',
  '#8b5cf6',
  '#ec4899',
  '#06b6d4',
] as const;

interface SidebarProps {
  activeView: NavView;
  projects: Project[];
  todayCount: number;
  inboxCount: number;
  overdueCount: number;
  projectCounts: Record<string, number>;
  isMobileOpen: boolean;
  onCloseMobile: () => void;
  onSelectView: (view: NavView) => void;
  onCreateProject: (name: string, color: string) => void;
}

export function Sidebar({
  activeView,
  projects,
  todayCount,
  inboxCount,
  overdueCount,
  projectCounts,
  isMobileOpen,
  onCloseMobile,
  onSelectView,
  onCreateProject,
}: SidebarProps) {
  const isGasRuntime = useGasSyncStore((s) => s.isGasRuntime);
  const userEmail = useGasSyncStore((s) => s.userEmail);
  const [isAddingProject, setIsAddingProject] = useState(false);
  const [newProjectName, setNewProjectName] = useState('');
  const [newProjectColor, setNewProjectColor] = useState<string>(PROJECT_COLORS[0]);

  const activeProjects = projects.filter((p) => p.status !== 'archived');

  const handleSelect = (view: NavView) => {
    onSelectView(view);
    onCloseMobile();
  };

  const handleSubmitProject = (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = newProjectName.trim();
    if (!trimmed) return;
    onCreateProject(trimmed, newProjectColor);
    setNewProjectName('');
    setIsAddingProject(false);
  };

  const navItems: Array<{
    key: string;
    label: string;
    view: NavView;
    count: number;
    icon: React.ReactNode;
    isAlert?: boolean;
  }> = [
    {
      key: 'timeline',
      label: 'Lịch trình',
      view: { kind: 'timeline' },
      count: todayCount,
      icon: <CalendarDays className="w-4 h-4" />,
    },
    {
      key: 'inbox',
      label: 'Hộp thư',
      view: { kind: 'inbox' },
      count: inboxCount,
      icon: <Inbox className="w-4 h-4" />,
    },
    {
      key: 'overdue',
      label: 'Quá hạn',
      view: { kind: 'overdue' },
      count: overdueCount,
      icon: <AlertCircle className="w-4 h-4" />,
      isAlert: true,
    },
  ];

  const isNavActive = (view: NavView): boolean => {
    if (view.kind !== activeView.kind) return false;
    if (view.kind === 'project' && activeView.kind === 'project') {
      return view.projectId === activeView.projectId;
    }
    return true;
  };

  const panelClass = isMobileOpen
    ? 'fixed inset-y-0 left-0 z-40 translate-x-0'
    : 'fixed inset-y-0 left-0 z-40 -translate-x-full md:static md:translate-x-0';

  return (
    <>
      {isMobileOpen && (
        <div
          className="fixed inset-0 z-30 bg-black/40 backdrop-blur-xs md:hidden"
          onClick={onCloseMobile}
        />
      )}

      <aside
        className={`${panelClass} w-64 shrink-0 flex flex-col border-r border-slate-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 transition-transform duration-200`}
      >
        <div className="h-14 px-4 flex items-center justify-between border-b border-slate-200/70 dark:border-zinc-800">
          <div className="flex items-center gap-2.5">
            <div className="w-7 h-7 rounded-lg bg-blue-600 text-white font-bold text-sm flex items-center justify-center shadow-xs">
              N
            </div>
            <span className="font-bold text-base tracking-tight">NotoTasks</span>
          </div>
          <button
            type="button"
            onClick={onCloseMobile}
            className="p-1.5 rounded-lg text-slate-500 hover:bg-slate-100 dark:hover:bg-zinc-800 md:hidden cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-3 space-y-5">
          <nav className="space-y-1">
            {navItems.map((item) => {
              const isSelected = isNavActive(item.view);
              return (
                <button
                  key={item.key}
                  type="button"
                  onClick={() => handleSelect(item.view)}
                  className={`w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm font-medium transition-colors cursor-pointer ${
                    isSelected
                      ? 'bg-blue-50 text-blue-700 dark:bg-blue-500/15 dark:text-blue-300'
                      : 'text-slate-700 dark:text-zinc-300 hover:bg-slate-100 dark:hover:bg-zinc-800/70'
                  }`}
                >
                  <span className="flex items-center gap-2.5">
                    <span className={item.isAlert && item.count > 0 ? 'text-rose-500' : ''}>
                      {item.icon}
                    </span>
                    <span>{item.label}</span>
                  </span>
                  {item.count > 0 && (
                    <span
                      className={`text-xs px-1.5 py-0.5 rounded-full font-semibold ${
                        item.isAlert
                          ? 'bg-rose-100 text-rose-600 dark:bg-rose-500/20 dark:text-rose-400'
                          : 'text-slate-400 dark:text-zinc-500'
                      }`}
                    >
                      {item.count}
                    </span>
                  )}
                </button>
              );
            })}
          </nav>

          <div>
            <div className="px-3 mb-2 flex items-center justify-between">
              <span className="text-[11px] font-semibold uppercase tracking-wider text-slate-400 dark:text-zinc-500">
                Dự án ({activeProjects.length})
              </span>
              <button
                type="button"
                onClick={() => setIsAddingProject((v) => !v)}
                className="p-1 rounded-md text-slate-400 hover:text-slate-700 dark:hover:text-zinc-200 hover:bg-slate-100 dark:hover:bg-zinc-800 cursor-pointer"
                title="Thêm dự án mới"
              >
                <Plus className="w-3.5 h-3.5" />
              </button>
            </div>

            {isAddingProject && (
              <form
                onSubmit={handleSubmitProject}
                className="mb-2 p-2.5 rounded-lg border border-slate-200 dark:border-zinc-700 bg-slate-50 dark:bg-zinc-800/50 space-y-2"
              >
                <input
                  type="text"
                  value={newProjectName}
                  onChange={(e) => setNewProjectName(e.target.value)}
                  placeholder="Tên dự án..."
                  autoFocus
                  className="w-full px-2.5 py-1.5 text-xs rounded-md border border-slate-300 dark:border-zinc-700 bg-white dark:bg-zinc-900 focus:outline-none focus:ring-2 focus:ring-blue-500"
                />
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    {PROJECT_COLORS.map((color) => (
                      <button
                        key={color}
                        type="button"
                        onClick={() => setNewProjectColor(color)}
                        className="w-4 h-4 rounded-full flex items-center justify-center cursor-pointer"
                        style={{ backgroundColor: color }}
                      >
                        {newProjectColor === color && <Check className="w-2.5 h-2.5 text-white" />}
                      </button>
                    ))}
                  </div>
                  <button
                    type="submit"
                    className="px-2.5 py-1 text-xs font-medium rounded-md bg-blue-600 text-white hover:bg-blue-700 cursor-pointer"
                  >
                    Tạo
                  </button>
                </div>
              </form>
            )}

            <div className="space-y-1">
              {activeProjects.map((project) => {
                const isSelected = isNavActive({ kind: 'project', projectId: project.id });
                const count = projectCounts[project.id] ?? 0;
                const resolvedColor = project.colorClass?.startsWith('#')
                  ? project.colorClass
                  : project.color || '#3b82f6';
                return (
                  <button
                    key={project.id}
                    type="button"
                    onClick={() => handleSelect({ kind: 'project', projectId: project.id })}
                    className={`w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm transition-colors cursor-pointer ${
                      isSelected
                        ? 'bg-blue-50 text-blue-700 dark:bg-blue-500/15 dark:text-blue-300 font-medium'
                        : 'text-slate-700 dark:text-zinc-300 hover:bg-slate-100 dark:hover:bg-zinc-800/70'
                    }`}
                  >
                    <span className="flex items-center gap-2.5 min-w-0">
                      <ProjectIconBadge icon={project.icon} color={resolvedColor} />
                      <span className="truncate">{project.name}</span>
                    </span>
                    {count > 0 && (
                      <span className="text-xs text-slate-400 dark:text-zinc-500 shrink-0 ml-2">
                        {count}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          </div>
        </div>

        <div className="p-3 border-t border-slate-200/70 dark:border-zinc-800 text-xs text-slate-500 dark:text-zinc-400">
          <div className="flex items-center gap-2">
            {isGasRuntime ? (
              <Cloud className="w-3.5 h-3.5 text-emerald-500 shrink-0" />
            ) : (
              <CloudOff className="w-3.5 h-3.5 text-amber-500 shrink-0" />
            )}
            <span className="truncate">
              {isGasRuntime
                ? userEmail || 'Google Drive (notoplus_data.json)'
                : 'Chế độ xem thử Local'}
            </span>
          </div>
        </div>
      </aside>
    </>
  );
}
