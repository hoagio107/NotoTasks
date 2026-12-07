import React from 'react';
import { formatLocalTime, startOfDay } from '@notoplus/tasks';
import {
  Chip,
  IconButton,
  Row,
  ScrollableChipBar,
  Stack,
  type AppIconName,
} from '@/components/ui';
import {
  PRIORITY_OPTIONS,
  PRIORITY_TONE_MAP,
  formatRepeatConfigSummary,
} from '@/constants/tasks';
import { PRIORITY_URGENT_COLOR, type SemanticTone } from '@/constants/theme';
import type { TaskFormDraft } from '@/hooks/useTaskEditForm';
import { useMobileLocale, type AppStrings } from '@/i18n';

export type TaskEditPickerKind =
  | 'none'
  | 'datetime'
  | 'time'
  | 'duration'
  | 'reminder'
  | 'repeat'
  | 'priority'
  | 'project'
  | 'tags';

interface SummaryChipConfig {
  key: string;
  label: string;
  icon?: AppIconName;
  dotColor?: string;
  tone?: SemanticTone;
  onPress: () => void;
  onRemove: () => void;
}

interface ToolbarButtonConfig {
  key: string;
  icon: AppIconName;
  label: string;
  isActive: boolean;
  tone: SemanticTone;
  customIconColor?: string;
  isIconFilled?: boolean;
  onPress: () => void;
}

function formatScheduleChipLabel(draft: TaskFormDraft, intlLocale: 'vi-VN' | 'en-US'): string | null {
  const startTs = draft.scheduledDate ?? draft.dueDate;
  const endTs = draft.dueDate ?? draft.scheduledDate;
  if (!startTs || !endTs) return null;
  const fmtDate = (ts: number) =>
    new Date(ts).toLocaleDateString(intlLocale, { day: 'numeric', month: 'numeric' });
  const isSpan = startOfDay(startTs) !== startOfDay(endTs);
  const datePart = isSpan ? `${fmtDate(startTs)} → ${fmtDate(endTs)}` : fmtDate(endTs);
  return draft.hasTime ? `${datePart} · ${formatLocalTime(endTs)}` : datePart;
}

function buildActiveMetaChips(
  draft: TaskFormDraft,
  intlLocale: 'vi-VN' | 'en-US',
  t: AppStrings,
  onOpenPicker: (picker: Exclude<TaskEditPickerKind, 'none'>) => void,
  onPatchDraft: (patch: Partial<TaskFormDraft>) => void,
): SummaryChipConfig[] {
  const chips: SummaryChipConfig[] = [];
  const scheduleLabel = formatScheduleChipLabel(draft, intlLocale);
  if (scheduleLabel) {
    chips.push({
      key: 'schedule',
      label: scheduleLabel,
      icon: 'calendar',
      onPress: () => onOpenPicker('datetime'),
      onRemove: () => onPatchDraft({ scheduledDate: undefined, dueDate: undefined, hasTime: false }),
    });
  }
  if (draft.duration) {
    chips.push({
      key: 'duration',
      label: t.taskEdit.durationLabel(draft.duration),
      icon: 'hourglass',
      onPress: () => onOpenPicker('duration'),
      onRemove: () => onPatchDraft({ duration: undefined }),
    });
  }
  if (draft.priority !== 'none') {
    const priorityMeta = PRIORITY_OPTIONS.find((opt) => opt.id === draft.priority);
    chips.push({
      key: 'priority',
      label: priorityMeta?.label ?? draft.priority,
      icon: 'flag',
      tone: PRIORITY_TONE_MAP[draft.priority],
      onPress: () => onOpenPicker('priority'),
      onRemove: () => onPatchDraft({ priority: 'none' }),
    });
  }
  if (draft.reminders.length > 0) {
    const hasAlarm = draft.reminders.some((r) => r.isAlarm);
    chips.push({
      key: 'reminders',
      label: hasAlarm
        ? `${t.taskEdit.remindersLabel(draft.reminders.length)} · ${t.reminders.alarmBadgeLabel}`
        : t.taskEdit.remindersLabel(draft.reminders.length),
      icon: hasAlarm ? 'alarm-clock' : 'bell',
      tone: hasAlarm ? 'warning' : undefined,
      onPress: () => onOpenPicker('reminder'),
      onRemove: () => onPatchDraft({ reminders: [] }),
    });
  }
  if (draft.repeatConfig) {
    chips.push({
      key: 'repeat',
      label: formatRepeatConfigSummary(draft.repeatConfig),
      icon: 'repeat',
      onPress: () => onOpenPicker('repeat'),
      onRemove: () => onPatchDraft({ repeatConfig: undefined }),
    });
  }
  if (draft.tags.length > 0) {
    chips.push({
      key: 'tags',
      label: `#${draft.tags.join(', #')}`,
      icon: 'tag',
      onPress: () => onOpenPicker('tags'),
      onRemove: () => onPatchDraft({ tags: [] }),
    });
  }
  return chips;
}

export interface TaskFormActionBarProps {
  draft: TaskFormDraft;
  projectName?: string;
  projectColor?: string;
  subtasksCount: number;
  isSubtasksExpanded: boolean;
  onOpenPicker: (picker: Exclude<TaskEditPickerKind, 'none'>) => void;
  onToggleSubtasks: () => void;
  onPatchDraft: (patch: Partial<TaskFormDraft>) => void;
}

function buildToolbarButtons(params: {
  draft: TaskFormDraft;
  projectName?: string;
  subtasksCount: number;
  isSubtasksExpanded: boolean;
  t: AppStrings;
  onOpenPicker: (picker: Exclude<TaskEditPickerKind, 'none'>) => void;
  onToggleSubtasks: () => void;
}): ToolbarButtonConfig[] {
  const { draft, projectName, subtasksCount, isSubtasksExpanded, t, onOpenPicker, onToggleSubtasks } = params;
  const hasSchedule = Boolean(draft.dueDate ?? draft.scheduledDate);
  return [
    {
      key: 'datetime',
      icon: 'calendar',
      label: t.taskEdit.dateFieldLabel,
      isActive: hasSchedule,
      tone: 'primary',
      onPress: () => onOpenPicker('datetime'),
    },
    {
      key: 'time',
      icon: 'clock',
      label: t.datePicker.timeLabel,
      isActive: Boolean(draft.hasTime && hasSchedule),
      tone: 'primary',
      onPress: () => onOpenPicker('time'),
    },
    {
      key: 'duration',
      icon: 'hourglass',
      label: t.duration.modalTitle,
      isActive: Boolean(draft.duration),
      tone: 'primary',
      onPress: () => onOpenPicker('duration'),
    },
    {
      key: 'priority',
      icon: 'flag',
      label: t.taskEdit.priorityFieldLabel,
      isActive: draft.priority !== 'none',
      tone: PRIORITY_TONE_MAP[draft.priority],
      customIconColor: draft.priority === 'urgent' ? PRIORITY_URGENT_COLOR : undefined,
      isIconFilled: draft.priority !== 'none',
      onPress: () => onOpenPicker('priority'),
    },
    {
      key: 'reminder',
      icon: draft.reminders.some((r) => r.isAlarm) ? 'alarm-clock' : 'bell',
      label: t.reminders.modalTitle,
      isActive: draft.reminders.length > 0,
      tone: draft.reminders.some((r) => r.isAlarm) ? 'warning' : 'primary',
      onPress: () => onOpenPicker('reminder'),
    },
    {
      key: 'tags',
      icon: 'tag',
      label: t.taskEdit.tagsFieldLabel,
      isActive: draft.tags.length > 0,
      tone: 'primary',
      onPress: () => onOpenPicker('tags'),
    },
    {
      key: 'repeat',
      icon: 'repeat',
      label: t.repeat.modalTitle,
      isActive: Boolean(draft.repeatConfig),
      tone: 'primary',
      onPress: () => onOpenPicker('repeat'),
    },
    {
      key: 'subtasks',
      icon: 'list-todo',
      label: t.taskEdit.subtasksFieldLabel,
      isActive: isSubtasksExpanded || subtasksCount > 0,
      tone: 'primary',
      onPress: onToggleSubtasks,
    },
    {
      key: 'project',
      icon: projectName ? 'folder' : 'inbox',
      label: projectName ?? t.taskEdit.inboxProject,
      isActive: Boolean(projectName),
      tone: 'primary',
      onPress: () => onOpenPicker('project'),
    },
  ];
}

export const TaskFormActionBar: React.FC<TaskFormActionBarProps> = ({
  draft,
  projectName,
  projectColor,
  subtasksCount,
  isSubtasksExpanded,
  onOpenPicker,
  onToggleSubtasks,
  onPatchDraft,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const toolbarButtons = buildToolbarButtons({
    draft,
    projectName,
    subtasksCount,
    isSubtasksExpanded,
    t,
    onOpenPicker,
    onToggleSubtasks,
  });

  const metaChips = buildActiveMetaChips(draft, intlLocale, t, onOpenPicker, onPatchDraft);
  if (projectName) {
    metaChips.push({
      key: 'project',
      label: projectName,
      icon: projectColor ? undefined : 'folder',
      dotColor: projectColor,
      onPress: () => onOpenPicker('project'),
      onRemove: () => onPatchDraft({ projectId: undefined }),
    });
  }

  return (
    <Stack gap="sm">
      <Row gap="xs" isWrap>
        {toolbarButtons.map((btn) => (
          <IconButton
            key={btn.key}
            icon={btn.icon}
            size="md"
            iconSize="sm"
            shape="rounded"
            variant={btn.isActive ? 'softPrimary' : 'ghost'}
            tone={btn.isActive ? btn.tone : 'muted'}
            customIconColor={btn.isActive ? btn.customIconColor : undefined}
            isIconFilled={btn.isIconFilled}
            accessibilityLabel={btn.label}
            onPress={btn.onPress}
          />
        ))}
      </Row>

      {metaChips.length > 0 ? (
        <ScrollableChipBar>
          {metaChips.map((chip) => (
            <Chip
              key={chip.key}
              label={chip.label}
              icon={chip.icon}
              dotColor={chip.dotColor}
              tone={chip.tone}
              isSelected={!chip.tone}
              onPress={chip.onPress}
              onRemove={chip.onRemove}
            />
          ))}
        </ScrollableChipBar>
      ) : null}
    </Stack>
  );
};
