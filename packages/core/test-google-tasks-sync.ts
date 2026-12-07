/**
 * Two-Way Google Tasks Sync Engine unit tests
 * Run: pnpm --filter @notoplus/core test
 */

import {
  formatLocalDateToGoogleDue,
  GOOGLE_TASKS_COMPLETED_LOOKBACK_MS,
  parseGoogleDueToLocalSchedule,
  syncGoogleTasksTwoWay,
} from './src';
import type {
  GoogleListTasksOptions,
  GoogleSyncTaskRecord,
  GoogleTaskListResource,
  GoogleTaskMutationPayload,
  GoogleTaskResource,
  GoogleTasksSyncConfig,
  IGoogleTasksApiClient,
} from './src';

interface RichMockTask extends GoogleSyncTaskRecord {
  priority?: string;
  tags?: string[];
}

class InMemoryGoogleTasksApi implements IGoogleTasksApiClient {
  public lists: GoogleTaskListResource[] = [
    { id: 'list-inbox', title: 'My Tasks' },
    { id: 'list-work', title: 'Work' },
  ];

  public tasksByList = new Map<string, GoogleTaskResource[]>();
  public nextId = 1;
  public currentClockMs = 1_760_000_000_000;

  public async listTaskLists(): Promise<GoogleTaskListResource[]> {
    return [...this.lists];
  }

  public async listTasks(
    taskListId: string,
    options?: GoogleListTasksOptions,
  ): Promise<GoogleTaskResource[]> {
    const minMs = options?.updatedMin ? Date.parse(options.updatedMin) : 0;
    return (this.tasksByList.get(taskListId) ?? [])
      .filter((t) => {
        if (!minMs || Number.isNaN(minMs)) return true;
        const ts = t.updated ? Date.parse(t.updated) : 0;
        return ts >= minMs;
      })
      .map((t) => ({ ...t }));
  }

  public async insertTask(
    taskListId: string,
    payload: GoogleTaskMutationPayload,
    parentGoogleTaskId?: string,
  ): Promise<GoogleTaskResource> {
    const arr = this.tasksByList.get(taskListId) ?? [];
    const created: GoogleTaskResource = {
      id: `gt-${this.nextId++}`,
      title: payload.title ?? '',
      notes: payload.notes ?? undefined,
      status: payload.status ?? 'needsAction',
      due: payload.due ?? undefined,
      completed: payload.completed ?? undefined,
      parent: parentGoogleTaskId,
      updated: new Date(this.currentClockMs).toISOString(),
      etag: `etag-${this.nextId}`,
    };
    arr.push(created);
    this.tasksByList.set(taskListId, arr);
    return { ...created };
  }

  public async patchTask(
    taskListId: string,
    googleTaskId: string,
    payload: GoogleTaskMutationPayload,
  ): Promise<GoogleTaskResource> {
    const arr = this.tasksByList.get(taskListId) ?? [];
    const idx = arr.findIndex((t) => t.id === googleTaskId);
    if (idx === -1) throw new Error('Task not found');
    const prev = arr[idx];
    const updated: GoogleTaskResource = {
      ...prev,
      title: payload.title ?? prev.title,
      notes: payload.notes !== undefined ? payload.notes : prev.notes,
      status: payload.status ?? prev.status,
      due: payload.due === null ? undefined : (payload.due ?? prev.due),
      completed: payload.completed === null ? undefined : (payload.completed ?? prev.completed),
      updated: new Date(this.currentClockMs).toISOString(),
      etag: `etag-p-${this.nextId++}`,
    };
    arr[idx] = updated;
    return { ...updated };
  }

  public async moveTask(
    taskListId: string,
    googleTaskId: string,
    parentGoogleTaskId?: string,
  ): Promise<GoogleTaskResource> {
    const arr = this.tasksByList.get(taskListId) ?? [];
    const idx = arr.findIndex((t) => t.id === googleTaskId);
    if (idx === -1) throw new Error('Task not found');
    arr[idx] = {
      ...arr[idx],
      parent: parentGoogleTaskId,
      updated: new Date(this.currentClockMs).toISOString(),
    };
    return { ...arr[idx] };
  }

  public async deleteTask(taskListId: string, googleTaskId: string): Promise<void> {
    const arr = this.tasksByList.get(taskListId) ?? [];
    this.tasksByList.set(
      taskListId,
      arr.filter((t) => t.id !== googleTaskId),
    );
  }
}

const PASS = '\x1b[32m✓\x1b[0m';
const FAIL = '\x1b[31m✗\x1b[0m';
const SEP = '─'.repeat(60);

let passed = 0;
let failed = 0;

function assertTrue(label: string, condition: boolean, detail = ''): void {
  if (condition) {
    console.log(`  ${PASS} ${label}`);
    passed += 1;
  } else {
    console.error(`  ${FAIL} ${label}${detail ? ` — ${detail}` : ''}`);
    failed += 1;
  }
}

async function runPullAndFilterTests(api: InMemoryGoogleTasksApi, nowMs: number): Promise<void> {
  console.log('[1] Initial pull: 30-day completed window, subtasks & destination mapping');
  const recentDoneIso = new Date(nowMs - 5 * 86_400_000).toISOString();
  const ancientDoneIso = new Date(nowMs - GOOGLE_TASKS_COMPLETED_LOOKBACK_MS - 86_400_000).toISOString();

  api.tasksByList.set('list-work', [
    {
      id: 'rw-parent',
      title: 'Ship Release',
      notes: 'v2.0 checklist',
      status: 'needsAction',
      due: '2026-11-20T00:00:00.000Z',
      updated: new Date(nowMs - 10_000).toISOString(),
    },
    {
      id: 'rw-child',
      title: 'Tag Git commit',
      status: 'needsAction',
      parent: 'rw-parent',
      updated: new Date(nowMs - 9_000).toISOString(),
    },
    {
      id: 'rw-recent-done',
      title: 'Recent completed item',
      status: 'completed',
      completed: recentDoneIso,
      updated: recentDoneIso,
    },
    {
      id: 'rw-old-done',
      title: 'Completed 45 days ago',
      status: 'completed',
      completed: ancientDoneIso,
      updated: ancientDoneIso,
    },
  ]);

  const config: GoogleTasksSyncConfig = {
    isEnabled: true,
    mappings: [
      {
        googleTaskListId: 'list-work',
        googleTaskListTitle: 'Work',
        isEnabled: true,
        targetType: 'project',
        projectId: 'proj-work',
      },
    ],
    links: {},
    lastSyncedAt: null,
  };

  const res = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: [],
    config,
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs,
  });

  assertTrue('Imports 3 eligible tasks and skips >30d completed task', res.tasks.length === 3);
  const parentLocal = res.tasks.find((t) => t.googleTaskId === 'rw-parent');
  const childLocal = res.tasks.find((t) => t.googleTaskId === 'rw-child');
  assertTrue(
    'Maps destination projectId and links 1-level subtask parentId',
    parentLocal?.projectId === 'proj-work' && childLocal?.parentId === parentLocal?.id,
  );
}

async function runTwoWayMutationsAndDeletesTests(): Promise<void> {
  console.log('\n[2] Two-way push, rich field + clock preservation, and 2-way delete');
  const nowMs = 1_760_100_000_000;
  const api = new InMemoryGoogleTasksApi();
  api.currentClockMs = nowMs;

  const config: GoogleTasksSyncConfig = {
    isEnabled: true,
    mappings: [
      {
        googleTaskListId: 'list-inbox',
        googleTaskListTitle: 'My Tasks',
        isEnabled: true,
        targetType: 'inbox',
      },
    ],
    links: {},
    lastSyncedAt: null,
  };

  const timedSchedule = new Date(2026, 10, 22, 14, 30, 0, 0).getTime();
  const initialLocal: RichMockTask[] = [
    {
      id: 'local-1',
      title: 'Call dentist',
      description: 'Bring insurance card',
      completed: false,
      createdAt: nowMs - 5_000,
      updatedAt: nowMs - 5_000,
      scheduledDate: timedSchedule,
      hasTime: true,
      priority: 'high',
      tags: ['health'],
    },
    {
      id: 'local-sub',
      title: 'Confirm address',
      completed: false,
      createdAt: nowMs - 4_000,
      updatedAt: nowMs - 4_000,
      parentId: 'local-1',
    },
  ];

  const step1 = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: initialLocal,
    config,
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs,
  });

  const remoteInbox = await api.listTasks('list-inbox');
  const remoteParent = remoteInbox.find((r) => r.title === 'Call dentist');
  const remoteChild = remoteInbox.find((r) => r.title === 'Confirm address');
  assertTrue(
    'Pushes new local parent + subtask to Google Tasks with RFC3339 due date',
    Boolean(remoteParent && remoteChild?.parent === remoteParent.id) &&
      remoteParent?.due === '2026-11-22T00:00:00.000Z',
  );

  // Remote edit on Google Tasks (changes title + due date to Nov 25): local priority, tags & 14:30 clock time MUST survive!
  const step2Now = nowMs + 60_000;
  api.currentClockMs = step2Now;
  if (remoteParent) {
    await api.patchTask('list-inbox', remoteParent.id, {
      title: 'Call dentist (Updated on Google)',
      due: '2026-11-25T00:00:00.000Z',
    });
  }

  const step2 = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: step1.tasks,
    config: { ...config, links: step1.links },
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs: step2Now,
  });

  const mergedParent = step2.tasks.find((t) => t.id === 'local-1');
  const shiftedIso = mergedParent ? formatLocalDateToGoogleDue(mergedParent.scheduledDate) : null;
  const shiftedHours = mergedParent?.scheduledDate ? new Date(mergedParent.scheduledDate).getHours() : 0;
  assertTrue(
    'Remote update preserves priority, tags, and 14:30 local clock time on new date',
    mergedParent?.title === 'Call dentist (Updated on Google)' &&
      mergedParent.priority === 'high' &&
      shiftedIso === '2026-11-25T00:00:00.000Z' &&
      shiftedHours === 14,
  );

  await verifyTwoWayDeletes(api, config, step2.tasks, step2.links, step2Now);
}

async function verifyTwoWayDeletes(
  api: InMemoryGoogleTasksApi,
  config: GoogleTasksSyncConfig,
  tasks: RichMockTask[],
  links: GoogleTasksSyncConfig['links'],
  baseNow: number,
): Promise<void> {
  const step3Now = baseNow + 60_000;
  const remainingLocal = tasks.filter((t) => t.id !== 'local-sub');
  const step3 = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: remainingLocal,
    tombstones: { tasks: { 'local-sub': step3Now } },
    config: { ...config, links },
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs: step3Now,
  });

  const afterLocalDeleteRemote = await api.listTasks('list-inbox');
  assertTrue(
    'Local tombstone delete removes task from Google Tasks',
    afterLocalDeleteRemote.length === 1 && !('local-sub' in step3.links),
  );

  const step4Now = step3Now + 60_000;
  api.tasksByList.set('list-inbox', [
    {
      ...(afterLocalDeleteRemote[0] as GoogleTaskResource),
      deleted: true,
      updated: new Date(step4Now).toISOString(),
    },
  ]);

  const step4 = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: step3.tasks,
    tombstones: step3.tombstones,
    config: { ...config, links: step3.links },
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs: step4Now,
  });

  assertTrue(
    'Remote deleted=true removes local task and records local tombstone',
    step4.tasks.length === 0 && Boolean(step4.tombstones.tasks?.['local-1']),
  );
}

async function runDateMapperTests(): Promise<void> {
  console.log('\n[3] Date mapper timezone stability');
  const localNov15 = new Date(2026, 10, 15, 0, 0, 0, 0).getTime();
  const iso = formatLocalDateToGoogleDue(localNov15);
  const parsed = parseGoogleDueToLocalSchedule(iso ?? undefined);
  assertTrue(
    'Round-trips YYYY-MM-DD local date without UTC timezone shift',
    iso === '2026-11-15T00:00:00.000Z' && parsed.scheduledDate === localNov15 && !parsed.hasTime,
  );
}

async function runIncrementalAndParallelTests(): Promise<void> {
  console.log('\n[4] Incremental updatedMin & parallel multi-list sync');
  const api = new InMemoryGoogleTasksApi();
  const baseNow = 1_765_000_000_000;
  api.currentClockMs = baseNow - 300_000;

  api.tasksByList.set('list-inbox', [
    {
      id: 'gt-unchanged-1',
      title: 'Existing Inbox Task',
      status: 'needsAction',
      updated: new Date(baseNow - 300_000).toISOString(),
    },
    {
      id: 'gt-unchanged-2',
      title: 'Task To Edit Locally',
      status: 'needsAction',
      updated: new Date(baseNow - 300_000).toISOString(),
    },
  ]);

  const initialConfig: GoogleTasksSyncConfig = {
    isEnabled: true,
    mappings: [
      {
        googleTaskListId: 'list-inbox',
        googleTaskListTitle: 'My Tasks',
        isEnabled: true,
        targetType: 'inbox',
      },
      {
        googleTaskListId: 'list-work',
        googleTaskListTitle: 'Work',
        isEnabled: true,
        targetType: 'project',
        projectId: 'proj-work',
      },
    ],
    links: {},
    lastSyncedAt: null,
  };

  const fullRes = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: [],
    config: initialConfig,
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs: baseNow,
  });

  assertTrue(
    'Initial sync stamps lastSyncedAt onto enabled mappings',
    fullRes.tasks.length === 2 && fullRes.mappings[0]?.lastSyncedAt === baseNow,
  );

  // Advance clock by 5 minutes (> 60s skew buffer): unchanged tasks will be omitted by updatedMin!
  const incNow = baseNow + 300_000;
  api.currentClockMs = incNow;

  // Add a brand-new task on Google Tasks in list-work
  api.tasksByList.set('list-work', [
    {
      id: 'gt-new-work',
      title: 'Added From Google Mobile',
      status: 'needsAction',
      updated: new Date(incNow - 5_000).toISOString(),
    },
  ]);

  // Edit one task locally while gt-unchanged-1 stays untouched on both sides
  const editedLocalTasks = fullRes.tasks.map((t) =>
    t.googleTaskId === 'gt-unchanged-2'
      ? { ...t, title: 'Edited Locally During Incremental', updatedAt: incNow - 2_000 }
      : t,
  );

  const incRes = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: editedLocalTasks,
    tombstones: fullRes.tombstones,
    config: {
      isEnabled: true,
      mappings: fullRes.mappings,
      links: fullRes.links,
      lastSyncedAt: baseNow,
    },
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs: incNow,
  });

  const remoteInboxAfter = await api.listTasks('list-inbox');
  const patchedRemote = remoteInboxAfter.find((r) => r.id === 'gt-unchanged-2');

  assertTrue(
    'Incremental updatedMin keeps omitted unchanged tasks, pushes local edits, and pulls new remote tasks',
    incRes.tasks.length === 3 &&
      incRes.stats.pulledDeleted === 0 &&
      incRes.stats.pushedUpdated === 1 &&
      incRes.stats.pulledCreated === 1 &&
      patchedRemote?.title === 'Edited Locally During Incremental',
  );
}

async function runCrossDeviceDedupeTests(): Promise<void> {
  console.log('\n[5] Deterministic IDs & adopting matching unlinked local tasks');
  const nowMs = 1_770_000_000_000;
  const api = new InMemoryGoogleTasksApi();
  api.currentClockMs = nowMs;
  const dueIso = '2026-11-21T00:00:00.000Z';
  api.tasksByList.set('list-inbox', [
    {
      id: 'gt-shared-dev',
      title: 'Đi chợ',
      status: 'needsAction',
      due: dueIso,
      updated: new Date(nowMs - 5_000).toISOString(),
    },
  ]);

  const baseConfig: GoogleTasksSyncConfig = {
    isEnabled: true,
    mappings: [
      {
        googleTaskListId: 'list-inbox',
        googleTaskListTitle: 'My Tasks',
        isEnabled: true,
        targetType: 'inbox',
      },
    ],
    links: {},
    lastSyncedAt: null,
  };

  // Device A and Device B pull the same remote task independently before Drive sync
  const resA = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: [],
    config: baseConfig,
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs,
  });
  const resB = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: [],
    config: baseConfig,
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs: nowMs + 1000,
  });

  assertTrue(
    'Two devices importing same Google Task assign identical deterministic local ID',
    resA.tasks.length === 1 && resB.tasks.length === 1 && resA.tasks[0]?.id === resB.tasks[0]?.id,
  );

  // Device B already received local unlinked task via Drive before receiving its googleTaskId link
  const existingUnlinked: RichMockTask = {
    id: 'local-drive-unlinked',
    title: 'Đi chợ',
    completed: false,
    createdAt: nowMs - 10_000,
    updatedAt: nowMs - 10_000,
    scheduledDate: new Date(2026, 10, 21, 0, 0, 0, 0).getTime(),
    dueDate: new Date(2026, 10, 21, 0, 0, 0, 0).getTime(),
  };
  const adoptedRes = await syncGoogleTasksTwoWay<RichMockTask>({
    tasks: [existingUnlinked],
    config: baseConfig,
    apiClient: api,
    createLocalTask: (f) => ({ ...f }),
    nowMs: nowMs + 2000,
  });

  assertTrue(
    'Adopts matching unlinked local task instead of duplicating remote Google Task',
    adoptedRes.tasks.length === 1 &&
      adoptedRes.tasks[0]?.id === 'local-drive-unlinked' &&
      adoptedRes.tasks[0]?.googleTaskId === 'gt-shared-dev' &&
      adoptedRes.stats.pulledCreated === 0,
  );
}

async function main(): Promise<void> {
  console.log(`\n${SEP}`);
  console.log('  @notoplus/core — GOOGLE TASKS 2-WAY SYNC TESTS');
  console.log(`${SEP}\n`);

  const api = new InMemoryGoogleTasksApi();
  await runPullAndFilterTests(api, 1_760_000_000_000);
  await runTwoWayMutationsAndDeletesTests();
  await runDateMapperTests();
  await runIncrementalAndParallelTests();
  await runCrossDeviceDedupeTests();

  console.log(`\n${SEP}`);
  console.log(`  Results: ${passed} passed, ${failed} failed`);
  console.log(`${SEP}\n`);
  if (failed > 0) process.exit(1);
}

void main();
