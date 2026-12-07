/**
 * Recurring task logic tests (solar + lunar + yearly multi-row)
 * Run: pnpm test:tasks
 */

import {
  calculateFirstOccurrence,
  calculateNextOccurrence,
  getOccurrencesBetween,
} from './src/utils/repeatUtils';
import {
  computeDayClockReminderOffset,
  computeReminderTimestamp,
  endOfDay,
  formatLunarDayBadge,
  MS_PER_MINUTE,
  resolveTaskReminders,
  startOfDay,
} from './src/utils/dateUtils';
import { filterAndSortTasks, partitionRecurringTasks } from './src/utils/taskQueryUtils';
import {
  collectTaskDateKeysInRange,
  projectRecurringTasksForDateRange,
} from './src/utils/virtualOccurrences';
import { computeTaskStatistics } from './src/utils/statisticsUtils';
import { buildCreatedTask } from './src/stores/recurringSeriesQueries';
import {
  applyMetadataWithProjectCascade,
  applyTaskBatchSave,
  createEmptyTombstones,
  deleteProjectWithCascade,
} from './src/stores/storeBatchHelpers';
import { applyBulkCompleteTasks, renameTagAcrossData } from './src/stores/tagTransitions';
import {
  applyMetadataToTask,
  cancelTaskWithRecurrence,
  computeAutoSpawnedTasks,
  deleteTaskWithRecurrence,
  findSeriesActiveHead,
  normalizeRecurringTasksIntegrity,
  splitRecurringSeries,
  toggleTaskWithRecurrence,
} from './src/stores/taskTransitions';
import type { RepeatConfig, Task } from './src/types';

const PASS = '\x1b[32m✓\x1b[0m';
const FAIL = '\x1b[31m✗\x1b[0m';
const INFO = '\x1b[36mℹ\x1b[0m';
const SEP = '─'.repeat(60);

let passed = 0;
let failed = 0;

function fmt(ts: number | null): string {
  if (!ts) return 'null';
  return new Date(ts).toLocaleDateString('vi-VN', {
    weekday: 'short',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  });
}

function check(label: string, actual: number | null, expected: number | null) {
  const ok = actual === expected;
  if (ok) {
    console.log(`  ${PASS} ${label}`);
    console.log(`        → ${fmt(actual)}`);
    passed++;
  } else {
    console.log(`  ${FAIL} ${label}`);
    console.log(`        Got:      ${fmt(actual)} (${actual})`);
    console.log(`        Expected: ${fmt(expected)} (${expected})`);
    failed++;
  }
}

function checkList(label: string, actual: number[], expected: number[]) {
  const ok = actual.length === expected.length && actual.every((v, i) => v === expected[i]);
  if (ok) {
    console.log(`  ${PASS} ${label}`);
    actual.forEach((ts) => console.log(`        → ${fmt(ts)}`));
    passed++;
  } else {
    console.log(`  ${FAIL} ${label}`);
    console.log(`        Got:      [${actual.map(fmt).join(', ')}]`);
    console.log(`        Expected: [${expected.map(fmt).join(', ')}]`);
    failed++;
  }
}

function d(year: number, month: number, day: number): number {
  return startOfDay(new Date(year, month - 1, day));
}

function must<T>(value: T | null | undefined, label = 'value'): T {
  if (value === null || value === undefined) {
    throw new Error(`Expected ${label} to be defined`);
  }
  return value;
}

console.log('\n' + SEP);
console.log('  RECURRING TASK LOGIC — SOLAR + LUNAR TESTS');
console.log(SEP);

console.log('\n[SOLAR] Daily (every 1 day)');
const dailyConfig: RepeatConfig = {
  repeatUnit: 'Day',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 8, 1),
  endMode: 'never',
};
check('next after 2026-08-01 → 2026-08-02', calculateNextOccurrence(d(2026, 8, 1), dailyConfig), d(2026, 8, 2));
check('next after 2026-08-31 → 2026-09-01', calculateNextOccurrence(d(2026, 8, 31), dailyConfig), d(2026, 9, 1));

console.log('\n[SOLAR] Daily skip weekends');
const dailyNoWeekendConfig: RepeatConfig = { ...dailyConfig, skipWeekends: true };
check('after Fri 2026-08-07 → Mon 2026-08-10', calculateNextOccurrence(d(2026, 8, 7), dailyNoWeekendConfig), d(2026, 8, 10));
check('after Sat 2026-08-08 → Mon 2026-08-10', calculateNextOccurrence(d(2026, 8, 8), dailyNoWeekendConfig), d(2026, 8, 10));
check('after Sun 2026-08-09 → Mon 2026-08-10', calculateNextOccurrence(d(2026, 8, 9), dailyNoWeekendConfig), d(2026, 8, 10));

console.log('\n[SOLAR] Weekly Mon+Wed+Fri');
const mwfConfig: RepeatConfig = {
  repeatUnit: 'Week',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 8, 3),
  endMode: 'never',
  selectedWeekDays: [1, 3, 5],
};
check('after Mon 2026-08-03 → Wed 2026-08-05', calculateNextOccurrence(d(2026, 8, 3), mwfConfig), d(2026, 8, 5));
check('after Wed 2026-08-05 → Fri 2026-08-07', calculateNextOccurrence(d(2026, 8, 5), mwfConfig), d(2026, 8, 7));
check('after Fri 2026-08-07 → Mon 2026-08-10', calculateNextOccurrence(d(2026, 8, 7), mwfConfig), d(2026, 8, 10));

console.log('\n[SOLAR] Every 2 weeks (Monday)');
const biWeeklyConfig: RepeatConfig = {
  repeatUnit: 'Week',
  repeatInterval: 2,
  calendarType: 'solar',
  startDate: d(2026, 8, 3),
  endMode: 'never',
  selectedWeekDays: [1],
};
check('after Mon 2026-08-03 → Mon 2026-08-17', calculateNextOccurrence(d(2026, 8, 3), biWeeklyConfig), d(2026, 8, 17));

console.log('\n[SOLAR] Monthly on day 15');
const monthly15Config: RepeatConfig = {
  repeatUnit: 'Month',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 1, 15),
  endMode: 'never',
  selectedMonthDays: [15],
};
check('after 2026-08-15 → 2026-09-15', calculateNextOccurrence(d(2026, 8, 15), monthly15Config), d(2026, 9, 15));
check('after 2026-08-10 → 2026-08-15', calculateNextOccurrence(d(2026, 8, 10), monthly15Config), d(2026, 8, 15));
check('after 2026-12-15 → 2027-01-15', calculateNextOccurrence(d(2026, 12, 15), monthly15Config), d(2027, 1, 15));

console.log('\n[SOLAR] Monthly end by date (2026-10-01)');
const monthlyEndConfig: RepeatConfig = {
  repeatUnit: 'Month',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 8, 1),
  endMode: 'date',
  endDate: d(2026, 10, 1),
  selectedMonthDays: [1],
};
check('after 2026-09-01 → 2026-10-01', calculateNextOccurrence(d(2026, 9, 1), monthlyEndConfig), d(2026, 10, 1));
check('after 2026-10-01 → null (past end)', calculateNextOccurrence(d(2026, 10, 1), monthlyEndConfig), null);

console.log('\n[SOLAR] Yearly on August 3 + Multi-row');
const yearlyConfig: RepeatConfig = {
  repeatUnit: 'Year',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 8, 3),
  endMode: 'never',
};
check('after 2026-08-03 → 2027-08-03', calculateNextOccurrence(d(2026, 8, 3), yearlyConfig), d(2027, 8, 3));

const yearlyMultiConfig: RepeatConfig = {
  repeatUnit: 'Year',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 1, 1),
  endMode: 'never',
  yearEachRows: [
    { id: '1', month: 3, days: [10] },
    { id: '2', month: 9, days: [2] },
  ],
};
check('multi-row yearly after 2026-03-10 → 2026-09-02', calculateNextOccurrence(d(2026, 3, 10), yearlyMultiConfig), d(2026, 9, 2));

console.log('\n[SOLAR] getOccurrencesBetween daily Aug 1–7, 2026');
const range = getOccurrencesBetween(
  { ...dailyConfig, startDate: d(2026, 8, 1) },
  d(2026, 8, 1),
  d(2026, 8, 7)
);
checkList('Daily Aug 1–7 = 7 occurrences', range, [
  d(2026, 8, 1),
  d(2026, 8, 2),
  d(2026, 8, 3),
  d(2026, 8, 4),
  d(2026, 8, 5),
  d(2026, 8, 6),
  d(2026, 8, 7),
]);

console.log('\n[LUNAR] Monthly on lunar 15th');
const lunar15Config: RepeatConfig = {
  repeatUnit: 'Month',
  repeatInterval: 1,
  calendarType: 'lunar',
  startDate: d(2026, 8, 8),
  endMode: 'never',
  selectedMonthDays: [15],
};
const lunarNext = calculateNextOccurrence(d(2026, 8, 8), lunar15Config);
if (lunarNext) {
  const isWithinRange = lunarNext >= d(2026, 8, 25) && lunarNext <= d(2026, 9, 15);
  console.log(`  ${INFO} Lunar 15th: next after 2026-08-08 → ${fmt(lunarNext)}`);
  if (isWithinRange) {
    console.log(`  ${PASS} Plausible (~1 month later) ✓`);
    passed++;
  } else {
    console.log(`  ${FAIL} Off — expected 2026-08-25 to 2026-09-15`);
    failed++;
  }
} else {
  console.log(`  ${FAIL} Lunar monthly 15th returned null`);
  failed++;
}

console.log('\n[LUNAR] Yearly Tết Nguyên Đán (Lunar 1/1)');
const tetConfig: RepeatConfig = {
  repeatUnit: 'Year',
  repeatInterval: 1,
  calendarType: 'lunar',
  startDate: d(2026, 2, 17),
  endMode: 'never',
  yearEachRows: [{ id: '1', month: 1, days: [1] }],
};
const tet2027 = calculateNextOccurrence(d(2026, 2, 17), tetConfig);
if (tet2027) {
  const isWithinRange = tet2027 >= d(2027, 1, 25) && tet2027 <= d(2027, 2, 15);
  console.log(`  ${INFO} Tết: next after 2026-02-17 → ${fmt(tet2027)}`);
  if (isWithinRange) {
    console.log(`  ${PASS} Tết 2027 plausible ✓`);
    passed++;
  } else {
    console.log(`  ${FAIL} Tết 2027 off — expected late Jan / early Feb 2027`);
    failed++;
  }
} else {
  console.log(`  ${FAIL} Yearly lunar returned null`);
  failed++;
}

console.log('\n[DOMAIN] Desktop <-> Mobile Reminder Offset Compatibility');
const timedBase = new Date(2026, 7, 10, 14, 0, 0, 0).getTime();
check(
  'Timed task -30m -> 13:30',
  computeReminderTimestamp(timedBase, -30),
  timedBase - 30 * MS_PER_MINUTE,
);
const dateOnlyBase = d(2026, 8, 10);
check(
  'Date-only task +540m -> 09:00 on same day',
  computeReminderTimestamp(dateOnlyBase, 540),
  new Date(2026, 7, 10, 9, 0, 0, 0).getTime(),
);
const customOneDay9amOffset = computeDayClockReminderOffset(dateOnlyBase, 1, 9, 0);
check('Date-only 1 day early at 09:00 offset = -900', customOneDay9amOffset, -900);

const migratedRems = resolveTaskReminders(
  [
    {
      id: 'legacy-1',
      type: 'once',
      reminderMode: 'relative',
      offsetMinutes: 15,
      time: timedBase - 15 * MS_PER_MINUTE,
    },
  ],
  timedBase,
);
check('Legacy positive mobile offset migrates to -15', migratedRems?.[0]?.offsetMinutes ?? null, -15);

const triggeredSameBase = resolveTaskReminders(
  [
    {
      id: 'trig-1',
      type: 'once',
      reminderMode: 'relative',
      offsetMinutes: 0,
      time: timedBase,
      status: 'triggered',
    },
  ],
  timedBase,
  true,
);
check(
  'Triggered reminder keeps triggered status when due time unchanged',
  triggeredSameBase?.[0]?.status === 'triggered' ? 1 : 0,
  1,
);

const rescheduledBase = timedBase + 60 * MS_PER_MINUTE;
const triggeredRescheduled = resolveTaskReminders(
  [
    {
      id: 'trig-1',
      type: 'once',
      reminderMode: 'relative',
      offsetMinutes: 0,
      time: timedBase,
      status: 'triggered',
    },
  ],
  rescheduledBase,
  true,
);
check(
  'Triggered reminder resets status when task is rescheduled',
  triggeredRescheduled?.[0]?.status === undefined ? 1 : 0,
  1,
);

const forcedAllDayRem = resolveTaskReminders(
  [
    {
      id: 'allday-1',
      type: 'once',
      reminderMode: 'relative',
      offsetMinutes: 540,
      time: 0,
    },
  ],
  timedBase,
  false,
);
check(
  'hasTimeOverride=false anchors relative reminder to 00:00 (+540m -> 09:00)',
  forcedAllDayRem?.[0]?.time ?? null,
  new Date(2026, 7, 10, 9, 0, 0, 0).getTime(),
);

const unscheduledWithRepeat = applyMetadataToTask(
  {
    id: 'unsched-1',
    title: 'Daily standup',
    completed: false,
    createdAt: d(2026, 8, 1),
    updatedAt: d(2026, 8, 1),
  },
  {
    repeatConfig: {
      repeatUnit: 'Day',
      repeatInterval: 1,
      calendarType: 'solar',
      startDate: d(2026, 8, 1),
      endMode: 'never',
    },
  },
  d(2026, 8, 1),
);
check(
  'Adding Daily repeatConfig to unscheduled task starts ON startDate (inclusive)',
  unscheduledWithRepeat.scheduledDate ?? null,
  d(2026, 8, 1),
);

const weeklyFriOnTue = calculateFirstOccurrence(d(2026, 8, 4), {
  repeatUnit: 'Week',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 8, 4),
  selectedWeekDays: [5],
  endMode: 'never',
});
check(
  'calculateFirstOccurrence: Weekly on Fri created on Tue 08-04 -> Fri 08-07',
  weeklyFriOnTue,
  d(2026, 8, 7),
);
const weeklyMonOnMon = calculateFirstOccurrence(d(2026, 8, 3), {
  repeatUnit: 'Week',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 8, 3),
  selectedWeekDays: [1],
  endMode: 'never',
});
check(
  'calculateFirstOccurrence: Weekly on Mon created on Mon 08-03 -> Mon 08-03 (same day)',
  weeklyMonOnMon,
  d(2026, 8, 3),
);

console.log('\n[SOLAR] Missing Day Strategy (31st & Leap Feb 29) + Multi-interval Weekdays');
const monthly31ClampCfg: RepeatConfig = {
  repeatUnit: 'Month',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2026, 1, 31),
  selectedMonthDays: [31],
  missingDayStrategy: 'notify',
  endMode: 'never',
};
check('Monthly 31st (clamp): after Jan 31, 2026 -> Feb 28, 2026', calculateNextOccurrence(d(2026, 1, 31), monthly31ClampCfg), d(2026, 2, 28));
check('Monthly 31st (clamp): after Feb 28, 2026 -> Mar 31, 2026', calculateNextOccurrence(d(2026, 2, 28), monthly31ClampCfg), d(2026, 3, 31));
check('Monthly 31st (clamp): after Mar 31, 2026 -> Apr 30, 2026', calculateNextOccurrence(d(2026, 3, 31), monthly31ClampCfg), d(2026, 4, 30));
check('Monthly 31st (clamp leap 2028): after Jan 31, 2028 -> Feb 29, 2028', calculateNextOccurrence(d(2028, 1, 31), monthly31ClampCfg), d(2028, 2, 29));

const monthly31SkipCfg: RepeatConfig = { ...monthly31ClampCfg, missingDayStrategy: 'skip' };
check('Monthly 31st (skip): after Jan 31, 2026 -> Mar 31, 2026', calculateNextOccurrence(d(2026, 1, 31), monthly31SkipCfg), d(2026, 3, 31));

const leapBirthdayClamp: RepeatConfig = {
  repeatUnit: 'Year',
  repeatInterval: 1,
  calendarType: 'solar',
  startDate: d(2024, 2, 29),
  yearEachRows: [{ id: '1', month: 2, days: [29] }],
  missingDayStrategy: 'notify',
  endMode: 'never',
};
check('Yearly Feb 29 (clamp): after 2025-03-01 -> 2026-02-28', calculateNextOccurrence(d(2025, 3, 1), leapBirthdayClamp), d(2026, 2, 28));

const every3WeekdaysCfg: RepeatConfig = {
  repeatUnit: 'Day',
  repeatInterval: 3,
  skipWeekends: true,
  calendarType: 'solar',
  startDate: d(2026, 8, 3), // Mon
  endMode: 'never',
};
check('Every 3 weekdays: after Mon 08-03 -> Thu 08-06', calculateNextOccurrence(d(2026, 8, 3), every3WeekdaysCfg), d(2026, 8, 6));
check('Every 3 weekdays: after Thu 08-06 -> Tue 08-11 (skips Sat/Sun)', calculateNextOccurrence(d(2026, 8, 6), every3WeekdaysCfg), d(2026, 8, 11));

console.log('\n[DOMAIN] Filter, Sort, Recurring Partition & Statistics');
const nowTest = new Date(2026, 7, 10, 12, 0, 0, 0).getTime();
const sampleTasks: Task[] = [
  {
    id: 't1',
    title: 'Beta Urgent Overdue',
    completed: false,
    createdAt: d(2026, 8, 8),
    updatedAt: d(2026, 8, 8),
    dueDate: d(2026, 8, 9),
    priority: 'urgent',
    tags: ['work'],
  },
  {
    id: 't2',
    title: 'Alpha Low Today',
    completed: true,
    createdAt: d(2026, 8, 10),
    updatedAt: d(2026, 8, 10),
    dueDate: d(2026, 8, 10),
    priority: 'low',
    tags: ['home'],
    repeatConfig: { repeatUnit: 'Day', repeatInterval: 1, endMode: 'occurrences', endOccurrences: 2 },
    occurrencesCount: 2,
  },
  {
    id: 't3',
    title: 'Gamma High Ongoing',
    completed: false,
    createdAt: d(2026, 8, 10),
    updatedAt: d(2026, 8, 10),
    dueDate: d(2026, 8, 11),
    priority: 'high',
    tags: ['work'],
    repeatConfig: { repeatUnit: 'Week', repeatInterval: 1, endMode: 'never' },
  },
];

const filteredWork = filterAndSortTasks(sampleTasks, {
  filterTags: ['work'],
  sortBy: 'name-asc',
  nowMs: nowTest,
});
check('Filter #work + sort name-asc count = 2', filteredWork.length, 2);
check('First sorted item is Beta Urgent Overdue', filteredWork[0]?.id === 't1' ? 1 : 0, 1);

const partitioned = partitionRecurringTasks(sampleTasks, nowTest);
check('Ongoing recurring count = 1', partitioned.ongoing.length, 1);
check('Finished recurring count = 1', partitioned.finished.length, 1);

const stats7d = computeTaskStatistics(sampleTasks, 'completed', '7d', nowTest);
check('Stats completed total = 1', stats7d.totalCompleted, 1);
check('Stats overdue total = 1', stats7d.totalOverdue, 1);

const renamed = renameTagAcrossData(
  sampleTasks,
  [{ id: 'g1', name: 'work', color: '#ef4444', createdAt: 1, updatedAt: 1 }],
  'work',
  'office',
  nowTest,
);
check('Global tag renamed to office on tasks', renamed.tasks[0]?.tags?.[0] === 'office' ? 1 : 0, 1);

console.log('\n[LIFECYCLE] Single Active Head, Reversible Uncheck, 2-Level Subtasks, Skip/Delete & Virtual Projection');

// 1. Completing daily routine with 2-level COMPLETED subtasks spawns tomorrow (NOT +2 days) and resets subtasks
const routineBase: Task = {
  id: 'routine-1',
  seriesId: 'series-routine',
  title: 'Morning Routine',
  completed: false,
  createdAt: d(2026, 8, 1),
  updatedAt: d(2026, 8, 1),
  scheduledDate: d(2026, 8, 1),
  dueDate: d(2026, 8, 1),
  hasTime: false,
  reminders: [{ id: 'r1', type: 'once', reminderMode: 'relative', offsetMinutes: 540, time: d(2026, 8, 1) + 540 * MS_PER_MINUTE }],
  repeatConfig: { repeatUnit: 'Day', repeatInterval: 1, calendarType: 'solar', startDate: d(2026, 8, 1), endMode: 'never' },
  occurrencesCount: 0,
};
const subLevel1: Task = {
  id: 'sub-1',
  parentId: 'routine-1',
  title: 'Workout',
  completed: true, // checked off by user BEFORE completing parent!
  createdAt: d(2026, 8, 1),
  updatedAt: d(2026, 8, 1),
};
const subLevel2: Task = {
  id: 'sub-2',
  parentId: 'sub-1',
  title: '20 Pushups',
  completed: true, // level-2 grandchild also checked off!
  createdAt: d(2026, 8, 1),
  updatedAt: d(2026, 8, 1),
};

const chainState = must(
  toggleTaskWithRecurrence([routineBase, subLevel1, subLevel2], 'routine-1', d(2026, 8, 1)),
  'chainState',
);
const completedDay1 = must(chainState.find((t) => t.id === 'routine-1'), 'completedDay1');
const spawnedDay2 = must(
  chainState.find((t) => t.id === completedDay1.nextOccurrenceId),
  'spawnedDay2',
);
check('Completed Day 1 strips repeatConfig (Single Active Head)', completedDay1.repeatConfig ? 1 : 0, 0);
check('Spawned Day 2 is scheduled on 2026-08-02 (exact next day, no +2 skip)', spawnedDay2.scheduledDate ?? null, d(2026, 8, 2));
check('Spawned Day 2 preserves 09:00 reminder (+540m on all-day)', spawnedDay2.reminders?.[0]?.time ?? null, d(2026, 8, 2) + 540 * MS_PER_MINUTE);

const day2Children = chainState.filter((t) => t.parentId === spawnedDay2.id);
const day2Grandchildren = chainState.filter((t) => t.parentId === day2Children[0]?.id);
check('2-level subtasks cloned (level 1 + level 2)', day2Children.length + day2Grandchildren.length, 2);
check('Cloned subtasks reset completed=false for tomorrow', day2Children[0]?.completed === false && day2Grandchildren[0]?.completed === false ? 1 : 0, 1);

// Complete 3 more days -> verify partitionRecurringTasks still has ONLY 1 ongoing & 0 duplicates
let multiDayState = chainState;
for (let step = 0; step < 3; step += 1) {
  const activeHead = must(findSeriesActiveHead(multiDayState, completedDay1), 'activeHead');
  multiDayState = must(
    toggleTaskWithRecurrence(multiDayState, activeHead.id, d(2026, 8, 2 + step)),
    'multiDayState',
  );
}
const partAfter4Days = partitionRecurringTasks(multiDayState, d(2026, 8, 5));
check('After 4 completions: ongoing series count stays 1 (zero duplicate rows)', partAfter4Days.ongoing.length, 1);
check('After 4 completions: finished series count stays 0', partAfter4Days.finished.length, 0);

// 2. Unchecking Day 1 in 2-step state reclaims repeatConfig and removes untouched Day 2 + subtasks
const rolledBack = must(toggleTaskWithRecurrence(chainState, 'routine-1', d(2026, 8, 1)), 'rolledBack');
const restoredDay1 = must(rolledBack.find((t) => t.id === 'routine-1'), 'restoredDay1');
check('Unchecking Day 1 restores repeatConfig onto Day 1', restoredDay1.repeatConfig ? 1 : 0, 1);
check('Unchecking Day 1 removes untouched Day 2 & its cloned subtasks (length back to 3)', rolledBack.length, 3);

// 3. Finite endOccurrences=2 moves series to finished on 2nd completion and back to ongoing on uncheck
const finiteTask: Task = {
  ...routineBase,
  id: 'finite-1',
  seriesId: 'series-finite',
  repeatConfig: { repeatUnit: 'Day', repeatInterval: 1, startDate: d(2026, 8, 1), endMode: 'occurrences', endOccurrences: 2 },
};
const afterFinite1 = must(toggleTaskWithRecurrence([finiteTask], 'finite-1', d(2026, 8, 1)), 'afterFinite1');
const finiteHead2 = must(findSeriesActiveHead(afterFinite1, finiteTask), 'finiteHead2');
const afterFinite2 = must(toggleTaskWithRecurrence(afterFinite1, finiteHead2.id, d(2026, 8, 2)), 'afterFinite2');
const finitePartDone = partitionRecurringTasks(afterFinite2, d(2026, 8, 2));
check('Finite 2-occurrence series after 2nd completion -> ongoing=0, finished=1', finitePartDone.finished.length === 1 && finitePartDone.ongoing.length === 0 ? 1 : 0, 1);
const afterFiniteUncheck = must(
  toggleTaskWithRecurrence(afterFinite2, finiteHead2.id, d(2026, 8, 2)),
  'afterFiniteUncheck',
);
const finitePartReopened = partitionRecurringTasks(afterFiniteUncheck, d(2026, 8, 2));
check('Unchecking final occurrence reopens series -> ongoing=1, finished=0', finitePartReopened.ongoing.length === 1 && finitePartReopened.finished.length === 0 ? 1 : 0, 1);

// 4. Won't Do (cancelTaskWithRecurrence) & Delete instance vs series
const afterSkip = must(cancelTaskWithRecurrence([routineBase], 'routine-1', d(2026, 8, 1)), 'afterSkip');
const skippedHead = findSeriesActiveHead(afterSkip, routineBase);
check("Won't Do on today's recurring task spawns tomorrow's active head", skippedHead?.scheduledDate ?? null, d(2026, 8, 2));
const afterRestoreSkip = must(cancelTaskWithRecurrence(afterSkip, 'routine-1', d(2026, 8, 1)), 'afterRestoreSkip');
check("Restoring Won't Do rolls back tomorrow's untouched head", afterRestoreSkip.length, 1);

const afterDeleteInstance = deleteTaskWithRecurrence([routineBase], 'routine-1', 'instance', d(2026, 8, 1));
check('Delete scope="instance" removes today and spawns tomorrow', afterDeleteInstance.tasks.length === 1 && afterDeleteInstance.tasks[0]?.scheduledDate === d(2026, 8, 2) ? 1 : 0, 1);
const afterDeleteSeries = deleteTaskWithRecurrence(
  afterDeleteInstance.tasks,
  must(afterDeleteInstance.tasks[0], 'nextHead').id,
  'series',
  d(2026, 8, 1),
);
check('Delete scope="series" removes active series completely', afterDeleteSeries.tasks.length, 0);

// 5. Anti-flood Catch-up (60 missed days -> max 1 Overdue + 1 Today) & Legacy Integrity Healing
const missed60Days = must(computeAutoSpawnedTasks([routineBase], d(2026, 9, 30)), 'missed60Days');
const rootMissedTasks = missed60Days.filter((t) => !t.parentId);
check('60 missed days catch-up does NOT flood Overdue (1 overdue + 1 today = 2 root tasks)', rootMissedTasks.length, 2);
const caughtUpHead = findSeriesActiveHead(missed60Days, routineBase);
check('Caught-up Active Head lands on Today (2026-09-30)', caughtUpHead?.scheduledDate ?? null, d(2026, 9, 30));

const missedAnother30 = must(computeAutoSpawnedTasks(missed60Days, d(2026, 10, 30)), 'missedAnother30');
check('Another 30 missed days without completion STILL keeps max 2 root tasks', missedAnother30.filter((t) => !t.parentId).length, 2);

const legacyBrokenChain: Task[] = [
  { ...routineBase, id: 'leg-1', completed: true, nextOccurrenceId: 'leg-2' }, // stale repeatConfig left on completed!
  { ...routineBase, id: 'leg-2', completed: false, scheduledDate: d(2026, 8, 2), dueDate: d(2026, 8, 2) },
];
const healed = normalizeRecurringTasksIntegrity(legacyBrokenChain, d(2026, 8, 2));
check('Integrity healer strips stale repeatConfig from upstream completed task', healed.tasks[0]?.repeatConfig === undefined && Boolean(healed.tasks[1]?.repeatConfig) ? 1 : 0, 1);

// 6. Virtual Occurrence Projection & Early Completion of Future Virtual Task + Bulk Complete + Split
const virtualNextWeek = projectRecurringTasksForDateRange([routineBase], d(2026, 8, 5), endOfDay(d(2026, 8, 7)), d(2026, 8, 1));
check('Virtual projection Aug 5–7 produces 3 virtual occurrences', virtualNextWeek.length, 3);
const dateKeysAug = collectTaskDateKeysInRange([routineBase], d(2026, 8, 1), d(2026, 8, 5), d(2026, 8, 1));
check('Calendar date keys Aug 1–5 = 5 days (1 concrete + 4 virtual)', dateKeysAug.size, 5);

const aug5VirtualId = must(virtualNextWeek[0], 'aug5Virtual').id;
const afterEarlyVirtualDone = must(
  toggleTaskWithRecurrence([routineBase], aug5VirtualId, d(2026, 8, 1)),
  'afterEarlyVirtualDone',
);
const virtualReprojected = projectRecurringTasksForDateRange(afterEarlyVirtualDone, d(2026, 8, 5), endOfDay(d(2026, 8, 7)), d(2026, 8, 1));
check('Completing virtual Aug 5 materializes concrete completed task & excludes Aug 5 from virtuals (2 left)', virtualReprojected.length, 2);

const splitRes = must(
  splitRecurringSeries([routineBase, subLevel1, subLevel2], 'routine-1', d(2026, 8, 1)),
  'splitRes',
);
check('Splitting series detaches standalone Day 1 and spawns Day 2 with incremented occurrencesCount=1', splitRes.find((t) => t.repeatConfig)?.occurrencesCount ?? null, 1);

const bulkCompleted = applyBulkCompleteTasks([routineBase], ['routine-1'], true, d(2026, 8, 1));
check('Bulk complete on recurring task advances series to Day 2', bulkCompleted.some((t) => t.scheduledDate === d(2026, 8, 2) && Boolean(t.repeatConfig)) ? 1 : 0, 1);

const createdWeeklyFri = buildCreatedTask(
  'Friday Review',
  {
    repeatConfig: {
      repeatUnit: 'Week',
      repeatInterval: 1,
      calendarType: 'solar',
      startDate: d(2026, 8, 4),
      selectedWeekDays: [5],
      endMode: 'never',
    },
  },
  d(2026, 8, 4),
);
check('buildCreatedTask aligns unscheduled Weekly(Fri) task to Fri 2026-08-07 & assigns seriesId', createdWeeklyFri.scheduledDate === d(2026, 8, 7) && createdWeeklyFri.seriesId === createdWeeklyFri.id ? 1 : 0, 1);

console.log('\n[PHASE 13–14] Lunar Leap Months, Cascades, Batch Save & Tombstones');

// 2025 has Lunar Leap Month 6: Regular 6/1 is 2025-06-25, Leap -6/1 is 2025-07-25
const leap2025BadgeVi = formatLunarDayBadge(d(2025, 7, 25), { locale: 'vi', shouldAlwaysIncludeMonth: true });
const leap2025BadgeEn = formatLunarDayBadge(d(2025, 7, 25), { locale: 'en', shouldAlwaysIncludeMonth: true });
check('formatLunarDayBadge formats leap month 6 as 1/6N (vi) and 1/6L (en)', leap2025BadgeVi === '1/6N' && leap2025BadgeEn === '1/6L' ? 1 : 0, 1);

const annualLunarMonth6: RepeatConfig = {
  repeatUnit: 'Year',
  repeatInterval: 1,
  calendarType: 'lunar',
  startDate: d(2024, 7, 6), // Lunar 2024-06-01
  endMode: 'never',
};
const occurrences2025 = getOccurrencesBetween(annualLunarMonth6, d(2025, 1, 1), d(2025, 12, 31));
check('Annual Lunar 1/6 fires ONLY ONCE in 2025 (regular month 6, NOT again in leap month -6)', occurrences2025.length, 1);

const biAnnualLunarTet: RepeatConfig = {
  repeatUnit: 'Year',
  repeatInterval: 2,
  calendarType: 'lunar',
  startDate: d(2025, 1, 29), // Tết 2025 (Lunar 2025-01-01)
  endMode: 'never',
};
const nextTet2027 = calculateNextOccurrence(d(2025, 12, 25), biAnnualLunarTet);
check('Every 2 Lunar years from late 2025 lands accurately on Tết 2027 (2027-02-06)', nextTet2027, d(2027, 2, 6));

// Catch-up stepsTaken respects endOccurrences when skipping multiple missed days
const cappedDailyTask: Task = {
  id: 'cap-daily',
  title: '3-day Challenge',
  completed: false,
  createdAt: d(2026, 8, 1),
  updatedAt: d(2026, 8, 1),
  dueDate: d(2026, 8, 1),
  scheduledDate: d(2026, 8, 1),
  occurrencesCount: 0,
  seriesId: 'cap-daily',
  repeatConfig: {
    repeatUnit: 'Day',
    repeatInterval: 1,
    calendarType: 'solar',
    startDate: d(2026, 8, 1),
    endMode: 'occurrences',
    endOccurrences: 3,
  },
};
const caughtUpAfter10Days = must(
  computeAutoSpawnedTasks([cappedDailyTask], d(2026, 8, 10)),
  'caughtUpAfter10Days',
);
check('Catch-up after 10 days caps series at 3rd missed occurrence (Aug 3) with zero future Aug 10 spawn', caughtUpAfter10Days.some((t) => t.dueDate === d(2026, 8, 10)) ? 1 : 0, 0);

// splitRecurringSeries repoints predecessor nextOccurrenceId
const predTask: Task = {
  id: 'pred-1',
  title: 'Series Item 1',
  completed: true,
  completedAt: d(2026, 8, 1),
  createdAt: d(2026, 8, 1),
  updatedAt: d(2026, 8, 1),
  dueDate: d(2026, 8, 1),
  seriesId: 'pred-1',
  nextOccurrenceId: 'routine-1',
};
const splitWithPred = must(
  splitRecurringSeries([predTask, { ...routineBase, seriesId: 'pred-1', dueDate: d(2026, 8, 2), scheduledDate: d(2026, 8, 2) }], 'routine-1', d(2026, 8, 2)),
  'splitWithPred',
);
const updatedPred = must(splitWithPred.find((t) => t.id === 'pred-1'), 'updatedPred');
const newSeriesHead = must(splitWithPred.find((t) => Boolean(t.repeatConfig)), 'newSeriesHead');
check('splitRecurringSeries repoints predecessor nextOccurrenceId to newly spawned series head', updatedPred.nextOccurrenceId === newSeriesHead.id ? 1 : 0, 1);

// Cascade projectId to subtasks & deleteProjectWithCascade records tombstones
const cascadedMove = applyMetadataWithProjectCascade(
  [routineBase, subLevel1, subLevel2],
  'routine-1',
  { projectId: 'proj-99' },
  d(2026, 8, 2),
);
check('Moving parent task cascades projectId to level-1 and level-2 subtasks', cascadedMove.every((t) => t.projectId === 'proj-99') ? 1 : 0, 1);

const projDel = deleteProjectWithCascade(
  [{ id: 'proj-99', name: 'Work', colorClass: 'bg-blue-500' }],
  cascadedMove,
  createEmptyTombstones(),
  'proj-99',
  d(2026, 8, 3),
);
check('deleteProjectWithCascade deletes root + subtasks and records project & task tombstones', projDel.tasks.length === 0 && Boolean(projDel.tombstones.projects['proj-99']) && Boolean(projDel.tombstones.tasks['sub-2']) ? 1 : 0, 1);

// Batch subtask save & case-insensitive tag rename/filter
const batchSaved = applyTaskBatchSave(
  [routineBase],
  createEmptyTombstones(),
  'routine-1',
  { title: 'Updated Routine', tags: ['Work'] },
  {
    toAdd: [
      { tempKey: 'tmp-1', title: 'Parent Sub' },
      { title: 'Nested Child Sub', parentId: 'tmp-1' },
    ],
  },
  d(2026, 8, 4),
);
const createdParentSub = must(batchSaved.tasks.find((t) => t.title === 'Parent Sub'), 'createdParentSub');
const createdChildSub = must(batchSaved.tasks.find((t) => t.title === 'Nested Child Sub'), 'createdChildSub');
check('applyTaskBatchSave resolves tempKey hierarchy atomically', createdChildSub.parentId === createdParentSub.id ? 1 : 0, 1);

const caseTagRenamed = renameTagAcrossData(batchSaved.tasks, [], 'work', 'Office', d(2026, 8, 5));
const caseTagFiltered = filterAndSortTasks(caseTagRenamed.tasks, { filterTags: ['office'] });
check('Case-insensitive tag rename and filter match cleanly', caseTagFiltered.length, 1);

// Rescheduling recurring task earlier than stale repeatConfig.startDate must not drop intermediate occurrences (e.g. Lunar 15th on Mon Nov 23, 2026)
const lunarMultiDayStale: Task = {
  id: 'lunar-stale-1',
  seriesId: 'lunar-stale-1',
  title: 'Đi chợ',
  completed: false,
  createdAt: d(2026, 11, 19),
  updatedAt: d(2026, 11, 19),
  dueDate: d(2026, 11, 21),
  scheduledDate: d(2026, 11, 21),
  repeatConfig: {
    repeatUnit: 'Month',
    repeatInterval: 1,
    startDate: d(2026, 11, 24),
    selectedMonthDays: [1, 3, 5, 6, 8, 11, 13, 15, 16, 18, 21, 23, 25, 26, 28],
    calendarType: 'lunar',
    endMode: 'never',
  },
};
const projLunar15 = projectRecurringTasksForDateRange(
  [lunarMultiDayStale],
  d(2026, 11, 23),
  endOfDay(d(2026, 11, 23)),
  d(2026, 11, 19),
);
check('Virtual projection includes Lunar 15/10 (2026-11-23) despite stale future startDate (2026-11-24)', projLunar15.length, 1);

const healedLunarStale = normalizeRecurringTasksIntegrity([lunarMultiDayStale], d(2026, 11, 19));
check('normalizeRecurringTasksIntegrity pulls stale repeatConfig.startDate back to dueDate', healedLunarStale.tasks[0].repeatConfig?.startDate ?? 0, d(2026, 11, 21));

const movedEarlierMeta = applyMetadataToTask(
  {
    ...lunarMultiDayStale,
    dueDate: d(2026, 11, 24),
    scheduledDate: d(2026, 11, 24),
  },
  { dueDate: d(2026, 11, 21), scheduledDate: d(2026, 11, 21) },
  d(2026, 11, 19),
);
check('applyMetadataToTask aligns repeatConfig.startDate when moving task earlier', movedEarlierMeta.repeatConfig?.startDate ?? 0, d(2026, 11, 21));

console.log('\n' + SEP);
const total = passed + failed;
console.log(`${failed === 0 ? '🎉' : '❌'}  Results: ${passed}/${total} passed  |  ${failed} failed`);
if (failed > 0) process.exit(1);
console.log('\x1b[32mAll tests passed!\x1b[0m\n' + SEP + '\n');
