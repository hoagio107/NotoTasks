/**
 * db/index.ts
 *
 * Public barrel for the database layer.
 *
 * Composes the `db` object from domain slices and re-exports all types
 * so external consumers continue importing from `@/api/db` without change.
 *
 * Domain slices:
 *   - notes     → core notes, index, links, folders, tab groups
 *   - templates → note templates
 *   - fonts     → custom fonts
 *   - media     → asset library + attachments
 *   - backups   → workspace backups
 *   - settings  → app settings + custom assets
 *   - diary     → diary entries
 */

// Re-export all public types
export type {
  NoteMetadata,
  DiaryLocation,
  DiaryMetadata,
  DiaryIndexData,
  MediaFile,
  FileNode,
  Notebook,
  AppTab,
  SavedTabGroup,
  IndexData,
  LinksEntry,
  LinksIndex,
} from './types';

// Re-export ensureDbDirs & invalidateDbDirsCache (used externally by stores & hooks)
export { ensureDbDirs, invalidateDbDirsCache } from './helpers';

// Import slices
import { notesSlice } from './notes';
import { templatesSlice } from './templates';
import { fontsSlice } from './fonts';
import { mediaSlice } from './media';
import { backupsSlice } from './backups';
import { settingsSlice } from './settings';
import { diarySlice } from './diary';

/**
 * The unified database API.
 * All method calls remain identical to the original monolithic db object.
 */
export const db = {
  ...notesSlice,
  ...templatesSlice,
  ...fontsSlice,
  ...mediaSlice,
  ...backupsSlice,
  ...settingsSlice,
  ...diarySlice,
};
