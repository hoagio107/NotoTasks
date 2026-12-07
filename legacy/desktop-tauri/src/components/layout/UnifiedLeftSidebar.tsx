import { IconFolder, IconFileText } from '@tabler/icons-react';
import React, { useState } from 'react';
import { Flex } from '@/components/ui/Flex';
import { ActionArea } from '@/components/ui/ActionArea';
import { Sidebar } from '@/components/ui/sidebar';
import { AppSidebarContent } from './AppSidebar';
import { EditorInfoSidebarContent } from '@/components/editor-sidebar/EditorSidebar';
import { useNotesStore } from '@/stores/useNotesStore';

export function UnifiedLeftSidebar() {
  const isEditorActive = useNotesStore((s) => Boolean(s.activeNoteId));
  const [mode, setMode] = useState<'tree' | 'info'>(() => (isEditorActive ? 'info' : 'tree'));

  const handleSidebarClick = React.useCallback((e: React.MouseEvent) => {
    const target = e.target as HTMLElement;
    if (!target.closest('button, a, [role="button"], input')) {
      const state = useNotesStore.getState();
      if (state.filterMode === 'tag' && state.selectedTag !== null) {
        state.filterByTag(null);
      }
    }
  }, []);

  React.useEffect(() => {
    if (isEditorActive) {
      setMode('info');
    }
  }, [isEditorActive]);

  const shouldShowTree = !isEditorActive || mode === 'tree';
  const shouldShowInfo = isEditorActive && mode === 'info';

  return (
    <Sidebar collapsible="none" className="border-r-0 relative" onClick={handleSidebarClick}>
      <Flex direction="col" className={shouldShowTree ? 'flex-1 h-full min-h-0 w-full' : 'hidden'}>
        <AppSidebarContent />
      </Flex>
      <Flex direction="col" className={shouldShowInfo ? 'flex-1 h-full min-h-0 w-full' : 'hidden'}>
        {isEditorActive ? <EditorInfoSidebarContent /> : null}
      </Flex>

      {isEditorActive && (
        <Flex
          className="absolute bottom-6 left-1/2 -translate-x-1/2 bg-muted/80 backdrop-blur-md border border-border shadow-lg rounded-full p-1 gap-1 z-50"
          align="center"
        >
          <ActionArea
            title="Folders & Workspace"
            onClick={() => setMode('tree')}
            className={`p-2 rounded-full transition-colors ${
              mode === 'tree'
                ? 'bg-primary text-primary-foreground shadow-sm'
                : 'text-muted-foreground hover:text-foreground hover:bg-background/80'
            }`}
          >
            <IconFolder className="w-4 h-4" />
          </ActionArea>
          <ActionArea
            title="Document Info"
            onClick={() => setMode('info')}
            className={`p-2 rounded-full transition-colors ${
              mode === 'info'
                ? 'bg-primary text-primary-foreground shadow-sm'
                : 'text-muted-foreground hover:text-foreground hover:bg-background/80'
            }`}
          >
            <IconFileText className="w-4 h-4" />
          </ActionArea>
        </Flex>
      )}
    </Sidebar>
  );
}

