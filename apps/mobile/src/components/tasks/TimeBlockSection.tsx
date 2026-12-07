import React, { useCallback, useMemo, useState } from 'react';
import type { Task } from '@notoplus/tasks';
import { AppList, Box, SectionHeader, Stack } from '@/components/ui';
import type { SemanticTone } from '@/constants/theme';
import { MobileTaskItem, resolveSubtasksForTask } from './MobileTaskItem';

export interface TimeBlockSectionProps {
  title: string;
  timeStr?: string;
  dotTone?: SemanticTone;
  titleTone?: SemanticTone;
  tasks: Task[];
  subtasksByParentId?: Map<string, Task[]>;
  onPressTask: (task: Task) => void;
  onToggleTask: (task: Task) => void;
  onLongPressTask?: (task: Task) => void;
  isOverdue?: boolean;
  showDateLabel?: boolean;
  defaultCollapsed?: boolean;
  isSelectionMode?: boolean;
  selectedIds?: string[];
  onToggleSelectTask?: (task: Task) => void;
}

export const TimeBlockSection: React.FC<TimeBlockSectionProps> = ({
  title,
  timeStr,
  dotTone = 'primary',
  titleTone = 'default',
  tasks,
  subtasksByParentId,
  onPressTask,
  onToggleTask,
  onLongPressTask,
  isOverdue = false,
  showDateLabel = false,
  defaultCollapsed = false,
  isSelectionMode = false,
  selectedIds = [],
  onToggleSelectTask,
}) => {
  const [isCollapsed, setIsCollapsed] = useState(defaultCollapsed);

  if (tasks.length === 0) return null;

  return (
    <Stack className="mb-3">
      <SectionHeader
        title={title}
        rightText={timeStr}
        dotTone={dotTone}
        titleTone={titleTone}
        count={tasks.length}
        isCollapsible
        isCollapsed={isCollapsed}
        onPress={() => setIsCollapsed((prev) => !prev)}
      />
      {!isCollapsed ? (
        <Stack>
          {tasks.map((task, idx) => (
            <MobileTaskItem
              key={task.id}
              task={task}
              subtasks={resolveSubtasksForTask(task, subtasksByParentId)}
              onPress={onPressTask}
              onToggle={onToggleTask}
              onLongPress={onLongPressTask}
              isFirst={idx === 0}
              isLast={idx === tasks.length - 1}
              isOverdue={isOverdue}
              showDateLabel={showDateLabel}
              isSelectionMode={isSelectionMode}
              isSelected={selectedIds.includes(task.id)}
              onToggleSelect={onToggleSelectTask}
            />
          ))}
        </Stack>
      ) : null}
    </Stack>
  );
};

export interface TaskListSectionDescriptor {
  id: string;
  title: string;
  timeStr?: string;
  dotTone?: SemanticTone;
  titleTone?: SemanticTone;
  tasks: Task[];
  isOverdue?: boolean;
  showDateLabel?: boolean;
  defaultCollapsed?: boolean;
}

type FlatSectionRow =
  | {
      key: string;
      kind: 'header';
      sectionId: string;
      title: string;
      timeStr?: string;
      dotTone: SemanticTone;
      titleTone: SemanticTone;
      count: number;
      isCollapsed: boolean;
    }
  | {
      key: string;
      kind: 'task';
      task: Task;
      isFirst: boolean;
      isLast: boolean;
      isOverdue: boolean;
      showDateLabel: boolean;
    };

export interface VirtualizedTaskSectionsProps {
  sections: ReadonlyArray<TaskListSectionDescriptor>;
  subtasksByParentId?: Map<string, Task[]>;
  listHeader?: React.ReactElement | null;
  onPressTask: (task: Task) => void;
  onToggleTask: (task: Task) => void;
  onLongPressTask?: (task: Task) => void;
  isSelectionMode?: boolean;
  selectedIds?: string[];
  onToggleSelectTask?: (task: Task) => void;
}

export const VirtualizedTaskSections: React.FC<VirtualizedTaskSectionsProps> = ({
  sections,
  subtasksByParentId,
  listHeader,
  onPressTask,
  onToggleTask,
  onLongPressTask,
  isSelectionMode = false,
  selectedIds = [],
  onToggleSelectTask,
}) => {
  const [collapsedOverrides, setCollapsedOverrides] = useState<Record<string, boolean>>({});
  const selectedIdSet = useMemo(() => new Set(selectedIds), [selectedIds]);

  const toggleSection = useCallback((sectionId: string, fallbackCollapsed: boolean) => {
    setCollapsedOverrides((prev) => ({
      ...prev,
      [sectionId]: !(prev[sectionId] ?? fallbackCollapsed),
    }));
  }, []);

  const rows = useMemo(() => {
    const out: FlatSectionRow[] = [];
    for (const sec of sections) {
      if (sec.tasks.length === 0) continue;
      const isCollapsed = collapsedOverrides[sec.id] ?? Boolean(sec.defaultCollapsed);
      out.push({
        key: `hdr:${sec.id}`,
        kind: 'header',
        sectionId: sec.id,
        title: sec.title,
        timeStr: sec.timeStr,
        dotTone: sec.dotTone ?? 'primary',
        titleTone: sec.titleTone ?? 'default',
        count: sec.tasks.length,
        isCollapsed,
      });
      if (!isCollapsed) {
        sec.tasks.forEach((task, idx) => {
          out.push({
            key: `tsk:${sec.id}:${task.id}`,
            kind: 'task',
            task,
            isFirst: idx === 0,
            isLast: idx === sec.tasks.length - 1,
            isOverdue: Boolean(sec.isOverdue),
            showDateLabel: Boolean(sec.showDateLabel),
          });
        });
      }
    }
    return out;
  }, [sections, collapsedOverrides]);

  const renderRow = useCallback(
    ({ item }: { item: FlatSectionRow }) => {
      if (item.kind === 'header') {
        const sec = sections.find((s) => s.id === item.sectionId);
        return (
          <SectionHeader
            title={item.title}
            rightText={item.timeStr}
            dotTone={item.dotTone}
            titleTone={item.titleTone}
            count={item.count}
            isCollapsible
            isCollapsed={item.isCollapsed}
            onPress={() => toggleSection(item.sectionId, Boolean(sec?.defaultCollapsed))}
            className="pt-2"
          />
        );
      }
      return (
        <Box className={item.isLast ? 'mb-2' : undefined}>
          <MobileTaskItem
            task={item.task}
            subtasks={resolveSubtasksForTask(item.task, subtasksByParentId)}
            onPress={onPressTask}
            onToggle={onToggleTask}
            onLongPress={onLongPressTask}
            isFirst={item.isFirst}
            isLast={item.isLast}
            isOverdue={item.isOverdue}
            showDateLabel={item.showDateLabel}
            isSelectionMode={isSelectionMode}
            isSelected={selectedIdSet.has(item.task.id)}
            onToggleSelect={onToggleSelectTask}
          />
        </Box>
      );
    },
    [
      sections,
      toggleSection,
      subtasksByParentId,
      onPressTask,
      onToggleTask,
      onLongPressTask,
      isSelectionMode,
      selectedIdSet,
      onToggleSelectTask,
    ],
  );

  return (
    <AppList
      data={rows}
      keyExtractor={(item) => item.key}
      renderItem={renderRow}
      ListHeaderComponent={listHeader}
      className="flex-1 pt-2"
    />
  );
};
