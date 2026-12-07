import { IconStack2, IconCalendarEvent, IconTrash, IconEdit, IconDashboard, IconFilePlus, IconShare, IconCircleCheck, IconBook } from '@tabler/icons-react';




import React from 'react';

import { useDiaryStore } from '@/stores/useDiaryStore';
import { useNotesStore } from '@/stores/useNotesStore';
import { useShallow } from 'zustand/react/shallow';
import { useSidebarModalsStore } from '@/stores/useSidebarModalsStore';
import { useTranslation } from '@/i18n';

import { FolderTree } from '../sidebar/FolderTree';
import { AccountSettingPopover } from '../sidebar/AccountSettingPopover';
import { TagList } from '../sidebar/TagList';

import {
  SidebarHeader,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuItem,
  SidebarMenuButton,
  SidebarFooter,
} from '../ui/sidebar';

import { WorkspaceHeader } from '../sidebar/WorkspaceHeader';


export function AppSidebarContent() {
  const {
    createNote, openNote, index, filterByTag,
    currentView, filterMode, goHome, setCurrentView, goTemplates, goTrash,
  } = useNotesStore(
    useShallow(s => ({
      createNote: s.createNote,
      openNote: s.openNote,
      index: s.index,
      filterByTag: s.filterByTag,
      currentView: s.currentView,
      filterMode: s.filterMode,
      goHome: s.goHome,
      setCurrentView: s.setCurrentView,
      goTemplates: s.goTemplates,
      goTrash: s.goTrash,
    }))
  );
  const openTemplateModal = useSidebarModalsStore((s) => s.openTemplateModal);
  const { isUnlocked, setPendingAction, openModal } = useDiaryStore(
    useShallow((s) => ({
      isUnlocked: s.isUnlocked,
      setPendingAction: s.setPendingAction,
      openModal: s.openModal,
    })),
  );
  const { t } = useTranslation();

  const handleSidebarClick = (e: React.MouseEvent) => {
    if (!(e.target as Element).closest('button, a, input, [role="button"]')) {
      const state = useNotesStore.getState();
      if (state.filterMode === 'tag') {
        filterByTag(null);
      }
    }
  };

  const handleCreateNew = async () => {
    let defaultNotebook = 'default';
    if (index?.notebooks && index.notebooks.length > 0) {
      defaultNotebook = index.notebooks[0].id;
    }
    const noteId = await createNote(defaultNotebook, t.sidebar.untitledNote);
    await openNote(noteId);
  };


  const handleDiaryClick = () => {
    if (isUnlocked) {
      setCurrentView('diary');
    } else {
      setPendingAction('open');
    }
  };

  const navItems = [
    { key: 'allDocs', title: t.sidebar.allDocs, icon: IconStack2, onClick: () => goHome(), selected: currentView === 'all-docs' && filterMode === 'all' },
    { key: 'tasks', title: t.sidebar.tasks, icon: IconCircleCheck, onClick: () => setCurrentView('tasks'), selected: currentView === 'tasks' },
    { key: 'graph', title: t.sidebar.knowledgeGraph, icon: IconShare, onClick: () => setCurrentView('graph'), selected: currentView === 'graph' },
    { key: 'diary', title: t.sidebar.diary, icon: IconCalendarEvent, onClick: handleDiaryClick, selected: currentView === 'diary' },
  ];

  const secondaryItems = [
    { key: 'templates', title: t.sidebar.templates, icon: IconDashboard, onClick: () => goTemplates(), selected: currentView === 'all-docs' && filterMode === 'templates' },
    { key: 'trash', title: t.sidebar.trash, icon: IconTrash, onClick: () => goTrash(), selected: currentView === 'all-docs' && filterMode === 'trash' },
    { key: 'userGuide', title: t.sidebar.userGuide, icon: IconBook, onClick: () => setCurrentView('user-guide'), selected: currentView === 'user-guide' },
  ];

  return (
    <>
      <SidebarHeader>
        <WorkspaceHeader />
      </SidebarHeader>

      <SidebarContent onClick={handleSidebarClick}>
        {/* Actions */}
        <SidebarGroup>
          <SidebarGroupContent>
            <SidebarMenu>
              <SidebarMenuItem>
                <SidebarMenuButton onClick={handleCreateNew}>
                  <IconEdit />
                  <span>{t.sidebar.newDocument}</span>
                </SidebarMenuButton>
              </SidebarMenuItem>
              <SidebarMenuItem>
                <SidebarMenuButton onClick={openTemplateModal}>
                  <IconFilePlus />
                  <span>{t.sidebar.newFromTemplate}</span>
                </SidebarMenuButton>
              </SidebarMenuItem>
              <SidebarMenuItem>
                <SidebarMenuButton onClick={() => {
                  if (isUnlocked) {
                    openModal();
                  } else {
                    setPendingAction('new');
                  }
                }}>
                  <IconCalendarEvent />
                  <span>{t.sidebar.newDiary}</span>
                </SidebarMenuButton>
              </SidebarMenuItem>
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>

        {/* Overview */}
        <SidebarGroup>
          <SidebarGroupContent>
            <SidebarMenu>
              {navItems.map((item) => (
                <SidebarMenuItem key={item.key}>
                  <SidebarMenuButton isActive={item.selected} onClick={item.onClick}>
                    <item.icon />
                    <span>{item.title}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>

        {/* Folders */}
        <FolderTree />

        {/* Tags */}
        <TagList />

        <SidebarGroup className="mt-auto">
          <SidebarGroupContent>
            <SidebarMenu>
              {secondaryItems.map((item) => (
                <SidebarMenuItem key={item.key}>
                  <SidebarMenuButton isActive={item.selected} onClick={item.onClick}>
                    <item.icon />
                    <span>{item.title}</span>
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>

      <SidebarFooter>
        <AccountSettingPopover />
      </SidebarFooter>
    </>
  );
}
