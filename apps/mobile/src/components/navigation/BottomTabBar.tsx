import React from 'react';
import type { MobileAppFlavor } from '@/api/appFlavor';
import { AppIcon, Box, Dot, PressableRow, Row, type AppIconName } from '@/components/ui';
import { useAppStrings } from '@/i18n';

export type TabName =
  | 'calendar'
  | 'projects'
  | 'inbox'
  | 'notes'
  | 'graph'
  | 'diary'
  | 'workspace';

export type WorkspaceRoute =
  | 'hub'
  | 'overdue'
  | 'tags'
  | 'recurring'
  | 'statistics'
  | 'widgets'
  | 'diary'
  | 'graph'
  | 'trash'
  | 'settings';

interface TabConfig {
  id: TabName;
  label: string;
  icon: AppIconName;
}

export interface BottomTabBarProps {
  flavor?: MobileAppFlavor;
  activeTab: TabName;
  hasOverdueAlert?: boolean;
  onTabPress: (tab: TabName) => void;
}

export const BottomTabBar: React.FC<BottomTabBarProps> = ({
  flavor = 'nototasks',
  activeTab,
  hasOverdueAlert = false,
  onTabPress,
}) => {
  const t = useAppStrings();
  const tabItems: TabConfig[] =
    flavor === 'notoplus'
      ? [
          { id: 'notes', label: t.tabs.notes, icon: 'book-open' },
          { id: 'graph', label: t.notes.graph.title, icon: 'git-branch' },
          { id: 'diary', label: t.notes.diary.title, icon: 'smile' },
          { id: 'workspace', label: t.tabs.workspace, icon: 'layout-grid' },
        ]
      : [
          { id: 'calendar', label: t.tabs.timeline, icon: 'calendar-days' },
          { id: 'projects', label: t.tabs.projects, icon: 'folder' },
          { id: 'inbox', label: t.tabs.inbox, icon: 'inbox' },
          { id: 'workspace', label: t.tabs.workspace, icon: 'layout-grid' },
        ];

  return (
    <Box className="bg-card py-1.5 px-2">
      <Row justify="around">
        {tabItems.map((tab) => {
          const isActive = activeTab === tab.id;
          const showAlertDot = flavor === 'nototasks' && tab.id === 'workspace' && hasOverdueAlert && !isActive;
          return (
            <PressableRow
              key={tab.id}
              onPress={() => onTabPress(tab.id)}
              accessibilityLabel={tab.label}
              className="flex-1 items-center justify-center py-2"
            >
              <Row gap="xs">
                <AppIcon name={tab.icon} size="lg" tone={isActive ? 'primary' : 'muted'} />
                {showAlertDot ? <Dot tone="destructive" size="xs" /> : null}
              </Row>
            </PressableRow>
          );
        })}
      </Row>
    </Box>
  );
};
