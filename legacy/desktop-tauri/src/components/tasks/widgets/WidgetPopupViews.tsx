import {
  IconFlag,
  IconFolder,
  IconTag,
  IconBell,
  IconRepeat,
  IconX,
  IconEdit,
  IconCopy,
  IconTrash,
  IconCircleX,
} from '@tabler/icons-react';
import React, { useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { generateId } from '@notoplus/core';
import { computeReminderTimestamp, type Reminder } from '@notoplus/tasks';
import { cn } from '@/lib/utils';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';

export interface PopupProject {
  id: string;
  name: string;
}

export interface PopupTag {
  id: string;
  name: string;
  color: string;
}

export interface PopupData {
  theme: 'light' | 'dark' | 'system';
  mode: string;
  taskId?: string;
  cancelled?: boolean;
  priority: 'none' | 'low' | 'medium' | 'high' | 'urgent';
  projectId: string;
  projects: PopupProject[];
  tags: string[];
  allTags?: PopupTag[];
  scheduledDate?: number;
  dueDate?: number;
  hasTime?: boolean;
  duration?: number;
  reminders?: Reminder[];
  repeatConfig?: unknown;
  initialView?: string;
}

const SECTION_LABEL_CLASS = 'text-muted-foreground uppercase tracking-wider mb-2 font-semibold block';
const MENU_ITEM_BTN_CLASS = 'justify-start h-8 px-2 font-normal';
const ICON_MR_CLASS = 'w-4 h-4 mr-2';
export const CONTEXT_ACTION_EVENT = 'widget-popup-context-action';

const PRIORITIES = [
  { value: 'none', label: 'None', flagClass: 'text-muted-foreground fill-transparent' },
  { value: 'low', label: 'Low', flagClass: 'text-green-500 fill-green-500' },
  { value: 'medium', label: 'Medium', flagClass: 'text-yellow-500 fill-yellow-500' },
  { value: 'high', label: 'High', flagClass: 'text-destructive fill-destructive' },
  { value: 'urgent', label: 'Urgent', flagClass: 'text-purple-500 fill-purple-500' },
] as const;

function fmtDuration(m: number): string {
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  const rem = m % 60;
  return rem > 0 ? `${h}h ${rem}m` : `${h}h`;
}

export function PriorityView({ data, onSelect }: { data: PopupData; onSelect: (v: string) => void }) {
  return (
    <Box className="px-3 pt-3 pb-2">
      <Text size="xs" className={SECTION_LABEL_CLASS}>Priority</Text>
      <Flex gap="xs" justify="between">
        {PRIORITIES.map((p) => (
          <Button
            key={p.value}
            type="button"
            variant="ghost"
            title={p.label}
            onClick={() => onSelect(p.value)}
            className={cn(
              'flex flex-col items-center gap-1 flex-1 py-1.5 rounded-lg transition-colors hover:bg-accent hover:text-accent-foreground h-auto',
              data.priority === p.value && 'bg-accent text-accent-foreground',
            )}
          >
            <IconFlag className={cn('w-4 h-4', p.flagClass, p.value === 'none' && 'opacity-40')} />
            <Text as="span" size="xs" className="text-muted-foreground leading-none">{p.label}</Text>
          </Button>
        ))}
      </Flex>
    </Box>
  );
}

export function DurationView({ data, onDone }: { data: PopupData; onDone: (min: number | undefined) => void }) {
  const presets = [15, 30, 45, 60, 90, 120, 180];
  return (
    <Box className="px-3 py-3">
      <Text size="xs" className="text-muted-foreground uppercase tracking-wider mb-3 font-semibold block">Duration</Text>
      <Flex className="flex-wrap gap-2">
        {data.duration && (
          <Button
            variant="ghost"
            className="text-xs h-7 px-3 rounded-full text-destructive hover:bg-destructive/10 hover:text-destructive active:scale-95"
            onClick={() => onDone(undefined)}
          >
            Clear
          </Button>
        )}
        {presets.map((min) => (
          <Button
            key={min}
            variant="ghost"
            className={cn(
              'text-xs h-7 px-3 rounded-full hover:bg-accent hover:text-accent-foreground',
              data.duration === min && 'bg-accent text-accent-foreground font-semibold',
            )}
            onClick={() => onDone(min)}
          >
            {fmtDuration(min)}
          </Button>
        ))}
      </Flex>
    </Box>
  );
}

export function RemindersView({ data, onDone }: { data: PopupData; onDone: (r: Reminder[]) => void }) {
  const presets = [
    { label: 'At time of event', minutes: 0 },
    { label: '5 min before', minutes: 5 },
    { label: '15 min before', minutes: 15 },
    { label: '30 min before', minutes: 30 },
    { label: '1 hour before', minutes: 60 },
    { label: '1 day before', minutes: 1440 },
  ];
  const current = data.reminders ?? [];
  const matchesPreset = (rem: Reminder, minutes: number) =>
    rem.offsetMinutes !== undefined && Math.abs(rem.offsetMinutes) === minutes;

  return (
    <Box className="px-3 py-3">
      <Text size="xs" className={SECTION_LABEL_CLASS}>Reminders</Text>
      <Flex direction="col" gap="xs">
        {presets.map(({ label, minutes }) => {
          const isActive = current.some((r) => matchesPreset(r, minutes));
          return (
            <Button
              key={minutes}
              variant="ghost"
              className={cn(
                'w-full justify-start px-2 py-1.5 h-auto rounded-lg text-sm hover:bg-accent hover:text-accent-foreground',
                isActive && 'bg-accent text-accent-foreground',
              )}
              onClick={() => {
                const signedOffset = -minutes;
                const baseDate = data.scheduledDate ?? Date.now();
                const updated: Reminder[] = isActive
                  ? current.filter((r) => !matchesPreset(r, minutes))
                  : [
                      ...current,
                      {
                        id: generateId(),
                        type: 'once',
                        reminderMode: 'relative',
                        offsetMinutes: signedOffset,
                        time: computeReminderTimestamp(baseDate, signedOffset, Boolean(data.hasTime)),
                      },
                    ];
                onDone(updated);
              }}
            >
              <IconBell className={cn(ICON_MR_CLASS, 'shrink-0')} />
              <Text as="span" size="sm">{label}</Text>
            </Button>
          );
        })}
      </Flex>
    </Box>
  );
}

export function RepeatView({ onDone }: { onDone: (cfg: unknown) => void }) {
  const presets = [
    { label: 'Daily', value: { repeatUnit: 'Day', repeatInterval: 1 } },
    { label: 'Weekdays', value: { repeatUnit: 'Week', repeatInterval: 1, selectedWeekDays: [1, 2, 3, 4, 5] } },
    { label: 'Weekly', value: { repeatUnit: 'Week', repeatInterval: 1 } },
    { label: 'Monthly', value: { repeatUnit: 'Month', repeatInterval: 1 } },
    { label: 'Yearly', value: { repeatUnit: 'Year', repeatInterval: 1 } },
  ];
  return (
    <Box className="px-3 py-3">
      <Text size="xs" className={SECTION_LABEL_CLASS}>Repeat</Text>
      <Flex direction="col" gap="xs">
        <Button
          variant="ghost"
          className="w-full justify-start px-2 py-1.5 h-auto rounded-lg text-sm hover:bg-destructive/10 hover:text-destructive text-destructive active:scale-95"
          onClick={() => onDone(null)}
        >
          <IconX className={ICON_MR_CLASS} /> No repeat
        </Button>
        {presets.map(({ label, value }) => (
          <Button
            key={label}
            variant="ghost"
            className="w-full justify-start px-2 py-1.5 h-auto rounded-lg text-sm hover:bg-accent hover:text-accent-foreground active:scale-95"
            onClick={() => onDone(value)}
          >
            <IconRepeat className={ICON_MR_CLASS} />
            <Text as="span" size="sm">{label}</Text>
          </Button>
        ))}
      </Flex>
    </Box>
  );
}

export function ContextMenuView({
  widgetId,
  data,
  emit,
  setMode,
}: {
  widgetId: string;
  data: PopupData;
  emit: (e: string, p: unknown) => void;
  setMode: (m: string) => void;
}) {
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false);

  const handleAction = (action: string, extraPayload: Record<string, unknown> = {}) => {
    emit(CONTEXT_ACTION_EVENT, { widgetId, taskId: data.taskId, action, ...extraPayload });
    void getCurrentWindow().hide();
  };

  if (showDeleteConfirm) {
    return (
      <Box className="flex flex-col p-3 space-y-3 h-full justify-center">
        <Text className="text-sm font-semibold text-center text-foreground">Delete task?</Text>
        <Text className="text-xs text-center text-muted-foreground">This action cannot be undone.</Text>
        <Flex direction="row" gap="sm" className="mt-2">
          <Button variant="outline" className="flex-1 h-9" onClick={() => setShowDeleteConfirm(false)}>Cancel</Button>
          <Button variant="destructive" className="flex-1 h-9 px-0 active:scale-95" onClick={() => handleAction('delete')}>
            <IconTrash className={ICON_MR_CLASS} /> Delete
          </Button>
        </Flex>
      </Box>
    );
  }

  return (
    <Box className="flex flex-col p-1 space-y-0.5">
      <Button variant="ghost" className={MENU_ITEM_BTN_CLASS} onClick={() => handleAction('edit')}>
        <IconEdit className={ICON_MR_CLASS} /> Edit
      </Button>
      <Button variant="ghost" className={MENU_ITEM_BTN_CLASS} onClick={() => handleAction('wont-do')}>
        <IconCircleX className={ICON_MR_CLASS} /> {data.cancelled ? 'Restore' : "Won't Do"}
      </Button>
      <Button variant="ghost" className={MENU_ITEM_BTN_CLASS} onClick={() => setMode('context-project-picker')}>
        <IconFolder className={ICON_MR_CLASS} /> Move to...
      </Button>
      <Button variant="ghost" className={MENU_ITEM_BTN_CLASS} onClick={() => setMode('context-tags-picker')}>
        <IconTag className={ICON_MR_CLASS} /> Tags
      </Button>
      <Button variant="ghost" className={MENU_ITEM_BTN_CLASS} onClick={() => handleAction('duplicate')}>
        <IconCopy className={ICON_MR_CLASS} /> Duplicate
      </Button>
      <Box className="h-px bg-border-border my-1" />
      <Button variant="ghost" className={MENU_ITEM_BTN_CLASS} onClick={() => setShowDeleteConfirm(true)}>
        <IconTrash className={ICON_MR_CLASS} /> Delete
      </Button>
    </Box>
  );
}
