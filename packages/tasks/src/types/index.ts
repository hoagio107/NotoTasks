import type { EntityTombstones } from '@notoplus/core';

export interface Project {
  id: string;
  name: string;
  colorClass: string;
  color?: string;
  icon?: string;
  emoji?: string;
  status?: 'active' | 'archived';
  createdAt?: number;
  updatedAt?: number;
  order?: number;
  googleTaskListId?: string;
}

export interface Reminder {
  id: string;
  type: 'once' | 'recurring';
  time: number; // timestamp for once, interval in minutes for recurring
  reminderMode?: 'absolute' | 'relative';
  offsetMinutes?: number;
  constant?: boolean;
  isAlarm?: boolean;
  snoozeMinutes?: number;
  snoozedUntil?: number;
  ringtonePath?: string;
  status?: 'pending' | 'triggered';
}

export interface RepeatConfig {
  repeatUnit: 'Day' | 'Week' | 'Month' | 'Year';
  repeatInterval: number;
  startDate?: number;
  selectedWeekDays?: number[]; // 0-6 for Week
  selectedMonthDays?: number[]; // 1-31 for Month
  skipWeekends?: boolean;

  calendarType?: 'solar' | 'lunar';
  endMode?: 'never' | 'occurrences' | 'date';
  endDate?: number; // timestamp
  endOccurrences?: number;
  monthRepeatMode?: 'each' | 'on_the';
  monthOnTheRows?: Array<{ id: string; position: number; day: number }>;
  yearRepeatMode?: 'each' | 'on_the';
  yearEachRows?: Array<{ id: string; month: number; days: number[] }>;
  yearOnTheRows?: Array<{ id: string; month: number; position: number; day: number }>;
  missingDayStrategy?: 'skip' | 'notify';
  excludedDates?: number[];
}

export type RecurringDeleteScope = 'instance' | 'series';

export interface Task {
  id: string;
  title: string;
  description?: string;
  completed: boolean;
  completedAt?: number;
  cancelled?: boolean;
  createdAt: number;
  updatedAt: number;
  scheduledDate?: number; // Can also store time
  dueDate?: number;
  hasTime?: boolean;
  pinned?: boolean;
  duration?: number; // in minutes
  reminders?: Reminder[];
  parentId?: string;
  subtasks?: Task[];
  projectId?: string;

  priority?: 'none' | 'low' | 'medium' | 'high' | 'urgent';
  tags?: string[];
  repeatConfig?: RepeatConfig;
  seriesId?: string;
  occurrencesCount?: number;
  nextOccurrenceId?: string;
  isVirtualOccurrence?: boolean;
  virtualSourceTaskId?: string;
  order?: number;
  googleTaskId?: string;
  googleTaskListId?: string;
  googleRemoteUpdatedAt?: number;
  googleEtag?: string;
}

export interface GlobalTag {
  id: string;
  name: string;
  color: string;
  createdAt: number;
  updatedAt: number;
}

export interface TasksData {
  schemaVersion?: number;
  tasks: Task[];
  projects: Project[];
  tags?: GlobalTag[];
  tombstones?: EntityTombstones;
  updatedAt?: number;
}
