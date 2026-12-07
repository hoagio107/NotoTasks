import React from 'react';
import { isTaskOverdue, isTaskSpanningDate, type Task } from '@notoplus/tasks';
import { AppIcon, AppText, Row, Surface } from '@/components/ui';
import { getLunarDisplayText } from '@/hooks/useCalendar';
import { useMobileLocale, type AppStrings } from '@/i18n';
import { MobileTaskToolbar } from './MobileTaskToolbar';
import type { TaskListSectionDescriptor } from './TimeBlockSection';

export function buildInboxSections(
  pendingTasks: Task[],
  completedTasks: Task[],
  t: AppStrings,
): TaskListSectionDescriptor[] {
  return [
    {
      id: 'nodate',
      title: t.inbox.noDate,
      dotTone: 'primary',
      titleTone: 'default',
      tasks: pendingTasks,
      showDateLabel: false,
    },
    {
      id: 'completed',
      title: t.inbox.completedHeader(completedTasks.length),
      dotTone: 'success',
      titleTone: 'muted',
      tasks: completedTasks,
      showDateLabel: false,
      defaultCollapsed: true,
    },
  ];
}

export function partitionTodayTasks(
  tasks: Task[],
  todayStart: number,
  todayEnd: number,
  nowMs: number,
) {
  const overdueTasks: Task[] = [];
  const todayTasks: Task[] = [];
  const completedToday: Task[] = [];

  for (const task of tasks) {
    if (task.cancelled || task.parentId) continue;
    const isSpanToday = isTaskSpanningDate(task, todayStart, todayEnd);
    if (task.completed) {
      if (isSpanToday) completedToday.push(task);
      continue;
    }
    if (isTaskOverdue(task, nowMs)) overdueTasks.push(task);
    else if (isSpanToday) todayTasks.push(task);
  }
  return { overdueTasks, todayTasks, completedToday };
}

export interface TodayScreenHeaderProps {
  todayDate: Date;
  showLunar: boolean;
  onEnterSelectMode: () => void;
}

export const TodayScreenHeader: React.FC<TodayScreenHeaderProps> = ({
  todayDate,
  showLunar,
  onEnterSelectMode,
}) => {
  const { locale, intlLocale, t } = useMobileLocale();
  const todayLabel = todayDate.toLocaleDateString(intlLocale, {
    weekday: 'short',
    day: 'numeric',
    month: 'numeric',
  });

  return (
    <Surface variant="transparent" radius="none" className="px-4 pt-3 pb-1.5 gap-1">
      <Row justify="between" gap="sm">
        <Row gap="sm" isFlex>
          <AppText variant="title" weight="bold" numberOfLines={1}>
            {t.today.title}
          </AppText>
          <AppText variant="caption" tone="muted" numberOfLines={1}>
            {todayLabel}
          </AppText>
        </Row>
        <MobileTaskToolbar scope="today" onEnterSelectMode={onEnterSelectMode} />
      </Row>
      {showLunar ? (
        <Row gap="xs">
          <AppIcon name="moon" size="xs" tone="primary" />
          <AppText variant="caption" weight="medium" tone="primary">
            {`${getLunarDisplayText(todayDate, locale)} (${t.today.lunarSuffix})`}
          </AppText>
        </Row>
      ) : null}
    </Surface>
  );
};
