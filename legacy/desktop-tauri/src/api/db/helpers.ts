/**
 * db/helpers.ts
 *
 * Shared internal utilities used by all db domain slices.
 */
export {
  atomicWriteTextFile,
  exists,
  generateThumbnail,
  getAccountPrefix,
  getActiveAccountSyncDir,
  getDbKey,
  idb,
} from './fsPrimitives';
export {
  ensureDbDirs,
  invalidateDbDirsCache,
  type DbDirs,
} from './dbDirs';
