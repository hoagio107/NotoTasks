/**
 * Sync Reconciler, DriveSyncManager & WidgetStore unit tests
 * Run: pnpm --filter @notoplus/core test
 */

import {
  DriveSyncManager,
  normalizeAppLocale,
  reconcileTasksSyncData,
  resolveIntlLocale,
  TOMBSTONE_TTL_MS,
  useWidgetStore,
} from './src';
import type { CanonicalSyncPayload, SyncEntityRecord } from './src';

interface MockTask extends SyncEntityRecord {
  id: string;
  title: string;
  updatedAt: number;
  createdAt: number;
  order?: number;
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

function runGoogleLinkDedupeTests(now: number): void {
  console.log('\n[6] Cross-device Google link deduplication & link preservation');
  const dupDeviceA: CanonicalSyncPayload<MockTask> = {
    tasks: [
      {
        id: 'dup-a',
        title: 'Kiểm soát đơn',
        createdAt: 1000,
        updatedAt: 2000,
        googleTaskId: 'g-shared-1',
        googleTaskListId: 'list-1',
      },
      {
        id: 'offline-edited',
        title: 'Đi chợ (edited)',
        createdAt: 1000,
        updatedAt: 6000,
      },
    ],
    projects: [],
    updatedAt: 6000,
  };
  const dupDeviceB: CanonicalSyncPayload<MockTask> = {
    tasks: [
      {
        id: 'dup-b',
        title: 'Kiểm soát đơn',
        createdAt: 1000,
        updatedAt: 3000,
        googleTaskId: 'g-shared-1',
        googleTaskListId: 'list-1',
      },
      {
        id: 'child-1',
        title: 'Subtask of dup-a',
        createdAt: 1100,
        updatedAt: 1100,
        parentId: 'dup-a',
      },
      {
        id: 'offline-edited',
        title: 'Đi chợ',
        createdAt: 1000,
        updatedAt: 4000,
        googleTaskId: 'g-go-1',
        googleTaskListId: 'list-1',
      },
    ],
    projects: [],
    updatedAt: 4000,
  };

  const dedupAB = reconcileTasksSyncData(dupDeviceA, dupDeviceB, now);
  const dedupBA = reconcileTasksSyncData(dupDeviceB, dupDeviceA, now);
  const survivingShared = dedupAB.merged.tasks.filter((t) => t.googleTaskId === 'g-shared-1');
  const preservedLinkTask = dedupAB.merged.tasks.find((t) => t.id === 'offline-edited');
  const remappedChild = dedupAB.merged.tasks.find((t) => t.id === 'child-1');

  assertTrue(
    'Collapses duplicate (listId, googleTaskId) tasks from two devices into 1 & tombstones loser',
    survivingShared.length === 1 &&
      survivingShared[0]?.id === 'dup-b' &&
      dedupAB.merged.tombstones.tasks['dup-a'] === now,
  );
  assertTrue(
    'Remaps parentId from dropped duplicate ID to surviving winner ID',
    remappedChild?.parentId === 'dup-b',
  );
  assertTrue(
    'Preserves googleTaskId link when newer offline edit merges with linked copy',
    preservedLinkTask?.title === 'Đi chợ (edited)' && preservedLinkTask?.googleTaskId === 'g-go-1',
  );
  assertTrue(
    'Deduplication remains strictly commutative (AB === BA)',
    JSON.stringify(dedupAB.merged) === JSON.stringify(dedupBA.merged),
  );
}

async function runTests(): Promise<void> {
  console.log(`\n${SEP}`);
  console.log('  @notoplus/core — SYNC RECONCILER & CORE CONTRACT TESTS');
  console.log(`${SEP}\n`);

  const now = 1_750_000_000_000;

  // 1. Concurrent disjoint creations on Device A and Device B
  console.log('[1] Concurrent creation & per-entity LWW merge');
  const deviceA: CanonicalSyncPayload<MockTask> = {
    tasks: [
      { id: 't-shared', title: 'Edited on A (newer)', createdAt: 1000, updatedAt: 5000 },
      { id: 't-only-a', title: 'Created offline on A', createdAt: 2000, updatedAt: 2000 },
    ],
    projects: [{ id: 'p-1', createdAt: 1000, updatedAt: 3000 }],
    tags: [{ id: 'tag-a', createdAt: 1000, updatedAt: 1000 }],
    updatedAt: 5000,
  };

  const deviceB: CanonicalSyncPayload<MockTask> = {
    tasks: [
      { id: 't-shared', title: 'Old on B', createdAt: 1000, updatedAt: 3000 },
      { id: 't-only-b', title: 'Created offline on B', createdAt: 2500, updatedAt: 2500 },
    ],
    projects: [{ id: 'p-1', createdAt: 1000, updatedAt: 4000 }],
    tags: [{ id: 'tag-b', createdAt: 1200, updatedAt: 1200 }],
    updatedAt: 4000,
  };

  const ab = reconcileTasksSyncData(deviceA, deviceB, now);
  const ba = reconcileTasksSyncData(deviceB, deviceA, now);

  assertTrue('Merges all 3 distinct tasks without data loss', ab.merged.tasks.length === 3);
  assertTrue(
    'Picks newer updatedAt version for shared task',
    ab.merged.tasks.find((t) => t.id === 't-shared')?.title === 'Edited on A (newer)',
  );
  assertTrue('Merges tags from both devices', ab.merged.tags.length === 2);
  assertTrue(
    'Commutative: reconcile(A, B) === reconcile(B, A)',
    JSON.stringify(ab.merged) === JSON.stringify(ba.merged),
  );
  assertTrue('Flags both local and remote as needing update', ab.shouldSaveLocal && ab.shouldPushRemote);

  // 2. Idempotence when already converged
  console.log('\n[2] Idempotence & zero-write convergence');
  const converged = reconcileTasksSyncData(ab.merged, ab.merged, now + 1000);
  assertTrue('shouldSaveLocal is false when identical', !converged.shouldSaveLocal);
  assertTrue('shouldPushRemote is false when identical', !converged.shouldPushRemote);

  // 3. Tombstones prevent resurrection of deleted items, while newer edit beats older tombstone
  console.log('\n[3] Tombstones & TTL pruning');
  const withTombstonesLocal: CanonicalSyncPayload<MockTask> = {
    tasks: [{ id: 't-reborn', title: 'Edited after delete', createdAt: 1000, updatedAt: now - 100 }],
    projects: [],
    tombstones: {
      tasks: {
        't-deleted': now - 500,
        't-expired': now - TOMBSTONE_TTL_MS - 10_000,
      },
    },
  };
  const staleRemote: CanonicalSyncPayload<MockTask> = {
    tasks: [
      { id: 't-deleted', title: 'Zombie from remote', createdAt: 1000, updatedAt: now - 1000 },
      { id: 't-reborn', title: 'Old copy', createdAt: 1000, updatedAt: now - 5000 },
    ],
    projects: [],
    tombstones: {
      tasks: {
        't-reborn': now - 1000,
      },
    },
  };

  const tombResult = reconcileTasksSyncData(withTombstonesLocal, staleRemote, now);
  assertTrue(
    'Blocks zombie resurrection when tombstone >= remote.updatedAt',
    !tombResult.merged.tasks.some((t) => t.id === 't-deleted'),
  );
  assertTrue(
    'Allows newer edit (updatedAt > deletedAt) and clears stale tombstone',
    tombResult.merged.tasks.some((t) => t.id === 't-reborn') &&
      tombResult.merged.tombstones.tasks['t-reborn'] === undefined,
  );
  assertTrue(
    'Prunes tombstones older than 90-day TTL',
    tombResult.merged.tombstones.tasks['t-expired'] === undefined,
  );

  // 4. DriveSyncManager automatic 401 token refresh
  console.log('\n[4] DriveSyncManager auto-refresh on 401');
  const originalFetch = globalThis.fetch;
  let fetchCalls = 0;
  let refreshCalls = 0;
  globalThis.fetch = (async (_input: unknown, init?: RequestInit): Promise<Response> => {
    fetchCalls += 1;
    const auth = (init?.headers as Record<string, string> | undefined)?.Authorization;
    if (auth === 'Bearer expired-token') {
      return new Response('Unauthorized', { status: 401, statusText: 'Unauthorized' });
    }
    return new Response(
      JSON.stringify({ files: [{ id: 'drive-file-1', name: 'notoplus_data.json' }] }),
      { status: 200, headers: { 'Content-Type': 'application/json' } },
    );
  }) as typeof fetch;

  try {
    const manager = new DriveSyncManager();
    manager.setAccessToken('expired-token');
    manager.setTokenProvider(async (shouldForceRefresh) => {
      if (shouldForceRefresh) {
        refreshCalls += 1;
        return 'fresh-token';
      }
      return 'expired-token';
    });
    const fileId = await manager.getFileId();
    assertTrue('Refreshes token on 401 and succeeds cleanly', fileId === 'drive-file-1');
    assertTrue('Invoked tokenProvider(true) once and retried fetch once', refreshCalls === 1 && fetchCalls === 2);
  } finally {
    globalThis.fetch = originalFetch;
  }

  // 5. WidgetStore legacy sortBy normalization & deletion
  console.log('\n[5] WidgetStore normalization & locale helpers');
  useWidgetStore.getState().updateWidgetConfig('w-1', { opacity: 90 });
  assertTrue(
    'Default widget sortBy normalized to "default"',
    useWidgetStore.getState().widgets['w-1']?.sortBy === 'default',
  );
  useWidgetStore.getState().removeWidgetConfig('w-1');
  assertTrue('Widget removal deletes entry and updates timestamp', !useWidgetStore.getState().widgets['w-1']);
  assertTrue(
    'Locale helpers normalize vi/en cleanly',
    normalizeAppLocale('en-US') === 'en' &&
      normalizeAppLocale('vi') === 'vi' &&
      resolveIntlLocale('en') === 'en-US',
  );

  runGoogleLinkDedupeTests(now);

  console.log(`\n${SEP}`);
  console.log(`🎉  Results: ${passed}/${passed + failed} passed  |  ${failed} failed`);
  console.log(`${SEP}\n`);

  if (failed > 0) {
    process.exit(1);
  }
}

void runTests();

