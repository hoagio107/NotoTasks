import React, { useEffect, useMemo, useState } from 'react';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import { useNotesStore } from '@notoplus/notes';
import { isTaskOverdue, startOfDay, useTasksStore } from '@notoplus/tasks';
import { getMobileAppFlavor } from '@/api/appFlavor';
import { mobileLocaleStorageAdapter } from '@/api/mobileStorageAdapter';
import { useTaskAlarmsSync } from '@/api/useTaskAlarmsSync';
import { useTasksWidgetSync } from '@/api/useTasksWidgetSync';
import { subscribeWidgetDeepLinks } from '@/api/widgetBridge';
import {
  BottomTabBar,
  type TabName,
  type WorkspaceRoute,
} from '@/components/navigation/BottomTabBar';
import { MobileAlarmRingingModal } from '@/components/tasks/MobileAlarmRingingModal';
import { MobileTaskEditModal } from '@/components/tasks/MobileTaskEditModal';
import { MobileVoiceAddModal } from '@/components/tasks/MobileVoiceAddModal';
import { AppStatusBar, AppText, BottomSafeArea, Box, Surface } from '@/components/ui';
import { useAppLifecycle, useDayAnchorStore } from '@/hooks/useAppLifecycle';
import { useForegroundAlarmMonitor } from '@/hooks/useForegroundAlarmMonitor';
import { useVaultLifecycle } from '@/hooks/useVaultLifecycle';
import { useVoiceCaptureStore } from '@/hooks/useVoiceTaskCapture';
import { useMobileLocaleStore } from '@/i18n';
import { CalendarScreen } from '@/screens/CalendarScreen';
import { DiaryScreen } from '@/screens/DiaryScreen';
import { InboxScreen } from '@/screens/InboxScreen';
import { KnowledgeGraphScreen } from '@/screens/KnowledgeGraphScreen';
import { NotesScreen } from '@/screens/NotesScreen';
import { NotesTrashScreen } from '@/screens/NotesTrashScreen';
import { OverdueScreen } from '@/screens/OverdueScreen';
import { ProjectsScreen } from '@/screens/ProjectsScreen';
import { RecurringTasksScreen } from '@/screens/RecurringTasksScreen';
import { SettingsScreen } from '@/screens/SettingsScreen';
import { StatisticsScreen } from '@/screens/StatisticsScreen';
import { TagsScreen } from '@/screens/TagsScreen';
import { WidgetsScreen } from '@/screens/WidgetsScreen';
import { WorkspaceHubScreen } from '@/screens/WorkspaceHubScreen';
import '@/api/alarmManager';
import './global.css';

const TasksWorkspaceRouter: React.FC<{
  route: WorkspaceRoute;
  onNavigate: (next: WorkspaceRoute) => void;
}> = ({ route, onNavigate }) => {
  const goHub = () => onNavigate('hub');
  switch (route) {
    case 'overdue':
      return <OverdueScreen onBack={goHub} />;
    case 'tags':
      return <TagsScreen onBack={goHub} />;
    case 'recurring':
      return <RecurringTasksScreen onBack={goHub} />;
    case 'statistics':
      return <StatisticsScreen onBack={goHub} />;
    case 'widgets':
      return <WidgetsScreen onBack={goHub} />;
    case 'settings':
      return <SettingsScreen flavor="nototasks" onBack={goHub} />;
    case 'hub':
    default:
      return <WorkspaceHubScreen flavor="nototasks" onNavigate={onNavigate} />;
  }
};

const PlusWorkspaceRouter: React.FC<{
  route: WorkspaceRoute;
  onNavigate: (next: WorkspaceRoute) => void;
}> = ({ route, onNavigate }) => {
  const goHub = () => onNavigate('hub');
  if (route === 'trash') return <NotesTrashScreen onBack={goHub} />;
  if (route === 'settings') return <SettingsScreen flavor="notoplus" onBack={goHub} />;
  return <WorkspaceHubScreen flavor="notoplus" onNavigate={onNavigate} />;
};

const NotoPlusAppShell: React.FC = () => {
  const openNote = useNotesStore((s) => s.openNote);
  const vaultError = useNotesStore((s) => s.vaultError);
  const initLocale = useMobileLocaleStore((s) => s.initLocale);
  const [activeTab, setActiveTab] = useState<TabName>('notes');
  const [workspaceRoute, setWorkspaceRoute] = useState<WorkspaceRoute>('hub');

  useEffect(() => {
    void initLocale(mobileLocaleStorageAdapter);
  }, [initLocale]);
  useVaultLifecycle();

  return (
    <SafeAreaProvider>
      <Box isFlex className="bg-background">
        <AppStatusBar />
        {vaultError ? (
          <Surface variant="destructiveSoft" radius="none" className="border-x-0 px-4 py-2">
            <AppText variant="caption" tone="destructive">{vaultError}</AppText>
          </Surface>
        ) : null}
        <Box isFlex>
          {activeTab === 'notes' ? (
            <NotesScreen
              onOpenDiary={() => setActiveTab('diary')}
              onOpenGraph={() => setActiveTab('graph')}
              onOpenTrash={() => { setActiveTab('workspace'); setWorkspaceRoute('trash'); }}
            />
          ) : null}
          {activeTab === 'graph' ? (
            <KnowledgeGraphScreen
              onOpenNote={(noteId) => { setActiveTab('notes'); void openNote(noteId); }}
            />
          ) : null}
          {activeTab === 'diary' ? <DiaryScreen /> : null}
          {activeTab === 'workspace' ? (
            <PlusWorkspaceRouter route={workspaceRoute} onNavigate={setWorkspaceRoute} />
          ) : null}
        </Box>
        <BottomSafeArea tone="card">
          <BottomTabBar
            flavor="notoplus"
            activeTab={activeTab}
            onTabPress={(tab) => { setActiveTab(tab); if (tab === 'workspace') setWorkspaceRoute('hub'); }}
          />
        </BottomSafeArea>
      </Box>
    </SafeAreaProvider>
  );
};

const NotoTasksAppShell: React.FC = () => {
  const tasks = useTasksStore((s) => s.tasks);
  const addTask = useTasksStore((s) => s.addTask);
  const todayStart = useDayAnchorStore((s) => s.todayStartMs);
  const openVoiceCapture = useVoiceCaptureStore((s) => s.openVoiceCapture);
  const [activeTab, setActiveTab] = useState<TabName>('calendar');
  const [workspaceRoute, setWorkspaceRoute] = useState<WorkspaceRoute>('hub');
  const [deepLinkTaskId, setDeepLinkTaskId] = useState<string | null>(null);
  const [deepLinkDueDateMs, setDeepLinkDueDateMs] = useState<number | undefined>(undefined);
  const [deepLinkProjectId, setDeepLinkProjectId] = useState<string | undefined>(undefined);
  const [isDeepLinkUnplanned, setIsDeepLinkUnplanned] = useState(false);
  const [isDeepLinkModalOpen, setIsDeepLinkModalOpen] = useState(false);

  const { initError } = useAppLifecycle();
  useTaskAlarmsSync();
  useTasksWidgetSync();
  const alarmMonitor = useForegroundAlarmMonitor();

  const hasOverdueAlert = useMemo(() => {
    const referenceNow = Math.max(Date.now(), todayStart);
    return tasks.some((t) => !t.cancelled && !t.parentId && isTaskOverdue(t, referenceNow));
  }, [tasks, todayStart]);

  useEffect(() => {
    return subscribeWidgetDeepLinks((cmd) => {
      if (cmd.type === 'add-task') {
        setDeepLinkTaskId(null);
        setDeepLinkDueDateMs(cmd.dueDateMs);
        setDeepLinkProjectId(cmd.projectId);
        setIsDeepLinkUnplanned(Boolean(cmd.unplanned));
        setIsDeepLinkModalOpen(true);
      } else if (cmd.type === 'voice-add') {
        openVoiceCapture(cmd.initialText);
      } else if (cmd.type === 'open-task') {
        setDeepLinkTaskId(cmd.taskId);
        setDeepLinkDueDateMs(undefined);
        setDeepLinkProjectId(undefined);
        setIsDeepLinkUnplanned(false);
        setIsDeepLinkModalOpen(true);
      } else if (cmd.type === 'workspace-route') {
        setActiveTab('workspace');
        setWorkspaceRoute(cmd.route);
      } else {
        setActiveTab(cmd.tab);
      }
    });
  }, [openVoiceCapture]);

  const resolvedDeepLinkDueDate =
    deepLinkTaskId || isDeepLinkUnplanned ? undefined : (deepLinkDueDateMs ?? startOfDay(todayStart));

  return (
    <SafeAreaProvider>
      <Box isFlex className="bg-background">
        <AppStatusBar />
        {initError ? (
          <Surface variant="destructiveSoft" radius="none" className="border-x-0 px-4 py-2">
            <AppText variant="caption" tone="destructive">{initError}</AppText>
          </Surface>
        ) : null}
        <Box isFlex>
          {activeTab === 'calendar' ? <CalendarScreen /> : null}
          {activeTab === 'projects' ? <ProjectsScreen /> : null}
          {activeTab === 'inbox' ? <InboxScreen /> : null}
          {activeTab === 'workspace' ? (
            <TasksWorkspaceRouter route={workspaceRoute} onNavigate={setWorkspaceRoute} />
          ) : null}
        </Box>
        <BottomSafeArea tone="card">
          <BottomTabBar
            flavor="nototasks"
            activeTab={activeTab}
            hasOverdueAlert={hasOverdueAlert}
            onTabPress={(tab) => { setActiveTab(tab); if (tab === 'workspace') setWorkspaceRoute('hub'); }}
          />
        </BottomSafeArea>
        <MobileTaskEditModal
          isVisible={isDeepLinkModalOpen}
          taskId={deepLinkTaskId}
          initialDueDate={resolvedDeepLinkDueDate}
          defaultProjectId={deepLinkTaskId ? undefined : deepLinkProjectId}
          onClose={() => {
            setIsDeepLinkModalOpen(false);
            setDeepLinkTaskId(null);
            setDeepLinkDueDateMs(undefined);
            setDeepLinkProjectId(undefined);
            setIsDeepLinkUnplanned(false);
          }}
          onSave={(title, opts) => addTask(title, opts)}
        />
        <MobileVoiceAddModal
          onOpenTaskEditor={(taskId) => { setDeepLinkTaskId(taskId); setIsDeepLinkModalOpen(true); }}
        />
        <MobileAlarmRingingModal
          alarm={alarmMonitor.ringingAlarm}
          onSnooze={() => void alarmMonitor.snoozeAlarm()}
          onDismiss={() => void alarmMonitor.dismissAlarm()}
        />
      </Box>
    </SafeAreaProvider>
  );
};

export default function App() {
  return getMobileAppFlavor() === 'notoplus' ? <NotoPlusAppShell /> : <NotoTasksAppShell />;
}
