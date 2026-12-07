export type {
  BlockNoteBlock,
  BlockNoteInlineCustom,
  BlockNoteInlineLink,
  BlockNoteInlineNode,
  BlockNoteInlineText,
  BlockNoteStyles,
  DiaryIndexData,
  DiaryLocation,
  DiaryMetadata,
  FileNode,
  FolderMeta,
  IVaultStorageAdapter,
  IndexData,
  LinksEntry,
  LinksIndex,
  MobileBlockItem,
  MobileBlockKind,
  NoteHeadingOutline,
  NoteMetadata,
  Notebook,
  VaultEntryStat,
  VaultLocationInfo,
} from './types';

export {
  extractInlinePlainText,
  parseMarkupToInlineNodes,
  serializeInlineNodesToMarkup,
} from './utils/blockNoteInline';

export {
  blockNoteToMobileBlocks,
  countWordsAndChars,
  createEmptyBlockNoteParagraph,
  createEmptyMobileBlock,
  extractInlineTagsFromBlocks,
  extractOutgoingLinksFromBlocks,
  extractOutlineHeadings,
  extractPlainTextFromBlocks,
  mobileBlocksToBlockNote,
} from './utils/blockNoteCodec';

export {
  VAULT_PATHS,
  buildFolderTreeFromWorkspaceEntries,
  extractNoteIdFromFileName,
  getDiaryRelativePath,
  getNoteRelativePath,
  normalizeVaultPath,
  reconcileIndexWithWorkspace,
  removeNoteFromLinksIndex,
  updateLinksIndexForNote,
  type ReconcileResult,
} from './utils/vaultReconciler';

export {
  normalizeSearchText,
  searchVaultNotes,
  type NoteSearchHit,
} from './utils/notesSearch';

export {
  computeKnowledgeGraph,
  type GraphBuildOptions,
  type GraphEdge,
  type GraphNode,
  type KnowledgeGraphData,
} from './utils/graphLayout';

export {
  getVaultStorageAdapter,
  hasVaultStorageAdapter,
  registerVaultStorageAdapter,
} from './store/vaultAdapterRegistry';

export { useNotesStore, type NotesStoreState } from './store/useNotesStore';
export { useDiaryStore, type DiaryStoreState } from './store/useDiaryStore';
