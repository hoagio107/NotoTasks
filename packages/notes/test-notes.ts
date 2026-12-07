import {
  VAULT_PATHS,
  blockNoteToMobileBlocks,
  computeKnowledgeGraph,
  extractInlineTagsFromBlocks,
  extractOutgoingLinksFromBlocks,
  extractOutlineHeadings,
  mobileBlocksToBlockNote,
  registerVaultStorageAdapter,
  searchVaultNotes,
  useDiaryStore,
  useNotesStore,
  type BlockNoteBlock,
  type IVaultStorageAdapter,
  type VaultEntryStat,
} from './src';

let passed = 0;
let failed = 0;

function assert(condition: boolean, label: string, detail?: string): void {
  if (condition) {
    console.log(`  ✓ ${label}`);
    passed += 1;
  } else {
    console.error(`  ✗ FAIL: ${label}${detail ? ` (${detail})` : ''}`);
    failed += 1;
  }
}

function createInMemoryVaultAdapter(): IVaultStorageAdapter & { files: Map<string, string>; dirs: Set<string> } {
  const files = new Map<string, string>();
  const dirs = new Set<string>(['Workspace', '.localnote', 'diary', 'attachments', 'templates']);

  return {
    files,
    dirs,
    async getVaultInfo() {
      return { uri: 'mem://vault', displayName: 'MemoryVault', isExternalSaf: false };
    },
    async pickExternalVault() {
      return { uri: 'content://saf/vault', displayName: 'FolderSyncVault', isExternalSaf: true };
    },
    async resetToInternalVault() {
      return { uri: 'mem://vault', displayName: 'MemoryVault', isExternalSaf: false };
    },
    async ensureStructure() {
      dirs.add('Workspace');
      dirs.add('.localnote');
      dirs.add('diary');
      dirs.add('attachments');
    },
    async readText(relPath) {
      return files.get(relPath) ?? null;
    },
    async writeText(relPath, content) {
      files.set(relPath, content);
    },
    async deleteEntry(relPath, isDir) {
      if (isDir) {
        dirs.delete(relPath);
        for (const key of Array.from(files.keys())) {
          if (key.startsWith(`${relPath}/`)) files.delete(key);
        }
      } else {
        files.delete(relPath);
      }
    },
    async createDir(relPath) {
      dirs.add(relPath);
    },
    async moveEntry(fromRelPath, toRelPath) {
      const content = files.get(fromRelPath);
      if (content !== undefined) {
        files.delete(fromRelPath);
        files.set(toRelPath, content);
      }
    },
    async listWorkspaceEntries(): Promise<VaultEntryStat[]> {
      const out: VaultEntryStat[] = [];
      for (const dir of dirs) {
        if (dir.startsWith('Workspace/')) {
          const rel = dir.slice('Workspace/'.length);
          const name = rel.split('/').pop() ?? rel;
          out.push({ name, relPath: rel, isDir: true, mtimeMs: Date.now(), size: 0 });
        }
      }
      for (const [key, val] of files.entries()) {
        if (key.startsWith('Workspace/')) {
          const rel = key.slice('Workspace/'.length);
          const name = rel.split('/').pop() ?? rel;
          out.push({ name, relPath: rel, isDir: false, mtimeMs: Date.now(), size: val.length });
        }
      }
      return out;
    },
    async importAttachment(_sourceUri, suggestedName) {
      return `attachments/${suggestedName}`;
    },
    async resolveAttachmentUri(relPath) {
      return `file:///vault/${relPath}`;
    },
  };
}

function testLosslessCodec(): void {
  const sampleBlocks: BlockNoteBlock[] = [
    {
      id: 'h1',
      type: 'heading',
      props: { level: 1, textAlignment: 'left' },
      content: [{ type: 'text', text: 'Kiến thức Hệ thống', styles: {} }],
      children: [],
    },
    {
      id: 'p1',
      type: 'paragraph',
      props: {},
      content: [
        { type: 'text', text: 'Liên kết tới ', styles: {} },
        { type: 'wikiLink', props: { noteId: 'note-b', title: 'Ghi chú B' } },
        { type: 'text', text: ' ', styles: {} },
        { type: 'hashtag', props: { tag: 'obsidian' } },
      ],
      children: [
        {
          id: 'c1',
          type: 'checkListItem',
          props: { checked: true },
          content: [{ type: 'text', text: 'Việc con đã tick', styles: { bold: true } }],
          children: [],
        },
      ],
    },
    {
      id: 'wb1',
      type: 'whiteboard',
      props: { snapshot: '{"shapes":{"s1":"rect"}}' },
      children: [],
    },
    {
      id: 'math1',
      type: 'math',
      props: { latex: 'E = mc^2' },
      children: [],
    },
  ];

  const mobileItems = blockNoteToMobileBlocks(sampleBlocks);
  assert(mobileItems.length === 5, 'Flattens nested BlockNote blocks into 5 mobile rows', String(mobileItems.length));
  assert(mobileItems[2].indentLevel === 1 && mobileItems[2].isChecked === true, 'Preserves nested indentLevel & checked state');
  assert(mobileItems[3].kind === 'preserved' && mobileItems[3].preservedType === 'whiteboard', 'Preserves Desktop whiteboard block verbatim');
  assert(mobileItems[4].kind === 'preserved' && mobileItems[4].preservedSummary === 'E = mc^2', 'Summarizes Desktop math block');

  const edited = mobileItems.map((item) =>
    item.id === 'p1'
      ? { ...item, text: 'Xem **chi tiết** [[Ghi chú B|note-b]] #kienthuc', isDirty: true }
      : item,
  );
  const roundTripped = mobileBlocksToBlockNote(edited);
  assert(roundTripped.length === 4, 'Reconstructs 4 top-level blocks with nested child restored', String(roundTripped.length));
  assert(roundTripped[1].children?.length === 1, 'Restores nested child block under parent');
  assert(
    roundTripped[2].type === 'whiteboard' && roundTripped[2].props?.snapshot === '{"shapes":{"s1":"rect"}}',
    'Preserves Desktop whiteboard JSON snapshot 100% losslessly',
  );
  assert(
    roundTripped[3].type === 'math' && roundTripped[3].props?.latex === 'E = mc^2',
    'Preserves Desktop math LaTeX block 100% losslessly',
  );

  const outgoing = extractOutgoingLinksFromBlocks(roundTripped);
  assert(outgoing.length === 1 && outgoing[0] === 'note-b', 'Extracts outgoing [[wikiLink]] noteId');
  const tags = extractInlineTagsFromBlocks(roundTripped);
  assert(tags.includes('kienthuc'), 'Extracts inline #kienthuc hashtag');
  const outline = extractOutlineHeadings(roundTripped);
  assert(outline.length === 1 && outline[0].text === 'Kiến thức Hệ thống', 'Extracts H1 outline heading');
}

async function testFolderSyncStoreAndDiary(): Promise<void> {
  const adapter = createInMemoryVaultAdapter();
  adapter.files.set(
    'Workspace/Projects/note-pc-orphan.json',
    JSON.stringify([
      {
        id: 'b1',
        type: 'heading',
        props: { level: 1 },
        content: [{ type: 'text', text: 'Tài liệu từ PC FolderSync', styles: {} }],
        children: [],
      },
    ]),
  );
  adapter.dirs.add('Workspace/Projects');
  registerVaultStorageAdapter(adapter);

  await useNotesStore.getState().initVault();
  const stateAfterInit = useNotesStore.getState();
  assert(
    stateAfterInit.notes.some((n) => n.id === 'pc-orphan' && n.notebookId === 'Projects'),
    'Reconciler discovers orphan FolderSync note from PC inside subfolder',
  );

  const created = await useNotesStore.getState().createNote('Projects', 'Ghi chú Mobile');
  await useNotesStore.getState().saveActiveNoteBlocks([
    {
      id: 'm1',
      kind: 'paragraph',
      text: 'Tham khảo [[Tài liệu từ PC FolderSync|pc-orphan]] #sync',
      inlineNodes: [],
      indentLevel: 0,
      isDirty: true,
    },
  ]);

  const afterSave = useNotesStore.getState();
  assert(
    afterSave.linksIndex['pc-orphan']?.incoming.includes(created.id),
    'Updates incoming backlinks in .localnote/links.json automatically',
  );
  assert(
    adapter.files.has(VAULT_PATHS.LINKS_JSON) && adapter.files.has(VAULT_PATHS.INDEX_JSON),
    'Persists Desktop-compatible index.json and links.json',
  );

  await useNotesStore.getState().ensureSearchPlainTextLoaded();
  const hits = searchVaultNotes(useNotesStore.getState().notes, useNotesStore.getState().plainTextById, 'tai lieu pc');
  assert(hits.length >= 1 && hits[0].note.id === 'pc-orphan', 'Vietnamese diacritic-insensitive search matches PC note');

  const graph = computeKnowledgeGraph(afterSave.notes, afterSave.linksIndex, {
    width: 360,
    height: 360,
    focusNoteId: created.id,
  });
  assert(graph.nodes.length === 2 && graph.edges.length === 1, 'Local knowledge graph builds 2 connected nodes & 1 edge');

  await useDiaryStore.getState().loadDiaries();
  const diary = await useDiaryStore.getState().createDiary({
    title: 'Ngày hoàn thành Knowledge Base',
    emotion: 'happy',
    weather: 'sunny',
    tags: ['dev'],
  });
  await useDiaryStore.getState().saveActiveDiaryBlocks([
    { id: 'd1', kind: 'paragraph', text: 'Đồng bộ FolderSync mượt mà', inlineNodes: [], indentLevel: 0, isDirty: true },
  ]);
  assert(
    adapter.files.has(VAULT_PATHS.DIARY_INDEX_JSON) && adapter.files.has(`diary/${diary.id}.json`),
    'Persists Desktop-compatible diary-index.json and diary/<id>.json',
  );
}

async function runTests(): Promise<void> {
  console.log('────────────────────────────────────────────────────────────');
  console.log('  @notoplus/notes — LOSSLESS BLOCKNOTE + FOLDERSYNC TESTS');
  console.log('────────────────────────────────────────────────────────────\n');
  testLosslessCodec();
  await testFolderSyncStoreAndDiary();

  console.log(`\n────────────────────────────────────────────────────────────`);
  console.log(`🎉  Results: ${passed}/${passed + failed} passed  |  ${failed} failed`);
  console.log(`────────────────────────────────────────────────────────────\n`);
  if (failed > 0) process.exit(1);
}

void runTests();
