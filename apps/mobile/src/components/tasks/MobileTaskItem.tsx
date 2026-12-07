import React, { useMemo } from 'react';
import {
  formatLocalTime,
  hasExplicitTime,
  isSameLocalDay,
  isTaskOverdue,
  MS_PER_DAY,
  parseVirtualTaskId,
  startOfDay,
  useTasksStore,
  type Task,
} from '@notoplus/tasks';
import {
  AppText,
  Checkbox,
  Divider,
  PressableRow,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { PRIORITY_TONE_MAP, TASK_LONG_PRESS_DELAY_MS } from '@/constants/tasks';
import { resolveProjectColor } from '@/constants/theme';
import { useMobileLocale, type AppStrings } from '@/i18n';
import { InlineSubtasksPreview, TaskMetaBadges } from './TaskMetaBadges';

const EMPTY_SUBTASKS: Task[] = [];

export function resolveSubtasksForTask(
  task: Task,
  subtasksByParentId?: Map<string, Task[]>,
): Task[] {
  if (!subtasksByParentId) return EMPTY_SUBTASKS;
  const key = parseVirtualTaskId(task.id)?.sourceTaskId ?? task.id;
  return subtasksByParentId.get(key) ?? EMPTY_SUBTASKS;
}

function formatShortDay(ts: number, todayMs: number, intlLocale: string, t: AppStrings): string {
  const dayMs = startOfDay(ts);
  if (isSameLocalDay(dayMs, todayMs)) return t.inbox.today;
  if (isSameLocalDay(dayMs, todayMs + MS_PER_DAY)) return t.inbox.tomorrow;
  return new Date(ts).toLocaleDateString(intlLocale, { day: 'numeric', month: 'numeric' });
}

function formatScheduleText(
  task: Task,
  showDateLabel: boolean,
  intlLocale: string,
  t: AppStrings,
): { text: string; isLate: boolean } | null {
  const startTs = task.scheduledDate ?? task.dueDate;
  if (!startTs) return null;

  const now = Date.now();
  const todayMs = startOfDay(now);
  const endTs = task.dueDate && !isSameLocalDay(startTs, task.dueDate) ? task.dueDate : undefined;
  const hasClockTime = task.hasTime ?? hasExplicitTime(startTs);

  const timeSuffix = hasClockTime ? ` · ${formatLocalTime(startTs)}` : '';
  let label = '';
  if (endTs) {
    const startStr = formatShortDay(startTs, todayMs, intlLocale, t);
    const endStr = formatShortDay(endTs, todayMs, intlLocale, t);
    label = `${startStr} → ${endStr}${timeSuffix}`;
  } else if (showDateLabel) {
    label = `${formatShortDay(startTs, todayMs, intlLocale, t)}${timeSuffix}`;
  } else if (hasClockTime) {
    label = formatLocalTime(startTs);
  }

  if (!label) return null;
  return { text: label, isLate: isTaskOverdue(task, now) };
}

export interface MobileTaskItemProps {
  task: Task;
  subtasks?: Task[];
  onPress: (task: Task) => void;
  onToggle: (task: Task) => void;
  onLongPress?: (task: Task) => void;
  isFirst?: boolean;
  isLast?: boolean;
  isOverdue?: boolean;
  showDateLabel?: boolean;
  isSelectionMode?: boolean;
  isSelected?: boolean;
  onToggleSelect?: (task: Task) => void;
}

function useTaskDisplayMeta(
  task: Task,
  subtasks: Task[],
  isOverdue: boolean,
  showDateLabel: boolean,
) {
  const { intlLocale, t } = useMobileLocale();
  const projects = useTasksStore((s) => s.projects);
  const globalTags = useTasksStore((s) => s.globalTags);
  const showSubtasksInList = useTasksStore((s) => s.showSubtasksInList);
  const showDescriptionsInList = useTasksStore((s) => s.showDescriptionsInList);
  const showTagsInList = useTasksStore((s) => s.showTagsInList);
  const showProjectsInList = useTasksStore((s) => s.showProjectsInList);
  const toggleTask = useTasksStore((s) => s.toggleTask);

  const project = useMemo(
    () => (task.projectId ? projects.find((p) => p.id === task.projectId) : undefined),
    [projects, task.projectId],
  );

  const scheduleInfo = formatScheduleText(task, showDateLabel, intlLocale, t);
  const isDone = task.completed || Boolean(task.cancelled);
  const doneSubtasks = useMemo(
    () => subtasks.filter((sub) => sub.completed).length,
    [subtasks],
  );
  const isScheduleDanger = !isDone && (isOverdue || Boolean(scheduleInfo?.isLate));
  const checkTone = isDone ? 'muted' : PRIORITY_TONE_MAP[task.priority ?? 'none'];

  return {
    project,
    subtasks,
    doneSubtasks,
    scheduleInfo,
    isDone,
    isScheduleDanger,
    checkTone,
    globalTags,
    showSubtasksInList,
    showDescriptionsInList,
    showTagsInList,
    showProjectsInList,
    toggleTask,
  };
}

interface TaskLeadingCheckProps {
  isSelectionMode: boolean;
  isSelected: boolean;
  isDone: boolean;
  checkTone: ReturnType<typeof useTaskDisplayMeta>['checkTone'];
  onSelect: () => void;
  onToggleDone: () => void;
}

const TaskLeadingCheck: React.FC<TaskLeadingCheckProps> = ({
  isSelectionMode,
  isSelected,
  isDone,
  checkTone,
  onSelect,
  onToggleDone,
}) =>
  isSelectionMode ? (
    <Checkbox isChecked={isSelected} shape="square" tone="primary" onToggle={onSelect} className="mt-0.5" />
  ) : (
    <Checkbox isChecked={isDone} tone={checkTone} onToggle={onToggleDone} className="mt-0.5" />
  );

function resolveItemSurfaceStyle(isSelected: boolean, isDone: boolean) {
  return {
    variant: (isSelected ? 'primarySoft' : 'transparent') as 'primarySoft' | 'transparent',
    className: isDone && !isSelected ? 'opacity-60' : undefined,
  };
}

interface TaskTitleRowProps {
  title: string;
  isDone: boolean;
  scheduleInfo: { text: string; isLate: boolean } | null;
  isScheduleDanger: boolean;
}

const TaskTitleRow: React.FC<TaskTitleRowProps> = ({
  title,
  isDone,
  scheduleInfo,
  isScheduleDanger,
}) => (
  <Row align="start" justify="between" gap="sm">
    <Stack isFlex>
      <AppText
        variant="body"
        weight={isDone ? 'normal' : 'medium'}
        tone={isDone ? 'muted' : 'default'}
        isStrikethrough={isDone}
        numberOfLines={2}
      >
        {title}
      </AppText>
    </Stack>
    {scheduleInfo ? (
      <AppText
        variant="caption"
        weight="medium"
        tone={isScheduleDanger ? 'destructive' : 'primary'}
        numberOfLines={1}
      >
        {scheduleInfo.text}
      </AppText>
    ) : null}
  </Row>
);

const MobileTaskItemBase: React.FC<MobileTaskItemProps> = (props) => {
  const { task, onPress, onToggle, onLongPress, onToggleSelect } = props;
  const subtasks = props.subtasks ?? EMPTY_SUBTASKS;
  const isSelectionMode = Boolean(props.isSelectionMode);
  const isSelected = Boolean(props.isSelected);
  const isLast = props.isLast ?? true;

  const meta = useTaskDisplayMeta(
    task,
    subtasks,
    Boolean(props.isOverdue),
    Boolean(props.showDateLabel),
  );
  const surface = resolveItemSurfaceStyle(isSelected, meta.isDone);
  const projectColor = meta.project ? resolveProjectColor(meta.project.colorClass) : undefined;
  const handleLongPress = onLongPress ? () => onLongPress(task) : undefined;

  return (
    <Surface variant={surface.variant} radius="none" className={surface.className}>
      <PressableRow
        onPress={() => (isSelectionMode && onToggleSelect ? onToggleSelect(task) : onPress(task))}
        onLongPress={handleLongPress}
        delayLongPress={TASK_LONG_PRESS_DELAY_MS}
        className="px-4 py-3"
      >
        <Row align="start" gap="md">
          <TaskLeadingCheck
            isSelectionMode={isSelectionMode}
            isSelected={isSelected}
            isDone={meta.isDone}
            checkTone={meta.checkTone}
            onSelect={() => onToggleSelect?.(task)}
            onToggleDone={() => onToggle(task)}
          />
          <Stack isFlex gap="xs">
            <TaskTitleRow
              title={task.title}
              isDone={meta.isDone}
              scheduleInfo={meta.scheduleInfo}
              isScheduleDanger={meta.isScheduleDanger}
            />
            {meta.showDescriptionsInList && task.description ? (
              <AppText variant="caption" tone="muted" numberOfLines={2}>{task.description}</AppText>
            ) : null}
            <TaskMetaBadges
              task={task}
              scheduleInfo={null}
              isScheduleDanger={meta.isScheduleDanger}
              doneSubtasks={meta.doneSubtasks}
              totalSubtasks={meta.subtasks.length}
              projectName={meta.project?.name}
              projectColor={projectColor}
              showProjects={meta.showProjectsInList}
              showTags={meta.showTagsInList}
              globalTags={meta.globalTags}
            />
            {meta.showSubtasksInList ? (
              <InlineSubtasksPreview
                subtasks={meta.subtasks}
                onToggleSubtask={(subId) => void meta.toggleTask(subId)}
              />
            ) : null}
          </Stack>
        </Row>
      </PressableRow>
      {!isLast ? <Divider inset="md" /> : null}
    </Surface>
  );
};

export const MobileTaskItem = React.memo(MobileTaskItemBase);
