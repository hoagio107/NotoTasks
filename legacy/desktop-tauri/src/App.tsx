import { IconLoader2 } from '@tabler/icons-react';
import React, { Suspense } from 'react';
import { Routes, Route } from 'react-router-dom';
import { DndProvider } from 'react-dnd';
import { HTML5Backend } from 'react-dnd-html5-backend';
import { useShallow } from 'zustand/react/shallow';
import { useNotesStore } from './stores/useNotesStore';
import { useActiveAccount } from './stores/useAuthStore';

// Eager core views
import { AllDocs } from './views/AllDocs';
import { TasksView } from './views/TasksView';
import { UserGuideView } from './views/UserGuideView';
import { DiaryTimelineView } from './components/diary/DiaryTimelineView';
import { NotoEditor } from './components/editor/NotoEditor';

// Layout
import { UnifiedLeftSidebar } from './components/layout/UnifiedLeftSidebar';
import { EditorRightSidebar } from './components/editor-right-sidebar/EditorRightSidebar';
import { AppTopBar } from './components/layout/AppTopBar';
import { TabBar } from './components/layout/TabBar';
import { AppViewPanel } from './components/layout/AppViewPanel';

// Lightweight modals
import { ConfirmModal } from './components/modals/ConfirmModal';
import { CustomStyleModal } from './components/settings/CustomStyleModal';
import { TemplateModal } from './components/modals/TemplateModal';
import { DiaryLockModal } from './components/modals/DiaryLockModal';
import { AuthModal } from './components/modals/AuthModal';
import { FirstRunSetupView } from './components/modals/FirstRunSetupView';

// UI primitives
import { Toaster } from './components/ui/sonner';
import { Flex } from './components/ui/Flex';
import { Box } from './components/ui/Box';
import { Text } from './components/ui/Text';
import { AppImage } from './components/ui/AppImage';
import { SidebarProvider } from './components/ui/sidebar';
import { TooltipProvider } from './components/ui/tooltip';
import { cn } from './lib/utils';

// Hooks
import { useAppInit } from './hooks/useAppInit';
import { useAppNavigation } from './hooks/useAppNavigation';
import { useGlobalShortcuts } from './hooks/useGlobalShortcuts';

import logoUrl from '/logo.svg?url';

// Lazy-loaded heavy views & modals
const LazyKnowledgeGraphView = React.lazy(() =>
  import('./views/KnowledgeGraphView').then((m) => ({ default: m.KnowledgeGraphView })),
);
const LazyDiaryModal = React.lazy(() =>
  import('./components/diary/DiaryModal').then((m) => ({ default: m.DiaryModal })),
);
const LazyBackupsModal = React.lazy(() =>
  import('./components/modals/BackupsModal').then((m) => ({ default: m.BackupsModal })),
);
const LazyCommandPalette = React.lazy(() =>
  import('./components/modals/CommandPalette').then((m) => ({ default: m.CommandPalette })),
);

function ActiveWorkspaceView({ currentView }: { currentView: string }) {
  if (currentView === 'tasks') return <TasksView />;
  if (currentView === 'graph') {
    return (
      <Suspense fallback={null}>
        <LazyKnowledgeGraphView />
      </Suspense>
    );
  }
  if (currentView === 'user-guide') return <UserGuideView />;
  if (currentView === 'diary') return <DiaryTimelineView />;
  return <AllDocs />;
}

function BootLoadingScreen() {
  return (
    <Flex
      className="h-screen w-screen bg-background text-foreground"
      direction="col"
      align="center"
      justify="center"
      gap="md"
    >
      <Flex direction="col" align="center" gap="sm" className="mb-4">
        <AppImage
          src={logoUrl}
          alt="NotoPlus Logo"
          className="w-24 h-24 object-contain drop-shadow-xl"
        />
        <Text weight="bold" size="2xl" className="tracking-tight text-foreground">
          NotoPlus
        </Text>
      </Flex>
      <Flex align="center" gap="sm">
        <IconLoader2 className="w-5 h-5 animate-spin" />
        <Text className="font-medium text-muted-foreground">Loading...</Text>
      </Flex>
    </Flex>
  );
}

export default function App() {
  const {
    index,
    activeTabId,
    activeNoteId,
    noteReloadNonce,
    currentView,
    isLeftSidebarOpen,
    isRightSidebarOpen,
    isSwitchingTheme,
    toggleSidebar,
    toggleRightSidebar,
    isPresentMode,
  } = useNotesStore(
    useShallow((s) => ({
      index: s.index,
      activeTabId: s.activeTabId,
      activeNoteId: s.activeNoteId,
      noteReloadNonce: s.noteReloadNonce,
      currentView: s.currentView,
      isLeftSidebarOpen: s.isLeftSidebarOpen,
      isRightSidebarOpen: s.isRightSidebarOpen,
      isSwitchingTheme: s.isSwitchingTheme,
      toggleSidebar: s.toggleSidebar,
      toggleRightSidebar: s.toggleRightSidebar,
      isPresentMode: s.isPresentMode,
    })),
  );

  useAppInit();

  const activeAccount = useActiveAccount();

  useAppNavigation();
  useGlobalShortcuts();

  if (!activeAccount) {
    return (
      <Flex className="h-screen w-screen bg-background" direction="col">
        <TabBar />
        <FirstRunSetupView />
        <Toaster />
      </Flex>
    );
  }

  if (index === null) {
    return <BootLoadingScreen />;
  }

  return (
    <>
      <AuthModal />

      <TooltipProvider>
        <DndProvider backend={HTML5Backend}>
          <SidebarProvider className="h-screen w-screen overflow-hidden bg-secondary text-primary flex-col">
            <TabBar />
            <Flex className="flex-1 min-h-0 w-full" direction="row">
              {!isPresentMode && isLeftSidebarOpen && <UnifiedLeftSidebar />}

              <Flex className="flex-1 min-w-0 h-full bg-secondary" direction="col">
                {!isPresentMode && <AppTopBar />}
                <Box
                  className={cn(
                    'flex-1 min-h-0 flex flex-col',
                    !isLeftSidebarOpen && !isPresentMode && 'pl-2',
                  )}
                >
                  <Routes>
                    <Route
                      path="*"
                      element={
                        activeNoteId ? (
                          <Flex className="flex-1 h-full relative" direction="row">
                            <AppViewPanel
                              isLeftSidebarOpen={isLeftSidebarOpen}
                              onToggleSidebar={toggleSidebar}
                              showRightEdge={!isPresentMode}
                              isRightSidebarOpen={isRightSidebarOpen}
                              onToggleRightSidebar={toggleRightSidebar}
                            >
                              <NotoEditor
                                key={`${activeTabId}:${activeNoteId}:${noteReloadNonce}`}
                              />
                            </AppViewPanel>
                            {!isPresentMode && isRightSidebarOpen && <EditorRightSidebar />}
                          </Flex>
                        ) : (
                          <AppViewPanel
                            isLeftSidebarOpen={isLeftSidebarOpen}
                            onToggleSidebar={toggleSidebar}
                          >
                            <ActiveWorkspaceView currentView={currentView} />
                          </AppViewPanel>
                        )
                      }
                    />
                  </Routes>
                </Box>
              </Flex>
            </Flex>
            <ConfirmModal />
            <CustomStyleModal />
            <TemplateModal />
            <DiaryLockModal />
            <Suspense fallback={null}>
              <LazyBackupsModal />
              <LazyCommandPalette />
              <LazyDiaryModal />
            </Suspense>
          </SidebarProvider>
        </DndProvider>
      </TooltipProvider>

      <Toaster />

      {isSwitchingTheme && (
        <Flex
          direction="col"
          align="center"
          justify="center"
          className="fixed inset-0 z-50 bg-background/80 backdrop-blur-md transition-all duration-300"
        >
          <IconLoader2 className="w-12 h-12 animate-spin" />
          <Text className="mt-4 text-muted-foreground font-medium animate-pulse">
            Switching theme...
          </Text>
        </Flex>
      )}
    </>
  );
}
