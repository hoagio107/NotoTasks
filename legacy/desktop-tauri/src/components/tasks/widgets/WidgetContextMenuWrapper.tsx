import { IconEdit, IconCircleX, IconFolder, IconTag, IconCopy, IconTrash } from '@tabler/icons-react';




import React, { useEffect, useRef, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { invoke } from '@tauri-apps/api/core';
import { emit as tauriEmit } from '@tauri-apps/api/event';
import { useWidgetStore } from '@notoplus/core';
import { useTasksStore } from '@notoplus/tasks';
import type { Task } from '@notoplus/tasks';
import { ACTION_DELAY_MS } from '@/constants/timeout';
import {
  ContextMenu,
  ContextMenuTrigger,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuSub,
  ContextMenuSubTrigger,
  ContextMenuSubContent,
} from "@/components/ui/context-menu";

import { useShallow } from 'zustand/react/shallow';
import { TaskProjectView } from '../TaskProjectPopover';
import { TaskTagsView } from '../TaskTagsPopover';
import { Box } from '@/components/ui/Box';

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";

export interface WidgetContextMenuWrapperProps {
  task: Task;
  children: React.ReactNode;
  widgetId?: string;
}

const POPUP_WIDTH = 280;
const POPUP_HEIGHT = 320;

export function WidgetContextMenuWrapper({ task, children, widgetId }: WidgetContextMenuWrapperProps) {
  const { selectTask, cancelTask, updateTaskMetadata, duplicateTask, deleteTask, projects, allTags } =
    useTasksStore(
      useShallow((s) => ({
        selectTask: s.selectTask,
        cancelTask: s.cancelTask,
        updateTaskMetadata: s.updateTaskMetadata,
        duplicateTask: s.duplicateTask,
        deleteTask: s.deleteTask,
        projects: s.projects,
        allTags: s.globalTags,
      })),
    );

  const [isDeleteDialogOpen, setIsDeleteDialogOpen] = useState(false);

  // Keep latest task ref so the listener always sees fresh data
  const taskRef = useRef(task);
  taskRef.current = task;

  // Widget branch: use persistent useEffect listener (same pattern as WidgetTaskDetailPanel)
  useEffect(() => {
    if (!widgetId) return;

    // isCancelled flag prevents listener leak in React Strict Mode double-invoke
    let isCancelled = false;
    let unlistenAction: (() => void) | null = null;

    const setup = async () => {
      const win = getCurrentWindow();
      const unlisten = await win.listen('widget-popup-context-action', (event) => {
        const payload = event.payload as Record<string, unknown>;
        const t = taskRef.current;

        // Only handle action for the widget & task that was right-clicked
        if (payload.widgetId && payload.widgetId !== widgetId) return;
        if (payload.taskId && payload.taskId !== t.id) return;

        switch (payload.action) {
          case 'edit':
            useTasksStore.getState().selectTask(t.id);
            break;
          case 'wont-do':
            useTasksStore.getState().cancelTask(t.id);
            break;
          case 'move':
            if (payload.projectId) {
              useTasksStore.getState().updateTaskMetadata(t.id, { projectId: payload.projectId as string });
            }
            break;
          case 'tags':
            if (Array.isArray(payload.tags)) {
              useTasksStore.getState().updateTaskMetadata(t.id, { tags: payload.tags as string[] });
            }
            break;
          case 'duplicate':
            useTasksStore.getState().duplicateTask(t.id);
            break;
          case 'delete':
            useTasksStore.getState().deleteTask(t.id);
            break;
        }
      });

      if (isCancelled) {
        // Effect cleaned up before async setup completed — unregister immediately
        unlisten();
      } else {
        unlistenAction = unlisten;
      }
    };

    setup();

    return () => {
      isCancelled = true;
      unlistenAction?.();
      unlistenAction = null;
    };
    
  }, [widgetId]);

  if (widgetId) {
    const handleContextMenu = async (e: React.MouseEvent) => {
      e.preventDefault();
      e.stopPropagation();

      try {
        const win = getCurrentWindow();
        const widgetTheme = (useWidgetStore.getState().widgets[widgetId]?.theme ?? 'system') as 'light' | 'dark' | 'system';

        const scaleFactor = await win.scaleFactor();
        const physicalPos = await win.outerPosition();
        const logicalPos = physicalPos.toLogical(scaleFactor);

        const screenX = logicalPos.x + e.clientX;
        const screenY = logicalPos.y + e.clientY;

        const safeX = Math.max(0, Math.min(screenX, window.screen.width - POPUP_WIDTH));
        const safeY = Math.max(0, Math.min(screenY, window.screen.height - POPUP_HEIGHT));

        const t = taskRef.current;
        const data = {
          mode: 'context-menu',
          theme: widgetTheme,
          taskId: t.id,
          priority: t.priority ?? 'none',
          pinned: t.pinned ?? false,
          cancelled: t.cancelled ?? false,
          projectId: t.projectId ?? 'inbox',
          projects: projects.map((p: { id: string; name: string; icon?: string }) => ({ id: p.id, name: p.name })),
          tags: t.tags ?? [],
          // allTags intentionally omitted — popup loads from its own useTagsStore
        };

        await invoke('spawn_widget_popup', {
          widgetId,
          parent_label: win.label,
          x: safeX,
          y: safeY,
          width: POPUP_WIDTH,
          height: POPUP_HEIGHT,
          data: JSON.stringify(data),
        });

        // Send allTags via global event after popup spawns (avoids URL length limits)
        // Small delay to ensure popup window is ready to listen
        const tagsPayload = allTags.map(tag => ({ id: tag.id, name: tag.name, color: tag.color }));
        setTimeout(() => {
          tauriEmit('widget-context-tags-data', tagsPayload).catch(console.error);
        }, ACTION_DELAY_MS);
      } catch (err) {
        console.error('[TaskContextMenuWrapper] Failed to open context menu popup:', err);
      }
    };

    return (
      <Box onContextMenu={handleContextMenu} className="w-full">
        {children}
      </Box>
    );
  }

  return (
    <>
      <ContextMenu>
        <ContextMenuTrigger className="block w-full h-full relative">
          {children}
        </ContextMenuTrigger>
        <ContextMenuContent className="w-56">
          <ContextMenuItem onSelect={() => {
            setTimeout(() => {
              selectTask(task.id);
            }, ACTION_DELAY_MS);
          }}>
            <IconEdit className="w-4 h-4 mr-2" />
            Edit
          </ContextMenuItem>
          
          <ContextMenuItem onSelect={() => cancelTask(task.id)}>
            <IconCircleX className="w-4 h-4 mr-2" />
            {task.cancelled ? 'Restore' : "Won't Do"}
          </ContextMenuItem>
          
          <ContextMenuSub>
            <ContextMenuSubTrigger>
              <IconFolder className="w-4 h-4 mr-2" /> Move to
            </ContextMenuSubTrigger>
            <ContextMenuSubContent className="w-64 p-0 shadow-lg overflow-hidden">
              <TaskProjectView 
                projectId={task.projectId} 
                onChange={(pid) => {
                  updateTaskMetadata(task.id, { projectId: pid });
                }}
                onClose={() => {
                  // Native Base UI context menus can be closed by simulating Escape or let user click away
                  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
                }}
              />
            </ContextMenuSubContent>
          </ContextMenuSub>

          <ContextMenuSub>
            <ContextMenuSubTrigger>
              <IconTag className="w-4 h-4 mr-2" /> Tags
            </ContextMenuSubTrigger>
            <ContextMenuSubContent className="w-64 p-0 shadow-lg overflow-hidden">
              <TaskTagsView 
                tags={task.tags ?? []} 
                onChange={(tags) => {
                  updateTaskMetadata(task.id, { tags });
                }}
                onClose={() => {
                  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
                }}
              />
            </ContextMenuSubContent>
          </ContextMenuSub>

          <ContextMenuSeparator />

          <ContextMenuItem onSelect={() => duplicateTask(task.id)}>
            <IconCopy className="w-4 h-4 mr-2" />
            Duplicate
          </ContextMenuItem>

          <ContextMenuItem onSelect={(e) => {
            e.preventDefault();
            setIsDeleteDialogOpen(true);
          }}>
            <IconTrash className="w-4 h-4 mr-2" />
            Delete
          </ContextMenuItem>
        </ContextMenuContent>
      </ContextMenu>

      <AlertDialog open={isDeleteDialogOpen} onOpenChange={setIsDeleteDialogOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Are you absolutely sure?</AlertDialogTitle>
            <AlertDialogDescription>
              This action cannot be undone. This will permanently delete the task.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction className="bg-destructive text-destructive-foreground hover:bg-destructive/90 active:scale-[0.98]" onClick={() => deleteTask(task.id)}>Delete</AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  );
}
