import React, { useMemo } from 'react';
import { useNotesStore } from '@notoplus/notes';
import { isTaskOverdue, partitionRecurringTasks, useTasksStore } from '@notoplus/tasks';
import type { MobileAppFlavor } from '@/api/appFlavor';
import {
  AppLogo,
  AppScrollView,
  AppText,
  Badge,
  Divider,
  ListItem,
  Screen,
  Stack,
  type AppIconName,
} from '@/components/ui';
import type { WorkspaceRoute } from '@/components/navigation/BottomTabBar';
import type { SemanticTone } from '@/constants/theme';
import { useDayAnchorStore } from '@/hooks/useAppLifecycle';
import { useAppStrings, type AppStrings } from '@/i18n';

export interface WorkspaceHubScreenProps {
  flavor?: MobileAppFlavor;
  onNavigate: (route: WorkspaceRoute) => void;
}

interface HubItemConfig {
  route: WorkspaceRoute;
  title: string;
  subtitle: string;
  icon: AppIconName;
  tone: SemanticTone;
  badgeText?: string;
  badgeTone?: 'destructive' | 'info' | 'primary' | 'success';
}

function buildNotoTasksHubItems(
  t: AppStrings,
  overdueCount: number,
  tagsCount: number,
  recurringCount: number,
): HubItemConfig[] {
  return [
    {
      route: 'overdue',
      title: t.workspace.overdueCard,
      subtitle: t.workspace.overdueDesc,
      icon: 'alert-circle',
      tone: 'destructive',
      badgeText: overdueCount > 0 ? String(overdueCount) : undefined,
      badgeTone: 'destructive',
    },
    {
      route: 'tags',
      title: t.workspace.tagsCard,
      subtitle: t.workspace.tagsDesc,
      icon: 'tag',
      tone: 'info',
      badgeText: tagsCount > 0 ? String(tagsCount) : undefined,
      badgeTone: 'info',
    },
    {
      route: 'recurring',
      title: t.workspace.recurringCard,
      subtitle: t.workspace.recurringDesc,
      icon: 'repeat',
      tone: 'primary',
      badgeText: recurringCount > 0 ? String(recurringCount) : undefined,
      badgeTone: 'primary',
    },
    {
      route: 'statistics',
      title: t.workspace.statsCard,
      subtitle: t.workspace.statsDesc,
      icon: 'bar-chart',
      tone: 'success',
    },
    {
      route: 'widgets',
      title: t.workspace.widgetsCard,
      subtitle: t.workspace.widgetsDesc,
      icon: 'smartphone',
      tone: 'accent',
    },
    {
      route: 'settings',
      title: t.workspace.settingsCard,
      subtitle: t.workspace.settingsDesc,
      icon: 'settings',
      tone: 'muted',
    },
  ];
}

function buildNotoPlusHubItems(t: AppStrings, trashedNotesCount: number): HubItemConfig[] {
  return [
    {
      route: 'trash',
      title: t.notes.workspaceCards.trashCard,
      subtitle: t.notes.workspaceCards.trashDesc,
      icon: 'trash',
      tone: 'destructive',
      badgeText: trashedNotesCount > 0 ? String(trashedNotesCount) : undefined,
      badgeTone: 'destructive',
    },
    {
      route: 'settings',
      title: t.workspace.settingsCard,
      subtitle: t.workspace.settingsDesc,
      icon: 'settings',
      tone: 'muted',
    },
  ];
}

export const WorkspaceHubScreen: React.FC<WorkspaceHubScreenProps> = ({
  flavor = 'nototasks',
  onNavigate,
}) => {
  const t = useAppStrings();
  const tasks = useTasksStore((s) => s.tasks);
  const globalTags = useTasksStore((s) => s.globalTags);
  const notes = useNotesStore((s) => s.notes);
  const todayStart = useDayAnchorStore((s) => s.todayStartMs);

  const overdueCount = useMemo(() => {
    const referenceNow = Math.max(Date.now(), todayStart);
    return tasks.filter(
      (task) => !task.cancelled && !task.parentId && isTaskOverdue(task, referenceNow),
    ).length;
  }, [tasks, todayStart]);
  const ongoingRecurringCount = useMemo(
    () => partitionRecurringTasks(tasks).ongoing.length,
    [tasks],
  );
  const trashedNotesCount = useMemo(() => notes.filter((n) => n.isTrashed).length, [notes]);

  const items =
    flavor === 'notoplus'
      ? buildNotoPlusHubItems(t, trashedNotesCount)
      : buildNotoTasksHubItems(t, overdueCount, globalTags.length, ongoingRecurringCount);
  const brandTitle = flavor === 'notoplus' ? t.notes.appTitle : t.settings.appTitle;

  return (
    <Screen>
      <AppScrollView contentContainerClassName="pb-16">
        <Stack gap="sm" className="items-center px-6 pt-8 pb-6">
          <AppLogo size="hero" brand={flavor} />
          <Stack gap="none" className="items-center mt-1">
            <AppText variant="title" weight="bold" align="center">
              {brandTitle}
            </AppText>
            <AppText variant="caption" tone="muted" align="center">
              {t.settings.appVersion}
            </AppText>
          </Stack>
        </Stack>

        <Divider inset="md" />

        <Stack className="pt-2">
          {items.map((item, idx) => (
            <React.Fragment key={item.route}>
              {idx > 0 ? <Divider inset="md" /> : null}
              <ListItem
                title={item.title}
                subtitle={item.subtitle}
                leftIcon={item.icon}
                leftIconTone={item.tone}
                rightNode={
                  item.badgeText ? (
                    <Badge label={item.badgeText} tone={item.badgeTone ?? 'default'} size="xs" />
                  ) : undefined
                }
                hasChevron
                onPress={() => onNavigate(item.route)}
              />
            </React.Fragment>
          ))}
        </Stack>
      </AppScrollView>
    </Screen>
  );
};
