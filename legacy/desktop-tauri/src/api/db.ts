/**
 * db.ts — Public API entry point
 *
 * This file is maintained for backward compatibility.
 * All implementation has been moved to the db/ subdirectory:
 *
 *   src/api/db/
 *   ├── index.ts       — Barrel: composes db object from slices, re-exports types
 *   ├── types.ts       — All shared TypeScript interfaces
 *   ├── helpers.ts     — Shared internal utilities (atomicWriteTextFile, exists, ensureDbDirs)
 *   ├── notes.ts       — Notes, index, links, folders, tab groups
 *   ├── templates.ts   — Note templates
 *   ├── fonts.ts       — Custom fonts
 *   ├── media.ts       — Media files and attachments
 *   ├── backups.ts     — Workspace backups
 *   ├── settings.ts    — App settings and custom assets
 *   └── diary.ts       — Diary entries
 */
export * from './db/index';
