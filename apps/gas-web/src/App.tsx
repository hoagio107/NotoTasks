import { useEffect, useMemo, useState } from 'react';
import { ChevronDown, ChevronRight } from 'lucide-react';
import { useShallow } from 'zustand/react/shallow';
import { addDays, startOfDay, useTasksStore, type Project, type Task } from '@notoplus/tasks';
import { AppHeader } from '@/components/AppHeader';
import { QuickAddBar } from '@/components/QuickAddBar';
import { Sidebar, type NavView } from '@/components/Sidebar';
import { TaskDetailDrawer } from '@/components/TaskDetailDrawer';
import { TaskRow } from '@/components/TaskRow';
import { WeekDateStrip } from '@/components/WeekDateStrip';
import {
  gasStorageAdapter,
  syncWithGoogleDriveNow,
  useGasSyncStore,
} from '@/services/gasStorageAdapter';
import { buildWeekStripDays, formatShortDateVi } from '@/utils/dateDisplayUtils';
import {
  computeSidebarCounts,
  computeSubtaskStatsByParent,
  filterTasksForView,
  sortTasksChronologically,
} from '@/utils/taskViewUtils';

const THEME_STORAGE_KEY = 'nototasks-gas-theme';

function readInitialDarkMode(): boolean {
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === 'dark') return true;
    if (saved === 'light') return false;
  } catch (err) {
    console.warn('[App] Could not read theme preference:', err);
  }
  return window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false;
}

function getHeaderTitle(
  activeView: NavView,
  selectedDayMs: number,
  projectMap: Map<string, Project>,
): string {
  if (activeView.kind === 'timeline') return `Lịch trình · ${formatShortDateVi(selectedDayMs)}`;
  if (activeView.kind === 'inbox') return 'Hộp thư (Chưa lên lịch)';
  if (activeView.kind === 'overdue') return 'Công việc quá hạn';
  return projectMap.get(activeView.projectId)?.name ?? 'Dự án';
}

export function App() {
  const {
    tasks,
    projects,
    isInitialized,
    initStore,
    addTask,
    toggleTask,
    updateTaskMetadata,
    deleteTask,
    addProject,
  } = useTasksStore(
    useShallow((s) => ({
      tasks: s.tasks,
      projects: s.projects,
      isInitialized: s.isInitialized,
      initStore: s.initStore,
      addTask: s.addTask,
      toggleTask: s.toggleTask,
      updateTaskMetadata: s.updateTaskMetadata,
      deleteTask: s.deleteTask,
      addProject: s.addProject,
    })),
  );

  const { syncStatus, errorMessage } = useGasSyncStore(
    useShallow((s) => ({
      syncStatus: s.status,
      errorMessage: s.errorMessage,
    })),
  );

  const [activeView, setActiveView] = useState<NavView>({ kind: 'timeline' });
  const [selectedDayMs, setSelectedDayMs] = useState<number>(() => startOfDay(Date.now()));
  const [weekAnchorMs, setWeekAnchorMs] = useState<number>(() => startOfDay(Date.now()));
  const [searchQuery, setSearchQuery] = useState('');
  const [isMobileSidebarOpen, setIsMobileSidebarOpen] = useState(false);
  const [showCompleted, setShowCompleted] = useState(false);
  const [selectedTaskId, setSelectedTaskId] = useState<string | null>(null);
  const [isDarkMode, setIsDarkMode] = useState<boolean>(readInitialDarkMode);

  useEffect(() => {
    void initStore(gasStorageAdapter);
  }, [initStore]);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', isDarkMode);
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, isDarkMode ? 'dark' : 'light');
    } catch (err) {
      console.warn('[App] Could not persist theme preference:', err);
    }
  }, [isDarkMode]);

  const projectMap = useMemo(() => new Map(projects.map((p) => [p.id, p])), [projects]);
  const subtaskStatsByParent = useMemo(() => computeSubtaskStatsByParent(tasks), [tasks]);
  const sidebarCounts = useMemo(() => computeSidebarCounts(tasks), [tasks]);
  const weekDays = useMemo(
    () => buildWeekStripDays(weekAnchorMs, selectedDayMs, tasks),
    [weekAnchorMs, selectedDayMs, tasks],
  );
  const visibleTasks = useMemo(
    () => sortTasksChronologically(filterTasksForView(tasks, activeView, selectedDayMs, searchQuery)),
    [tasks, activeView, selectedDayMs, searchQuery],
  );
  const activeTasks = useMemo(() => visibleTasks.filter((t) => !t.completed), [visibleTasks]);
  const completedTasks = useMemo(() => visibleTasks.filter((t) => t.completed), [visibleTasks]);

  const selectedTask = useMemo(
    () => (selectedTaskId ? tasks.find((t) => t.id === selectedTaskId) ?? null : null),
    [tasks, selectedTaskId],
  );
  const selectedSubtasks = useMemo(
    () => (selectedTaskId ? tasks.filter((t) => t.parentId === selectedTaskId && !t.cancelled) : []),
    [tasks, selectedTaskId],
  );

  const resolveTaskId = (task: Task): string | undefined =>
    task.isVirtualOccurrence ? task.virtualSourceTaskId : task.id;

  const isListEmpty = activeTasks.length === 0 && completedTasks.length === 0;

  return (
    <div className="h-screen w-screen flex overflow-hidden bg-slate-50 dark:bg-zinc-950 text-slate-900 dark:text-zinc-100">
      <Sidebar
        activeView={activeView}
        projects={projects}
        todayCount={sidebarCounts.todayCount}
        inboxCount={sidebarCounts.inboxCount}
        overdueCount={sidebarCounts.overdueCount}
        projectCounts={sidebarCounts.projectCounts}
        isMobileOpen={isMobileSidebarOpen}
        onCloseMobile={() => setIsMobileSidebarOpen(false)}
        onSelectView={setActiveView}
        onCreateProject={(name, color) => {
          void addProject(name, color, 'folder');
        }}
      />

      <main className="flex-1 min-w-0 flex flex-col overflow-hidden">
        <AppHeader
          title={getHeaderTitle(activeView, selectedDayMs, projectMap)}
          searchQuery={searchQuery}
          syncStatus={syncStatus}
          errorMessage={errorMessage}
          isDarkMode={isDarkMode}
          onOpenMobileSidebar={() => setIsMobileSidebarOpen(true)}
          onSearchChange={setSearchQuery}
          onSyncNow={() => {
            void syncWithGoogleDriveNow();
          }}
          onToggleDarkMode={() => setIsDarkMode((v) => !v)}
        />

        <div className="flex-1 overflow-y-auto px-4 py-5">
          <div className="max-w-3xl mx-auto space-y-4">
            {errorMessage && (
              <div className="rounded-xl border border-rose-200 dark:border-rose-500/30 bg-rose-50 dark:bg-rose-500/10 px-3.5 py-2.5 text-xs text-rose-700 dark:text-rose-300">
                Lỗi đồng bộ Google Drive: {errorMessage}
              </div>
            )}

            {activeView.kind === 'timeline' && (
              <WeekDateStrip
                days={weekDays}
                selectedDayMs={selectedDayMs}
                onSelectDay={(ts) => setSelectedDayMs(ts)}
                onShiftWeek={(delta) => setWeekAnchorMs((prev) => addDays(prev, delta))}
                onJumpToday={() => {
                  const today = startOfDay(Date.now());
                  setSelectedDayMs(today);
                  setWeekAnchorMs(today);
                }}
              />
            )}

            <QuickAddBar
              defaultScheduledDate={activeView.kind === 'timeline' ? selectedDayMs : undefined}
              defaultProjectId={activeView.kind === 'project' ? activeView.projectId : undefined}
              projects={projects}
              onAdd={(draft) => {
                void addTask(draft.title, {
                  scheduledDate: draft.scheduledDate,
                  dueDate: draft.dueDate,
                  hasTime: draft.hasTime,
                  priority: draft.priority,
                  projectId: draft.projectId,
                  tags: draft.tags,
                  repeatConfig: draft.repeatConfig,
                });
              }}
            />

            {!isInitialized ? (
              <div className="py-16 text-center text-sm text-slate-400">
                Đang tải dữ liệu từ Google Drive...
              </div>
            ) : isListEmpty ? (
              <div className="py-16 text-center rounded-xl border border-dashed border-slate-200 dark:border-zinc-800 text-sm text-slate-400 dark:text-zinc-500">
                Không có công việc nào trong mục này.
              </div>
            ) : (
              <div className="space-y-2">
                {activeTasks.map((task) => (
                  <TaskRow
                    key={task.id}
                    task={task}
                    project={task.projectId ? projectMap.get(task.projectId) : undefined}
                    subtaskStats={subtaskStatsByParent[task.id]}
                    onToggle={(t) => {
                      const id = resolveTaskId(t);
                      if (id) void toggleTask(id);
                    }}
                    onSelect={(t) => {
                      const id = resolveTaskId(t);
                      if (id) setSelectedTaskId(id);
                    }}
                  />
                ))}

                {completedTasks.length > 0 && (
                  <div className="pt-3">
                    <button
                      type="button"
                      onClick={() => setShowCompleted((v) => !v)}
                      className="inline-flex items-center gap-1.5 text-xs font-semibold text-slate-500 dark:text-zinc-400 hover:text-slate-700 dark:hover:text-zinc-200 mb-2 cursor-pointer"
                    >
                      {showCompleted ? (
                        <ChevronDown className="w-4 h-4" />
                      ) : (
                        <ChevronRight className="w-4 h-4" />
                      )}
                      <span>Đã hoàn thành ({completedTasks.length})</span>
                    </button>

                    {showCompleted && (
                      <div className="space-y-2">
                        {completedTasks.map((task) => (
                          <TaskRow
                            key={task.id}
                            task={task}
                            project={task.projectId ? projectMap.get(task.projectId) : undefined}
                            subtaskStats={subtaskStatsByParent[task.id]}
                            onToggle={(t) => {
                              const id = resolveTaskId(t);
                              if (id) void toggleTask(id);
                            }}
                            onSelect={(t) => {
                              const id = resolveTaskId(t);
                              if (id) setSelectedTaskId(id);
                            }}
                          />
                        ))}
                      </div>
                    )}
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      </main>

      <TaskDetailDrawer
        task={selectedTask}
        subtasks={selectedSubtasks}
        projects={projects}
        onClose={() => setSelectedTaskId(null)}
        onSave={(taskId, patch) => {
          void updateTaskMetadata(taskId, patch);
        }}
        onDelete={(taskId) => {
          void deleteTask(taskId);
        }}
        onAddSubtask={(parentId, title) => {
          void addTask(title, { parentId });
        }}
        onToggleSubtask={(subtaskId) => {
          void toggleTask(subtaskId);
        }}
        onDeleteSubtask={(subtaskId) => {
          void deleteTask(subtaskId);
        }}
      />
    </div>
  );
}
