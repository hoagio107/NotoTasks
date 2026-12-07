import React from 'react';
import { formatLocalTime, type ParsedVoiceTask, type Task } from '@notoplus/tasks';
import {
  AppIcon,
  AppText,
  Badge,
  type AppIconName,
  type BadgeProps,
  Row,
  Surface,
} from '@/components/ui';
import { formatRepeatConfigSummary } from '@/constants/tasks';
import { useMobileLocale, type AppStrings } from '@/i18n';

const PRIORITY_BADGE_TONE: Record<NonNullable<Task['priority']>, NonNullable<BadgeProps['tone']>> = {
  none: 'muted',
  low: 'success',
  medium: 'warning',
  high: 'destructive',
  urgent: 'destructive',
};

interface PreviewBadgeItem {
  key: string;
  label: string;
  tone: NonNullable<BadgeProps['tone']>;
  icon: AppIconName;
}

function buildReminderBadge(parsedTask: ParsedVoiceTask, t: AppStrings): PreviewBadgeItem | null {
  if (parsedTask.reminders.length === 0) return null;
  return parsedTask.isAlarm
    ? { key: 'reminder', label: t.reminders.alarmModeTitle, tone: 'warning', icon: 'alarm-clock' }
    : { key: 'reminder', label: t.voice.parsedReminderOn, tone: 'info', icon: 'bell' };
}

function buildProjectBadge(parsedTask: ParsedVoiceTask, t: AppStrings): PreviewBadgeItem | null {
  if (!parsedTask.projectName) return null;
  if (parsedTask.isNewProject) {
    return {
      key: 'project',
      label: t.voice.parsedNewProject(parsedTask.projectName),
      tone: 'success',
      icon: 'folder-plus',
    };
  }
  return { key: 'project', label: parsedTask.projectName, tone: 'primary', icon: 'folder' };
}

function buildMetaBadges(parsedTask: ParsedVoiceTask, t: AppStrings): PreviewBadgeItem[] {
  const badges: PreviewBadgeItem[] = [];
  const reminderBadge = buildReminderBadge(parsedTask, t);
  if (reminderBadge) badges.push(reminderBadge);
  if (parsedTask.repeatConfig) {
    badges.push({
      key: 'repeat',
      label: formatRepeatConfigSummary(parsedTask.repeatConfig),
      tone: 'primary',
      icon: 'repeat',
    });
  }
  const projectBadge = buildProjectBadge(parsedTask, t);
  if (projectBadge) badges.push(projectBadge);
  if (parsedTask.priority !== 'none') {
    badges.push({
      key: 'priority',
      label: t.priorities[parsedTask.priority],
      tone: PRIORITY_BADGE_TONE[parsedTask.priority],
      icon: 'flag',
    });
  }
  for (const tagName of parsedTask.tags) {
    badges.push({ key: `tag:${tagName}`, label: `#${tagName}`, tone: 'accent', icon: 'tag' });
  }
  return badges;
}

export interface VoiceParsedPreviewCardProps {
  parsedTask: ParsedVoiceTask;
}

export const VoiceParsedPreviewCard: React.FC<VoiceParsedPreviewCardProps> = ({ parsedTask }) => {
  const { intlLocale, t } = useMobileLocale();
  const hasSchedule = parsedTask.scheduledDate !== undefined;
  const dateLabel = hasSchedule
    ? new Date(parsedTask.scheduledDate as number).toLocaleDateString(intlLocale, {
        weekday: 'short',
        day: 'numeric',
        month: 'numeric',
        year: 'numeric',
      })
    : t.voice.parsedNoDate;
  const timeLabel =
    hasSchedule && parsedTask.hasTime
      ? formatLocalTime(parsedTask.scheduledDate as number)
      : null;
  const metaBadges = buildMetaBadges(parsedTask, t);

  return (
    <Surface variant="card" radius="xl" className="p-3.5 border border-border gap-2">
      <Row gap="xs">
        <AppIcon name="sparkles" size="xs" tone="primary" />
        <AppText variant="label" tone="primary" weight="semibold">
          {t.voice.parsedPreviewLabel}
        </AppText>
      </Row>

      <AppText variant="body" weight="semibold" numberOfLines={2}>
        {parsedTask.title || t.voice.parsedTitleLabel}
      </AppText>

      <Row isWrap gap="xs">
        <Badge
          label={timeLabel ? `${dateLabel} · ${timeLabel}` : dateLabel}
          tone={hasSchedule ? 'info' : 'muted'}
          size="xs"
          icon="calendar"
        />
        {metaBadges.map((item) => (
          <Badge key={item.key} label={item.label} tone={item.tone} size="xs" icon={item.icon} />
        ))}
      </Row>
    </Surface>
  );
};
