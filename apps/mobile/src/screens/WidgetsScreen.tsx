import React, { useMemo, useState } from 'react';
import {
  DEFAULT_WIDGET_CONFIG,
  useWidgetStore,
  type WidgetViewMode,
} from '@notoplus/core';
import { useTasksStore } from '@notoplus/tasks';
import {
  AppButton,
  AppScrollView,
  AppSwitch,
  AppText,
  Chip,
  Divider,
  ListItem,
  Row,
  Screen,
  SegmentedControl,
  Stack,
  Surface,
} from '@/components/ui';
import {
  ANDROID_MAIN_WIDGET_ID,
  requestNativeWidgetPin,
  syncTasksToNativeWidget,
} from '@/api/widgetBridge';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { WidgetPinCards } from '@/components/settings/WidgetPinCards';
import { useAppStrings } from '@/i18n';

export interface WidgetsScreenProps {
  onBack?: () => void;
}

export const WidgetsScreen: React.FC<WidgetsScreenProps> = ({ onBack }) => {
  const t = useAppStrings();
  const projects = useTasksStore((s) => s.projects);
  const savedConfig = useWidgetStore((s) => s.widgets[ANDROID_MAIN_WIDGET_ID]);
  const updateWidgetConfig = useWidgetStore((s) => s.updateWidgetConfig);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  const config = savedConfig ?? DEFAULT_WIDGET_CONFIG;
  const activeProjects = useMemo(
    () => projects.filter((p) => p.status !== 'archived'),
    [projects],
  );
  const selectedProjectId = config.viewProjectId ?? activeProjects[0]?.id;
  const viewModeOptions: ReadonlyArray<{ id: WidgetViewMode; label: string }> = useMemo(
    () => [
      { id: 'timeline', label: t.widgets.modeToday },
      { id: 'overdue', label: t.widgets.modeOverdue },
      { id: 'unplanned', label: t.widgets.modeUnplanned },
      { id: 'project', label: t.widgets.modeProject },
    ],
    [t.widgets.modeOverdue, t.widgets.modeProject, t.widgets.modeToday, t.widgets.modeUnplanned],
  );

  const handlePin = (kind: 'list' | 'quick_add') => {
    const result = requestNativeWidgetPin(kind);
    setStatusMessage(result === 'pinned' ? t.widgets.pinSuccessHint : t.widgets.pinRebuildHint);
  };

  const handleSyncNow = () => {
    syncTasksToNativeWidget();
    setStatusMessage(t.widgets.syncSuccessHint);
  };

  return (
    <Screen>
      <WorkspaceSubHeader title={t.widgets.title} subtitle={t.widgets.subtitle} onBack={onBack} />

      <AppScrollView className="px-4 pt-3" contentContainerClassName="pb-20">
        <Stack gap="md">
          {statusMessage ? (
            <Surface variant="primarySoft" radius="lg" padding="sm">
              <AppText variant="caption" tone="primary">{statusMessage}</AppText>
            </Surface>
          ) : null}

          <WidgetPinCards onPin={handlePin} />

          <Divider />

          <Stack className="py-3 gap-3">
            <AppText variant="subheading" weight="semibold">{t.widgets.configSection}</AppText>

            <Stack gap="xs">
              <AppText variant="label" tone="muted">{t.widgets.viewModeLabel}</AppText>
              <Row isWrap gap="xs">
                {viewModeOptions.map((opt) => (
                  <Chip
                    key={opt.id}
                    label={opt.label}
                    isSelected={config.viewMode === opt.id}
                    onPress={() => updateWidgetConfig(ANDROID_MAIN_WIDGET_ID, { viewMode: opt.id })}
                  />
                ))}
              </Row>
            </Stack>

            {config.viewMode === 'project' && activeProjects.length > 0 ? (
              <Stack gap="xs">
                <AppText variant="label" tone="muted">{t.widgets.projectSelectLabel}</AppText>
                <Row isWrap gap="xs">
                  {activeProjects.map((proj) => (
                    <Chip
                      key={proj.id}
                      label={proj.name}
                      isSelected={selectedProjectId === proj.id}
                      onPress={() =>
                        updateWidgetConfig(ANDROID_MAIN_WIDGET_ID, { viewProjectId: proj.id })
                      }
                    />
                  ))}
                </Row>
              </Stack>
            ) : null}

            <Stack gap="xs">
              <AppText variant="label" tone="muted">{t.widgets.themeLabel}</AppText>
              <SegmentedControl
                value={config.theme === 'light' ? 'light' : 'dark'}
                onChange={(theme) => updateWidgetConfig(ANDROID_MAIN_WIDGET_ID, { theme })}
                options={[
                  { id: 'dark', label: t.widgets.themeDark, icon: 'moon' },
                  { id: 'light', label: t.widgets.themeLight, icon: 'sun' },
                ]}
              />
            </Stack>

            <Divider />

            <ListItem
              title={t.widgets.hideCompletedLabel}
              className="px-0"
              rightNode={
                <AppSwitch
                  value={config.hideCompleted}
                  onValueChange={(hideCompleted) => updateWidgetConfig(ANDROID_MAIN_WIDGET_ID, { hideCompleted })}
                />
              }
            />

            <AppButton
              label={t.widgets.syncNowButton}
              variant="outline"
              size="sm"
              icon="refresh-cw"
              onPress={handleSyncNow}
            />
          </Stack>
        </Stack>
      </AppScrollView>
    </Screen>
  );
};
