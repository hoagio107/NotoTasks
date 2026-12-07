import React from 'react';
import type { GlobalTag, Task } from '@notoplus/tasks';
import {
  AppIcon,
  AppText,
  Checkbox,
  ColorSwatch,
  Dot,
  PressableRow,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

export interface TaskMetaBadgesProps {
  task: Task;
  scheduleInfo: { text: string; isLate: boolean } | null;
  isScheduleDanger: boolean;
  doneSubtasks: number;
  totalSubtasks: number;
  projectName?: string;
  projectColor?: string;
  showProjects: boolean;
  showTags: boolean;
  globalTags: GlobalTag[];
}

export const TaskMetaBadges: React.FC<TaskMetaBadgesProps> = ({
  task,
  scheduleInfo,
  isScheduleDanger,
  doneSubtasks,
  totalSubtasks,
  projectName,
  projectColor,
  showProjects,
  showTags,
  globalTags,
}) => {
  const t = useAppStrings();
  const visibleTags = showTags ? (task.tags ?? []) : [];

  return (
    <Row isWrap gap="sm">
      {scheduleInfo ? (
        <Row gap="xs">
          <AppIcon name="clock" size="xs" tone={isScheduleDanger ? 'destructive' : 'info'} />
          <AppText variant="caption" weight="medium" tone={isScheduleDanger ? 'destructive' : 'info'}>
            {scheduleInfo.text}
          </AppText>
        </Row>
      ) : null}

      {task.duration ? (
        <Row gap="xs">
          <AppIcon name="hourglass" size="xs" tone="muted" />
          <AppText variant="caption" tone="muted">
            {t.duration.minsShort(task.duration)}
          </AppText>
        </Row>
      ) : null}

      {task.repeatConfig ? <AppIcon name="repeat" size="xs" tone="primary" /> : null}
      {(task.reminders?.length ?? 0) > 0 ? (
        <AppIcon name="bell" size="xs" tone="warning" />
      ) : null}

      {totalSubtasks > 0 ? (
        <Row gap="xs">
          <AppIcon name="list-todo" size="xs" tone="muted" />
          <AppText variant="caption" tone="muted">
            {`${doneSubtasks}/${totalSubtasks}`}
          </AppText>
        </Row>
      ) : null}

      {showProjects && projectName && projectColor ? (
        <Row gap="xs">
          <ColorSwatch customColor={projectColor} size="xs" />
          <AppText variant="caption" tone="muted" numberOfLines={1}>
            {projectName}
          </AppText>
        </Row>
      ) : null}

      {visibleTags.map((tagName) => {
        const tagColor = globalTags.find(
          (g) => g.name.toLowerCase() === tagName.toLowerCase(),
        )?.color;
        return (
          <Surface key={tagName} variant="secondary" radius="md" className="px-2 py-0.5">
            <Row gap="xs">
              {tagColor ? <Dot customColor={tagColor} size="xs" /> : null}
              <AppText variant="caption" tone="muted">
                {`#${tagName}`}
              </AppText>
            </Row>
          </Surface>
        );
      })}
    </Row>
  );
};

export interface InlineSubtasksPreviewProps {
  subtasks: Task[];
  onToggleSubtask: (subtaskId: string) => void;
}

export const InlineSubtasksPreview: React.FC<InlineSubtasksPreviewProps> = ({
  subtasks,
  onToggleSubtask,
}) => {
  if (subtasks.length === 0) return null;

  return (
    <Stack gap="xs" className="pt-1 pl-1">
      {subtasks.slice(0, 4).map((sub) => (
        <PressableRow
          key={sub.id}
          onPress={() => onToggleSubtask(sub.id)}
          className="flex-row items-center gap-2 py-0.5"
        >
          <Checkbox
            isChecked={sub.completed}
            shape="square"
            size="sm"
            onToggle={() => onToggleSubtask(sub.id)}
          />
          <AppText
            variant="caption"
            tone={sub.completed ? 'muted' : 'default'}
            isStrikethrough={sub.completed}
            numberOfLines={1}
            isFlex
          >
            {sub.title}
          </AppText>
        </PressableRow>
      ))}
    </Stack>
  );
};

