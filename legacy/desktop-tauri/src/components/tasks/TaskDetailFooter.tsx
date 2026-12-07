import { IconRepeat, IconDots, IconTag, IconCopy, IconCircleX, IconTrash } from '@tabler/icons-react';
import { Text } from '@/components/ui';
import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { TaskProjectButton } from './TaskProjectButton';
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubTrigger,
  DropdownMenuSubContent,
} from '@/components/ui/dropdown-menu';
import { TaskTagsView } from './TaskTagsPopover';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import type { Task, Project, RecurringDeleteScope } from '@notoplus/tasks';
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

interface TaskDetailFooterProps {
  task: Task;
  project?: Project;
  repeatText: string;
  isRecurringSeriesTab?: boolean;
  onOpenProjectModal: () => void;
  onOpenRepeatModal?: () => void;
  onOpenTags?: () => void;
  onDuplicateTask: () => void;
  onToggleWontDo: () => void;
  onDeleteTask: (scope?: RecurringDeleteScope) => void;
  onUpdateTags?: (tags: string[]) => void;
}

export function TaskDetailFooter({
  task,
  project,
  repeatText,
  isRecurringSeriesTab = false,
  onOpenProjectModal,
  onOpenRepeatModal,
  onDuplicateTask,
  onToggleWontDo,
  onDeleteTask,
  onUpdateTags,
}: TaskDetailFooterProps) {
  const [isDeleteDialogOpen, setIsDeleteDialogOpen] = React.useState(false);
  const canSplitDelete = Boolean(task.repeatConfig && !task.completed && !isRecurringSeriesTab);

  return (
    <Flex className="p-4 shrink-0 border-t border-border bg-transparent" align="center" justify="between">
      <TaskProjectButton project={project} onClick={onOpenProjectModal} />

      <Flex align="center" gap="md">
        {task.repeatConfig ? (
          <Tooltip>
            <TooltipTrigger asChild>
              <Box
                as="button"
                onClick={onOpenRepeatModal}
                className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-muted/60 hover:bg-accent text-muted-foreground hover:text-foreground text-xs font-medium cursor-pointer select-none transition-colors active:scale-95"
              >
                <IconRepeat strokeWidth={1.5} className="w-4 h-4" />
                <Text as="span" className="text-xs">
                  {repeatText}
                </Text>
              </Box>
            </TooltipTrigger>
            <TooltipContent side="top">
              <Text as="p" className="text-xs">
                Repeat: {repeatText}
              </Text>
            </TooltipContent>
          </Tooltip>
        ) : (
          onOpenRepeatModal && (
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={onOpenRepeatModal}
                  className="rounded-full w-8 h-8 text-muted-foreground hover:text-foreground active:scale-95"
                >
                  <IconRepeat strokeWidth={1.5} className="w-4 h-4" />
                </Button>
              </TooltipTrigger>
              <TooltipContent side="top">
                <Text as="p" className="text-xs">
                  Set recurring schedule
                </Text>
              </TooltipContent>
            </Tooltip>
          )
        )}

        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              variant="ghost"
              size="icon"
              className="data-[state=open]:bg-accent text-muted-foreground hover:text-foreground active:scale-95"
            >
              <IconDots strokeWidth={1.5} className="w-5 h-5" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-56">
            <DropdownMenuSub>
              <DropdownMenuSubTrigger>
                <IconTag className="w-4 h-4 mr-2" /> Tags
              </DropdownMenuSubTrigger>
              <DropdownMenuSubContent className="w-64 p-0 shadow-lg overflow-hidden">
                <TaskTagsView
                  tags={task.tags ?? []}
                  onChange={(tags) => {
                    onUpdateTags?.(tags);
                  }}
                  onClose={() => {
                    document.dispatchEvent(
                      new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
                    );
                  }}
                />
              </DropdownMenuSubContent>
            </DropdownMenuSub>
            <DropdownMenuItem onClick={onDuplicateTask} className="cursor-pointer">
              <IconCopy className="w-4 h-4 mr-2" />
              <Text as="span">Duplicate</Text>
            </DropdownMenuItem>
            <DropdownMenuItem onClick={onToggleWontDo} className="cursor-pointer">
              <IconCircleX className="w-4 h-4 mr-2" />
              <Text as="span">{task.cancelled ? 'Restore' : "Won't Do"}</Text>
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem
              onClick={() => setIsDeleteDialogOpen(true)}
              className="cursor-pointer text-foreground focus:text-foreground"
            >
              <IconTrash className="w-4 h-4 mr-2" />
              <Text as="span">Delete Task</Text>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </Flex>

      <AlertDialog open={isDeleteDialogOpen} onOpenChange={setIsDeleteDialogOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {canSplitDelete ? 'Delete recurring task?' : 'Are you absolutely sure?'}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {canSplitDelete
                ? `Choose whether to delete only this occurrence of "${task.title}" (future occurrences will continue) or delete the entire recurring series.`
                : `This action cannot be undone. This will permanently delete "${task.title}".`}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            {canSplitDelete ? (
              <>
                <AlertDialogAction
                  className="bg-secondary text-secondary-foreground hover:bg-secondary/80"
                  onClick={() => onDeleteTask('instance')}
                >
                  This occurrence only
                </AlertDialogAction>
                <AlertDialogAction
                  className="bg-destructive text-destructive-foreground hover:bg-destructive/90 active:scale-[0.98]"
                  onClick={() => onDeleteTask('series')}
                >
                  Entire series
                </AlertDialogAction>
              </>
            ) : (
              <AlertDialogAction
                className="bg-destructive text-destructive-foreground hover:bg-destructive/90 active:scale-[0.98]"
                onClick={() => onDeleteTask(isRecurringSeriesTab ? 'series' : undefined)}
              >
                Delete
              </AlertDialogAction>
            )}
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </Flex>
  );
}
