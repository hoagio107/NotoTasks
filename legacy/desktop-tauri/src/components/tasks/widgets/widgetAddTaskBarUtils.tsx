import React from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { LogicalSize } from '@tauri-apps/api/dpi';
import { useTasksStore, type Reminder, type RepeatConfig, type Task } from '@notoplus/tasks';
import { ActionArea } from '@/components/ui/ActionArea';
import { Text } from '@/components/ui/Text';
import { cn } from '@/lib/utils';
import type { SubtaskItem } from '../TaskAddSubtasks';

const DROPDOWN_OVERFLOW_HEIGHT = 800;
const RESIZE_WAIT_TIMEOUT_MS = 500;
const WIDGET_WIDTH_CSS_VAR = '--widget-width';
const WIDGET_HEIGHT_CSS_VAR = '--widget-height';

export interface WidgetWindowSizeRefs {
  originalWidthRef: React.MutableRefObject<number | null>;
  originalHeightRef: React.MutableRefObject<number | null>;
  isExpandedRef: React.MutableRefObject<boolean>;
}

function waitForWindowHeightCondition(predicate: () => boolean): Promise<void> {
  return new Promise<void>((resolve) => {
    const start = Date.now();
    const check = () => {
      if (predicate() || Date.now() - start > RESIZE_WAIT_TIMEOUT_MS) {
        resolve();
      } else {
        requestAnimationFrame(check);
      }
    };
    check();
  });
}

export async function expandWidgetBarWindow(refs: WidgetWindowSizeRefs): Promise<void> {
  if (refs.isExpandedRef.current) return;
  const win = getCurrentWindow();
  const sf = await win.scaleFactor();
  const pSize = await win.innerSize();
  const logicalW = pSize.width / sf;
  const logicalH = pSize.height / sf;

  refs.originalWidthRef.current = logicalW;
  refs.originalHeightRef.current = logicalH;
  refs.isExpandedRef.current = true;
  document.documentElement.style.setProperty(WIDGET_WIDTH_CSS_VAR, `${logicalW}px`);
  document.documentElement.style.setProperty(WIDGET_HEIGHT_CSS_VAR, `${logicalH}px`);

  const targetH = logicalH + DROPDOWN_OVERFLOW_HEIGHT;
  await win.setSize(new LogicalSize(logicalW, targetH));
  await waitForWindowHeightCondition(() => window.innerHeight >= targetH - 10);
}

export async function shrinkWidgetBarWindow(refs: WidgetWindowSizeRefs): Promise<void> {
  if (
    !refs.isExpandedRef.current ||
    refs.originalWidthRef.current === null ||
    refs.originalHeightRef.current === null
  ) {
    return;
  }
  refs.isExpandedRef.current = false;

  const targetW = refs.originalWidthRef.current;
  const targetH = refs.originalHeightRef.current;

  document.documentElement.style.removeProperty(WIDGET_WIDTH_CSS_VAR);
  document.documentElement.style.removeProperty(WIDGET_HEIGHT_CSS_VAR);
  await getCurrentWindow().setSize(new LogicalSize(targetW, targetH));
  refs.originalWidthRef.current = null;
  refs.originalHeightRef.current = null;

  await waitForWindowHeightCondition(() => window.innerHeight <= targetH + 10);
}

export function isRadixOverlayElement(target: Element | null): boolean {
  if (!target) return false;
  return Boolean(
    target.closest('[data-radix-popper-content-wrapper]') ||
      target.closest('[role="dialog"]') ||
      target.closest('[role="menu"]') ||
      target.closest('[data-radix-portal]'),
  );
}

export interface WidgetBarTaskDraft {
  title: string;
  scheduledDate?: number;
  dueDate?: number;
  hasTime: boolean;
  priority: 'none' | 'low' | 'medium' | 'high' | 'urgent';
  projectId: string;
  tags: string[];
  reminders: Reminder[];
  repeatConfig?: RepeatConfig;
  duration?: number;
  subtasks: SubtaskItem[];
}

type AddTaskFn = (title: string, metadata?: Partial<Task>) => Promise<string>;

async function persistNestedSubtasks(
  addTask: AddTaskFn,
  nestedList: SubtaskItem[] | undefined,
  parentId: string,
  effectiveProjectId?: string,
): Promise<void> {
  if (!nestedList || nestedList.length === 0) return;
  for (const nested of nestedList) {
    const trimmed = nested.title.trim();
    if (trimmed) {
      await addTask(trimmed, { parentId, projectId: effectiveProjectId });
    }
  }
}

export async function submitWidgetBarDraft(
  addTask: AddTaskFn,
  draft: WidgetBarTaskDraft,
): Promise<void> {
  const effectiveProjectId = draft.projectId === 'inbox' ? undefined : draft.projectId;
  const newTaskId = await addTask(draft.title.trim(), {
    scheduledDate: draft.scheduledDate,
    dueDate: draft.dueDate,
    hasTime: draft.hasTime,
    priority: draft.priority,
    projectId: effectiveProjectId,
    tags: draft.tags,
    reminders: draft.reminders,
    repeatConfig: draft.repeatConfig,
    duration: draft.duration,
    completed: false,
  });

  for (const subtask of draft.subtasks) {
    const trimmed = subtask.title.trim();
    if (!trimmed) continue;
    const subId = await addTask(trimmed, {
      parentId: newTaskId,
      projectId: effectiveProjectId,
    });
    await persistNestedSubtasks(addTask, subtask.subtasks, subId, effectiveProjectId);
  }
}

export const WidgetAddProjectButton = React.forwardRef<
  HTMLButtonElement,
  React.ComponentPropsWithoutRef<'button'> & { projectId: string }
>(({ projectId, ...props }, ref) => {
  const projects = useTasksStore((s) => s.projects);
  const project = projects.find((p) => p.id === projectId);
  const isInbox = !projectId || projectId === 'inbox';
  return (
    <ActionArea
      ref={ref as React.Ref<HTMLButtonElement>}
      title={isInbox ? 'Project' : project?.name}
      className={cn(
        'inline-flex items-center gap-1.5 h-9 rounded-md text-sm font-medium transition-colors border shadow-sm bg-background hover:bg-accent hover:text-accent-foreground',
        isInbox
          ? 'w-9 justify-center border-border/50 text-muted-foreground'
          : 'px-3 border-border text-foreground w-auto',
      )}
      {...props}
    >
      {isInbox ? (
        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            strokeWidth={1.5}
            d="M7 20l4-16m2 16l4-16M6 9h14M4 15h14"
          />
        </svg>
      ) : (
        <>
          <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
            <path d="M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2V7z" />
          </svg>
          <Text as="span" className="truncate max-w-24">
            {project?.name ?? 'Project'}
          </Text>
        </>
      )}
    </ActionArea>
  );
});
WidgetAddProjectButton.displayName = 'WidgetAddProjectButton';
