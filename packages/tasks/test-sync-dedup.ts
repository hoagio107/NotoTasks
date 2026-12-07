import {
  buildDeterministicGoogleTaskLocalId,
  deduplicateTasksCollection,
  reconcileTasksSyncData,
} from '@notoplus/core';
import {
  buildDeterministicOccurrenceId,
  buildRecurringOccurrenceOnDate,
} from './src/stores/recurringSpawn';
import { createEmptyTombstones, recordDeletedTaskTombstones } from './src/stores/storeBatchHelpers';
import { computeAutoSpawnedTasks } from './src/stores/taskTransitions';
import {
  mergeGoogleListsWithProjects,
  mergeGoogleSyncWithLatestLocal,
} from './src/utils/googleTasksPostSync';
import type { Project, Task } from './src/types';

let passed = 0;
let failed = 0;

function assert(condition: boolean, label: string): void {
  if (condition) {
    console.log(`  ✓ ${label}`);
    passed += 1;
  } else {
    console.error(`  ✗ FAIL: ${label}`);
    failed += 1;
  }
}

console.log('\n────────────────────────────────────────────────────────────');
console.log('  SYNC & RECURRING DEDUPLICATION TESTS');
console.log('────────────────────────────────────────────────────────────\n');

const dec1At20 = new Date(2026, 11, 1, 20, 0, 0, 0).getTime();
const dec1At08 = new Date(2026, 11, 1, 8, 0, 0, 0).getTime();
const nov30At20 = new Date(2026, 10, 30, 20, 0, 0, 0).getTime();
const dec1Noon = new Date(2026, 11, 1, 12, 0, 0, 0).getTime();

// 1. Two offline devices auto-spawning the same overdue daily task converge to 1 deterministic ID
{
  const baseYesterday: Task = {
    id: 'med-series-1',
    seriesId: 'med-series-1',
    title: 'Uống thuốc',
    completed: false,
    createdAt: nov30At20,
    updatedAt: nov30At20,
    scheduledDate: nov30At20,
    dueDate: nov30At20,
    hasTime: true,
    priority: 'urgent',
    repeatConfig: { repeatUnit: 'Day', repeatInterval: 1, startDate: nov30At20 },
  };
  const deviceATasks = computeAutoSpawnedTasks([baseYesterday], dec1Noon) ?? [];
  const deviceBTasks = computeAutoSpawnedTasks([baseYesterday], dec1Noon + 5000) ?? [];

  const spawnedA = deviceATasks.find((t) => t.id !== 'med-series-1');
  const spawnedB = deviceBTasks.find((t) => t.id !== 'med-series-1');

  assert(
    Boolean(spawnedA && spawnedB && spawnedA.id === spawnedB.id),
    'Offline Device A & Device B spawn identical deterministic occurrence ID',
  );
  assert(
    spawnedA?.id === buildDeterministicOccurrenceId('med-series-1', dec1At20),
    'Spawned ID matches rec:<seriesId>:<YYYY-MM-DD> format',
  );

  const reconciled = reconcileTasksSyncData(
    { tasks: deviceATasks, projects: [], tags: [], updatedAt: dec1Noon },
    { tasks: deviceBTasks, projects: [], tags: [], updatedAt: dec1Noon + 5000 },
    dec1Noon + 10000,
  );
  const dec1Tasks = reconciled.merged.tasks.filter(
    (t) => t.title === 'Uống thuốc' && (t.dueDate ?? t.scheduledDate) === dec1At20,
  );
  assert(dec1Tasks.length === 1, 'Drive reconcile keeps exactly 1 occurrence on Dec 1');
}

// 2. Legacy random-UUID twins in the SAME series on the same day collapse & tombstone loser
{
  const twinA: Task = {
    id: 'legacy-uuid-aaa',
    seriesId: 'series-meds',
    title: 'Uống thuốc',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
    scheduledDate: dec1At20,
    dueDate: dec1At20,
    hasTime: true,
    repeatConfig: { repeatUnit: 'Day', repeatInterval: 1, startDate: dec1At20 },
  };
  const twinB: Task = {
    id: 'legacy-uuid-bbb',
    seriesId: 'series-meds',
    title: 'Uống thuốc',
    completed: false,
    createdAt: dec1Noon + 100,
    updatedAt: dec1Noon + 100,
    scheduledDate: dec1At20,
    dueDate: dec1At20,
    hasTime: true,
    googleTaskId: 'gt-123',
    googleTaskListId: 'list-1',
    repeatConfig: { repeatUnit: 'Day', repeatInterval: 1, startDate: dec1At20 },
  };
  const childOfA: Task = {
    id: 'sub-1',
    parentId: 'legacy-uuid-aaa',
    title: 'Uống nước ấm',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
  };

  const res = deduplicateTasksCollection([twinA, twinB, childOfA], {}, dec1Noon + 500);
  assert(res.didDeduplicate, 'Legacy same-series same-day twins detected');
  const roots = res.tasks.filter((t) => !t.parentId);
  assert(roots.length === 1, 'Only 1 root task survives same-series same-day dedup');
  assert(roots[0].googleTaskId === 'gt-123', 'Surviving winner preserves Google Tasks link');
  const remappedChild = res.tasks.find((t) => t.id === 'sub-1');
  assert(
    remappedChild?.parentId === roots[0].id,
    'Subtask parentId remapped from removed twin to surviving winner',
  );
  assert(
    res.tombstones['legacy-uuid-aaa'] !== undefined,
    'Removed twin recorded in tombstones to prevent resurrection',
  );
}

// 3. Exact semantic twins with DIFFERENT seriesIds (e.g., screenshot duplicate "Uống thuốc 20:00")
{
  const dup1: Task = {
    id: 'rand-1',
    seriesId: 'rand-1',
    title: 'Uống thuốc',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
    scheduledDate: dec1At20,
    dueDate: dec1At20,
    hasTime: true,
    priority: 'urgent',
    repeatConfig: { repeatUnit: 'Day', repeatInterval: 1 },
  };
  const dup2: Task = {
    id: 'rand-2',
    seriesId: 'rand-2',
    title: '  uống thuốc  ',
    completed: false,
    createdAt: dec1Noon + 1000,
    updatedAt: dec1Noon + 2000,
    scheduledDate: dec1At20,
    dueDate: dec1At20,
    hasTime: true,
    priority: 'urgent',
    repeatConfig: { repeatUnit: 'Day', repeatInterval: 1 },
  };

  const res = deduplicateTasksCollection([dup1, dup2], {}, dec1Noon + 3000);
  assert(res.didDeduplicate && res.tasks.length === 1, 'Exact semantic twins collapse into 1 task');
}

// 4. Legitimately distinct tasks on the same day (different times OR different projects) survive
{
  const morning: Task = {
    id: 'med-am',
    title: 'Uống thuốc',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
    scheduledDate: dec1At08,
    dueDate: dec1At08,
    hasTime: true,
  };
  const evening: Task = {
    id: 'med-pm',
    title: 'Uống thuốc',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
    scheduledDate: dec1At20,
    dueDate: dec1At20,
    hasTime: true,
  };
  const workEvening: Task = {
    id: 'med-pm-proj',
    title: 'Uống thuốc',
    projectId: 'proj-work',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
    scheduledDate: dec1At20,
    dueDate: dec1At20,
    hasTime: true,
  };

  const res = deduplicateTasksCollection([morning, evening, workEvening], {}, dec1Noon + 1000);
  assert(
    !res.didDeduplicate && res.tasks.length === 3,
    'Distinct times (08:00 vs 20:00) and distinct projects are NOT falsely merged',
  );
}

// 5. Subtasks cloned during recurring spawn get deterministic IDs across devices
{
  const repeatCfg: Task['repeatConfig'] = { repeatUnit: 'Day', repeatInterval: 1 };
  const parent: Task = {
    id: 'routine-1',
    seriesId: 'routine-1',
    title: 'Kiểm tra cuối ngày',
    completed: false,
    createdAt: nov30At20,
    updatedAt: nov30At20,
    scheduledDate: nov30At20,
    dueDate: nov30At20,
    repeatConfig: repeatCfg,
  };
  const sub: Task = {
    id: 'sub-orig-1',
    parentId: 'routine-1',
    title: 'Khoá cửa',
    completed: true,
    createdAt: nov30At20,
    updatedAt: nov30At20,
  };
  const spawnA = buildRecurringOccurrenceOnDate(
    parent,
    parent,
    dec1At20,
    repeatCfg,
    [parent, sub],
    dec1Noon,
    { carryRepeatConfig: true },
  );
  const spawnB = buildRecurringOccurrenceOnDate(
    parent,
    parent,
    dec1At20,
    repeatCfg,
    [parent, sub],
    dec1Noon + 5000,
    { carryRepeatConfig: true },
  );
  assert(
    spawnA.clonedSubtasks[0]?.id === spawnB.clonedSubtasks[0]?.id,
    'Cloned subtasks receive identical deterministic IDs on both devices',
  );
}

// 6. Deleting a Google-linked UUID task records BOTH UUID and gt:<list>:<remote> tombstones
{
  const linkedTask: Task = {
    id: 'uuid-task-1',
    title: 'Đón con vào lúc 3h15',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
    googleTaskId: 'remote-abc',
    googleTaskListId: 'list-todo',
  };
  const nextTombs = recordDeletedTaskTombstones(
    createEmptyTombstones(),
    [linkedTask],
    ['uuid-task-1'],
    dec1Noon + 1000,
  );
  const expectedGtKey = buildDeterministicGoogleTaskLocalId('list-todo', 'remote-abc');
  assert(
    nextTombs.tasks['uuid-task-1'] === dec1Noon + 1000,
    'Deleting linked task records local UUID tombstone',
  );
  assert(
    nextTombs.tasks[expectedGtKey] === dec1Noon + 1000,
    'Deleting linked task also records deterministic gt:<list>:<remote> tombstone',
  );
}

// 7. Same-list Google Tasks completed-vs-incomplete twins (created before completion) collapse to 1
{
  const completedCopy: Task = {
    id: 'e4a607aa-uuid',
    title: 'Đi chợ',
    completed: true,
    completedAt: dec1Noon + 500_000,
    createdAt: dec1Noon,
    updatedAt: dec1Noon + 500_000,
    scheduledDate: dec1At08,
    hasTime: false,
    projectId: 'proj-todo',
    googleTaskId: 'gt-id-A',
    googleTaskListId: 'list-todo',
  };
  const staleTwin: Task = {
    id: 'gt:list-todo:gt-id-B',
    title: 'Đi chợ',
    completed: false,
    createdAt: dec1Noon + 100_000,
    updatedAt: dec1Noon + 100_000,
    scheduledDate: dec1At08,
    hasTime: false,
    googleTaskId: 'gt-id-B',
    googleTaskListId: 'list-todo',
  };
  const res = deduplicateTasksCollection([completedCopy, staleTwin], {}, dec1Noon + 600_000);
  assert(res.didDeduplicate, 'Google Tasks completed-vs-stale-open twins detected');
  assert(res.tasks.length === 1, 'Only 1 task survives Google Tasks completed-vs-open twin dedup');
  assert(res.tasks[0]?.completed === true, 'Completed task wins over stale incomplete twin');
  assert(
    Boolean(res.tombstones[buildDeterministicGoogleTaskLocalId('list-todo', 'gt-id-B')]),
    'Redundant loser gt:<list>:<remote> tombstone is recorded',
  );
}

// 8. Same-list Google Tasks project-drift / voice-enriched twins collapse to 1
{
  const desktopCopy: Task = {
    id: 'uuid-desktop-1',
    title: 'Mua sữa',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
    scheduledDate: dec1At08,
    hasTime: false,
    projectId: 'proj-todo',
    googleTaskId: 'gt-milk-1',
    googleTaskListId: 'list-todo',
  };
  const androidCopy: Task = {
    id: 'gt:list-todo:gt-milk-2',
    title: 'Mua sữa',
    completed: false,
    createdAt: dec1Noon + 2000,
    updatedAt: dec1Noon + 5000,
    scheduledDate: dec1At20,
    hasTime: true,
    googleTaskId: 'gt-milk-2',
    googleTaskListId: 'list-todo',
  };
  const res = deduplicateTasksCollection([desktopCopy, androidCopy], {}, dec1Noon + 9000);
  assert(res.didDeduplicate, 'Cross-project / hasTime Google Tasks twins detected');
  assert(res.tasks.length === 1, 'Only 1 task survives cross-project / hasTime Google Tasks dedup');
}

// 9. mergeGoogleListsWithProjects aligns unmapped list to synced project.googleTaskListId
{
  const projects: Project[] = [
    {
      id: 'proj-todo',
      name: 'To-do',
      colorClass: 'bg-blue-500',
      status: 'active',
      googleTaskListId: 'list-todo',
    },
  ];
  const mappings = mergeGoogleListsWithProjects(
    [{ id: 'list-todo', title: 'My Tasks' }],
    [],
    projects,
  );
  assert(
    mappings[0]?.targetType === 'project' && mappings[0]?.projectId === 'proj-todo',
    'Google Task list auto-maps to synced project sharing googleTaskListId instead of Inbox',
  );
}

// 10. mergeGoogleSyncWithLatestLocal preserves concurrent local edits during async HTTP sync
{
  const initialTask: Task = {
    id: 'local-1',
    title: 'Old title',
    completed: false,
    createdAt: dec1Noon,
    updatedAt: dec1Noon,
  };
  const locallyEdited: Task = {
    ...initialTask,
    title: 'Edited while syncing',
    updatedAt: dec1Noon + 5000,
  };
  const newlyCreatedDuringSync: Task = {
    id: 'local-new',
    title: 'Created during sync',
    completed: false,
    createdAt: dec1Noon + 4000,
    updatedAt: dec1Noon + 4000,
  };
  const syncedFromGoogle: Task = {
    ...initialTask,
    updatedAt: dec1Noon + 1000,
    googleTaskId: 'gt-1',
    googleTaskListId: 'list-1',
  };
  const merged = mergeGoogleSyncWithLatestLocal({
    snapshotTasks: [initialTask],
    latestTasks: [locallyEdited, newlyCreatedDuringSync],
    latestTombstones: createEmptyTombstones(),
    syncedTasks: [syncedFromGoogle],
    syncedTombstones: { tasks: {}, projects: {}, tags: {} },
    nowMs: dec1Noon + 6000,
  });
  const keptEdited = merged.tasks.find((t) => t.id === 'local-1');
  const keptNew = merged.tasks.find((t) => t.id === 'local-new');
  assert(
    keptEdited?.title === 'Edited while syncing' && keptEdited?.googleTaskId === 'gt-1',
    'Concurrent local edit preserved while inheriting newly assigned googleTaskId',
  );
  assert(
    Boolean(keptNew),
    'Task created locally while Google Tasks HTTP sync was in flight is preserved',
  );
}

console.log(`\nResults: ${passed} passed, ${failed} failed\n`);
if (failed > 0) {
  process.exit(1);
}
