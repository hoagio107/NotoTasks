import React, { useMemo } from 'react';
import { useTasksStore, type Task } from '@notoplus/tasks';
import {
  AppText,
  Badge,
  Dot,
  IconButton,
  KanbanBoardScroll,
  KanbanColumnShell,
  Row,
  Surface,
} from '@/components/ui';
import { MobileTaskItem, resolveSubtasksForTask } from '@/components/tasks/MobileTaskItem';
import { KANBAN_PRIORITY_COLUMNS } from '@/constants/tasks';
import { useAppStrings } from '@/i18n';

export interface ProjectKanbanBoardProps {
  tasks: Task[];
  subtasksByParentId?: Map<string, Task[]>;
  projectId: string;
  onPressTask: (task: Task) => void;
  onToggleTask: (task: Task) => void;
  onLongPressTask: (task: Task) => void;
  onCreateColumnTask: (priority: NonNullable<Task['priority']>) => void;
}

const PRIORITY_STEP_ORDER: ReadonlyArray<NonNullable<Task['priority']>> = [
  'urgent',
  'high',
  'medium',
  'low',
  'none',
];

export const ProjectKanbanBoard: React.FC<ProjectKanbanBoardProps> = ({
  tasks,
  subtasksByParentId,
  onPressTask,
  onToggleTask,
  onLongPressTask,
  onCreateColumnTask,
}) => {
  const t = useAppStrings();
  const updateTaskMetadata = useTasksStore((s) => s.updateTaskMetadata);

  const groupedByPriority = useMemo(() => {
    const map: Record<NonNullable<Task['priority']>, Task[]> = {
      urgent: [],
      high: [],
      medium: [],
      low: [],
      none: [],
    };
    for (const task of tasks) {
      const prio = task.priority ?? 'none';
      map[prio].push(task);
    }
    return map;
  }, [tasks]);

  const handleShiftPriority = (task: Task, delta: -1 | 1) => {
    const current = task.priority ?? 'none';
    const currentIdx = PRIORITY_STEP_ORDER.indexOf(current);
    const nextIdx = currentIdx + delta;
    if (nextIdx < 0 || nextIdx >= PRIORITY_STEP_ORDER.length) return;
    void updateTaskMetadata(task.id, { priority: PRIORITY_STEP_ORDER[nextIdx] });
  };

  return (
    <KanbanBoardScroll>
      {KANBAN_PRIORITY_COLUMNS.map((col, colIdx) => {
        const colTasks = groupedByPriority[col.id];
        return (
          <KanbanColumnShell
            key={col.id}
            header={
              <Row justify="between" className="px-1">
                <Row gap="xs">
                  <Dot tone={col.tone} size="sm" />
                  <AppText variant="label" weight="semibold">
                    {col.label}
                  </AppText>
                  <Badge label={String(colTasks.length)} tone="muted" size="xs" />
                </Row>
                <IconButton
                  icon="plus"
                  size="sm"
                  iconSize="sm"
                  variant="softPrimary"
                  tone="primary"
                  accessibilityLabel={t.projects.addColumnTask}
                  onPress={() => onCreateColumnTask(col.id)}
                />
              </Row>
            }
          >
            {colTasks.length === 0 ? (
              <Surface variant="muted" radius="lg" className="py-6 items-center">
                <AppText variant="caption" tone="muted">
                  {t.projects.emptyColumn}
                </AppText>
              </Surface>
            ) : (
              colTasks.map((task) => (
                <Surface key={task.id} variant="card" radius="lg" className="overflow-hidden">
                  <MobileTaskItem
                    task={task}
                    subtasks={resolveSubtasksForTask(task, subtasksByParentId)}
                    showDateLabel
                    onPress={onPressTask}
                    onToggle={onToggleTask}
                    onLongPress={onLongPressTask}
                  />
                  <Row justify="end" gap="sm" className="px-2 pb-2">
                    {colIdx > 0 ? (
                      <IconButton
                        icon="chevron-left"
                        size="sm"
                        iconSize="sm"
                        variant="secondary"
                        onPress={() => handleShiftPriority(task, -1)}
                      />
                    ) : null}
                    {colIdx < KANBAN_PRIORITY_COLUMNS.length - 1 ? (
                      <IconButton
                        icon="chevron-right"
                        size="sm"
                        iconSize="sm"
                        variant="secondary"
                        onPress={() => handleShiftPriority(task, 1)}
                      />
                    ) : null}
                  </Row>
                </Surface>
              ))
            )}
          </KanbanColumnShell>
        );
      })}
    </KanbanBoardScroll>
  );
};
