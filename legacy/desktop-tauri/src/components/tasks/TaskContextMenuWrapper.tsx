import { IconEdit, IconCircleX, IconFolder, IconTag, IconCopy, IconTrash } from '@tabler/icons-react';
import React, { useState } from 'react';
import { useShallow } from 'zustand/react/shallow';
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
} from '@/components/ui/context-menu';

import { TaskProjectView } from './TaskProjectPopover';
import { TaskTagsView } from './TaskTagsPopover';

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog';

export interface TaskContextMenuWrapperProps {
  task: Task;
  isWidget?: boolean;
  widgetId?: string;
  children: React.ReactNode;
}

export function TaskContextMenuWrapper({ task, children }: TaskContextMenuWrapperProps) {
  const {
    activeTasksTab,
    selectTask,
    cancelTask,
    updateTaskMetadata,
    duplicateTask,
    deleteTask,
  } = useTasksStore(
    useShallow((s) => ({
      activeTasksTab: s.activeTasksTab,
      selectTask: s.selectTask,
      cancelTask: s.cancelTask,
      updateTaskMetadata: s.updateTaskMetadata,
      duplicateTask: s.duplicateTask,
      deleteTask: s.deleteTask,
    })),
  );

  const [isDeleteDialogOpen, setIsDeleteDialogOpen] = useState(false);
  const canSplitDelete = Boolean(
    (task.repeatConfig || task.isVirtualOccurrence) &&
      !task.completed &&
      activeTasksTab !== 'recurring',
  );

  return (
    <>
      <ContextMenu>
        <ContextMenuTrigger className="block w-full relative">
          {children}
        </ContextMenuTrigger>
        <ContextMenuContent className="w-56">
          <ContextMenuItem
            onSelect={() => {
              setTimeout(() => {
                selectTask(task.virtualSourceTaskId ?? task.id);
              }, ACTION_DELAY_MS);
            }}
          >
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
                  document.dispatchEvent(
                    new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
                  );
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
                  document.dispatchEvent(
                    new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
                  );
                }}
              />
            </ContextMenuSubContent>
          </ContextMenuSub>

          <ContextMenuSeparator />

          <ContextMenuItem onSelect={() => duplicateTask(task.id)}>
            <IconCopy className="w-4 h-4 mr-2" />
            Duplicate
          </ContextMenuItem>

          <ContextMenuItem
            onSelect={(e) => {
              e.preventDefault();
              setIsDeleteDialogOpen(true);
            }}
          >
            <IconTrash className="w-4 h-4 mr-2" />
            Delete
          </ContextMenuItem>
        </ContextMenuContent>
      </ContextMenu>

      <AlertDialog open={isDeleteDialogOpen} onOpenChange={setIsDeleteDialogOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {canSplitDelete ? 'Delete recurring task?' : 'Are you absolutely sure?'}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {canSplitDelete
                ? `Choose whether to delete only this occurrence of "${task.title}" (future occurrences will continue) or delete the entire recurring series.`
                : 'This action cannot be undone. This will permanently delete the task.'}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            {canSplitDelete ? (
              <>
                <AlertDialogAction
                  className="bg-secondary text-secondary-foreground hover:bg-secondary/80"
                  onClick={() => deleteTask(task.id, 'instance')}
                >
                  This occurrence only
                </AlertDialogAction>
                <AlertDialogAction
                  className="bg-destructive text-destructive-foreground hover:bg-destructive/90 active:scale-[0.98]"
                  onClick={() => deleteTask(task.id, 'series')}
                >
                  Entire series
                </AlertDialogAction>
              </>
            ) : (
              <AlertDialogAction
                className="bg-destructive text-destructive-foreground hover:bg-destructive/90 active:scale-[0.98]"
                onClick={() =>
                  deleteTask(task.id, activeTasksTab === 'recurring' ? 'series' : undefined)
                }
              >
                Delete
              </AlertDialogAction>
            )}
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  );
}
