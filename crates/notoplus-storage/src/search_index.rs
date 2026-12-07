use crate::error::StorageResult;
use crate::notes_fs::load_all_vault_documents;
use notoplus_domain::models::{BacklinkRef, NoteDocument, SearchHit};
use rusqlite::{Connection, params};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Strips Latin/Vietnamese combining marks and normalizes `đ/Đ -> d` for accent-insensitive search.
#[must_use]
pub fn normalize_search_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let base = strip_vietnamese_diacritic(ch);
        for lower in base.to_lowercase() {
            out.push(lower);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

const fn strip_vietnamese_diacritic(ch: char) -> char {
    match ch {
        'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ'
        | 'ẫ' | 'ậ' | 'À' | 'Á' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ằ' | 'Ắ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â'
        | 'Ầ' | 'Ấ' | 'Ẩ' | 'Ẫ' | 'Ậ' => 'a',
        'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' | 'È' | 'É' | 'Ẻ' | 'Ẽ'
        | 'Ẹ' | 'Ê' | 'Ề' | 'Ế' | 'Ể' | 'Ễ' | 'Ệ' => 'e',
        'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' | 'Ì' | 'Í' | 'Ỉ' | 'Ĩ' | 'Ị' => 'i',
        'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở'
        | 'ỡ' | 'ợ' | 'Ò' | 'Ó' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ồ' | 'Ố' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ'
        | 'Ờ' | 'Ớ' | 'Ở' | 'Ỡ' | 'Ợ' => 'o',
        'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' | 'Ù' | 'Ú' | 'Ủ' | 'Ũ'
        | 'Ụ' | 'Ư' | 'Ừ' | 'Ứ' | 'Ử' | 'Ữ' | 'Ự' => 'u',
        'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' | 'Ỳ' | 'Ý' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'y',
        'đ' | 'Đ' => 'd',
        _ => ch,
    }
}

fn build_fts_query(raw_query: &str) -> Option<String> {
    let norm = normalize_search_text(raw_query);
    let tokens: Vec<String> = norm
        .split_whitespace()
        .map(|tok| {
            let safe: String = tok
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            safe
        })
        .filter(|s| !s.is_empty())
        .map(|s| format!("\"{s}\"*"))
        .collect();
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" AND "))
    }
}

fn make_snippet(body: &str, query: &str) -> String {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let q_norm = normalize_search_text(query);
    if !q_norm.is_empty() {
        for line in trimmed.lines() {
            let clean_line = line.trim();
            if !clean_line.is_empty() && normalize_search_text(clean_line).contains(&q_norm) {
                return truncate_chars(clean_line, 110);
            }
        }
    }
    truncate_chars(trimmed, 110)
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}...")
    } else {
        head
    }
}

/// Embedded SQLite FTS5 + Backlinks + Tags index for a `NotoPlus` Local Vault.
pub struct VaultSearchIndex {
    conn: Connection,
}

impl VaultSearchIndex {
    /// Opens (or creates) the FTS5 index database inside `<vault_dir>/.localnote/search_index.sqlite`.
    ///
    /// # Errors
    /// Returns `StorageError::Sqlite` or `StorageError::Io` if initialization fails.
    pub fn open_for_vault(vault_dir: &Path) -> StorageResult<Self> {
        let localnote_dir = vault_dir.join(".localnote");
        std::fs::create_dir_all(&localnote_dir).map_err(|source| {
            crate::error::StorageError::Io {
                path: localnote_dir.display().to_string(),
                source,
            }
        })?;
        let db_path = localnote_dir.join("search_index.sqlite");
        let conn = Connection::open(db_path)?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    /// Opens an in-memory SQLite FTS5 index (ideal for fast isolated unit tests).
    ///
    /// # Errors
    /// Returns `StorageError::Sqlite` if SQLite schema creation fails.
    pub fn open_in_memory() -> StorageResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> StorageResult<()> {
        self.conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA busy_timeout = 3000;
             CREATE TABLE IF NOT EXISTS indexed_notes (
                 note_id TEXT PRIMARY KEY,
                 title TEXT NOT NULL,
                 folder TEXT NOT NULL,
                 updated_at INTEGER NOT NULL,
                 rel_path TEXT NOT NULL,
                 body_preview TEXT NOT NULL,
                 content_sig TEXT NOT NULL DEFAULT ''
             );
             CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
                 note_id UNINDEXED,
                 title_raw,
                 title_norm,
                 tags_norm,
                 body_raw,
                 body_norm,
                 folder_norm,
                 tokenize='unicode61'
             );
             CREATE TABLE IF NOT EXISTS note_backlinks (
                 source_id TEXT NOT NULL,
                 target_key TEXT NOT NULL,
                 target_title TEXT NOT NULL,
                 raw_link TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_backlinks_target ON note_backlinks(target_key);
             CREATE INDEX IF NOT EXISTS idx_backlinks_source ON note_backlinks(source_id);
             CREATE TABLE IF NOT EXISTS note_tags (
                 note_id TEXT NOT NULL,
                 tag TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_tags_tag ON note_tags(tag);",
        )?;
        self.ensure_content_sig_column()?;
        Ok(())
    }

    fn ensure_content_sig_column(&self) -> StorageResult<()> {
        let mut stmt = self.conn.prepare("PRAGMA table_info(indexed_notes)")?;
        let cols: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?;
        if !cols.iter().any(|c| c == "content_sig") {
            self.conn.execute(
                "ALTER TABLE indexed_notes ADD COLUMN content_sig TEXT NOT NULL DEFAULT ''",
                [],
            )?;
        }
        Ok(())
    }

    /// Incrementally syncs all live non-trashed notes from `vault_dir` into SQLite FTS5 + backlinks.
    /// Returns the number of added, updated, or deleted note records.
    ///
    /// # Errors
    /// Returns `StorageError` if reading notes or executing SQLite transactions fails.
    pub fn sync_vault(&mut self, vault_dir: &Path) -> StorageResult<usize> {
        let docs = load_all_vault_documents(vault_dir)?;
        self.sync_documents(&docs)
    }

    /// Incrementally syncs an explicit slice of `NoteDocument` records into the SQLite index.
    ///
    /// # Errors
    /// Returns `StorageError::Sqlite` if querying or updating SQLite tables fails.
    pub fn sync_documents(&mut self, docs: &[NoteDocument]) -> StorageResult<usize> {
        let mut existing_versions: HashMap<String, (i64, String, String)> = HashMap::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT note_id, updated_at, rel_path, content_sig FROM indexed_notes")?;
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })?;
            for row in rows {
                let (id, updated_at, rel, sig) = row?;
                existing_versions.insert(id, (updated_at, rel, sig));
            }
        }

        let live_docs: Vec<&NoteDocument> = docs
            .iter()
            .filter(|d| !d.meta.is_trashed.unwrap_or(false) && !d.meta.is_template.unwrap_or(false))
            .collect();
        let live_ids: HashSet<&str> = live_docs.iter().map(|d| d.meta.id.as_str()).collect();

        let tx = self.conn.transaction()?;
        let mut changed = 0_usize;

        for old_id in existing_versions.keys() {
            if !live_ids.contains(old_id.as_str()) {
                delete_note_rows(&tx, old_id)?;
                changed += 1;
            }
        }

        for doc in live_docs {
            let sig = compute_doc_content_sig(doc);
            let needs_upsert =
                existing_versions
                    .get(&doc.meta.id)
                    .is_none_or(|(ts, rel, old_sig)| {
                        *ts != doc.meta.updated_at || *rel != doc.meta.rel_path || *old_sig != sig
                    });
            if needs_upsert {
                delete_note_rows(&tx, &doc.meta.id)?;
                insert_note_rows(&tx, doc, &sig)?;
                changed += 1;
            }
        }

        tx.commit()?;
        Ok(changed)
    }

    /// Searches indexed notes using FTS5 prefix & accent-insensitive matching.
    ///
    /// # Errors
    /// Returns `StorageError::Sqlite` if executing the FTS5 query fails.
    pub fn search(&self, raw_query: &str, limit: usize) -> StorageResult<Vec<SearchHit>> {
        let limit_i64 = i64::try_from(limit.clamp(1, 200)).unwrap_or(40);
        let Some(fts_query) = build_fts_query(raw_query) else {
            let mut stmt = self.conn.prepare(
                "SELECT note_id, title, folder, body_preview, updated_at
                 FROM indexed_notes ORDER BY updated_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit_i64], |row| {
                Ok(SearchHit {
                    note_id: row.get(0)?,
                    title: row.get(1)?,
                    folder: row.get(2)?,
                    score: 1.0,
                    snippet: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?;
            return rows.collect::<Result<Vec<_>, _>>().map_err(Into::into);
        };

        let mut stmt = self.conn.prepare(
            "SELECT n.note_id, n.title, n.folder, n.body_preview, n.updated_at,
                    bm25(notes_fts, 0.0, 12.0, 10.0, 6.0, 2.0, 1.5, 2.0) AS rank,
                    snippet(notes_fts, 4, '', '', '...', 24) AS raw_snip,
                    snippet(notes_fts, 5, '', '', '...', 24) AS norm_snip
             FROM notes_fts
             JOIN indexed_notes n ON n.note_id = notes_fts.note_id
             WHERE notes_fts MATCH ?1
             ORDER BY rank ASC, n.updated_at DESC
             LIMIT ?2",
        )?;
        let q_norm = normalize_search_text(raw_query);
        let rows = stmt.query_map(params![fts_query, limit_i64], |row| {
            let preview: String = row.get(3)?;
            let rank: f64 = row.get(5)?;
            let raw_snip: String = row.get(6)?;
            let norm_snip: String = row.get(7)?;
            let snippet = pick_best_snippet(&raw_snip, &norm_snip, &preview, raw_query, &q_norm);
            Ok(SearchHit {
                note_id: row.get(0)?,
                title: row.get(1)?,
                folder: row.get(2)?,
                score: -rank,
                snippet,
                updated_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Queries incoming `[[WikiLink]]` references pointing to `note_id` or `note_title`.
    ///
    /// # Errors
    /// Returns `StorageError::Sqlite` if querying the backlinks table fails.
    pub fn incoming_backlinks(
        &self,
        note_id: &str,
        note_title: &str,
    ) -> StorageResult<Vec<BacklinkRef>> {
        let id_key = note_id.trim().to_lowercase();
        let title_key = note_title.trim().to_lowercase();
        let mut stmt = self.conn.prepare(
            "SELECT source_id, target_key, target_title, raw_link
             FROM note_backlinks
             WHERE (target_key = ?1 OR target_key = ?2 OR lower(target_title) = ?2)
               AND source_id != ?3",
        )?;
        let rows = stmt.query_map(params![id_key, title_key, note_id], |row| {
            Ok(BacklinkRef {
                source_note_id: row.get(0)?,
                target_key: row.get(1)?,
                target_title: row.get(2)?,
                raw_link: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Lists all `note_id` values tagged with `tag` (from frontmatter tags or inline `#tag`).
    ///
    /// # Errors
    /// Returns `StorageError::Sqlite` if querying `note_tags` fails.
    pub fn notes_with_tag(&self, tag: &str) -> StorageResult<Vec<String>> {
        let clean = tag.trim().trim_start_matches('#').to_lowercase();
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT note_id FROM note_tags WHERE lower(tag) = ?1")?;
        let rows = stmt.query_map(params![clean], |row| row.get(0))?;
        rows.collect::<Result<Vec<String>, _>>().map_err(Into::into)
    }
}

fn delete_note_rows(tx: &rusqlite::Transaction<'_>, note_id: &str) -> rusqlite::Result<()> {
    tx.execute(
        "DELETE FROM indexed_notes WHERE note_id = ?1",
        params![note_id],
    )?;
    tx.execute("DELETE FROM notes_fts WHERE note_id = ?1", params![note_id])?;
    tx.execute(
        "DELETE FROM note_backlinks WHERE source_id = ?1",
        params![note_id],
    )?;
    tx.execute("DELETE FROM note_tags WHERE note_id = ?1", params![note_id])?;
    Ok(())
}

fn compute_doc_content_sig(doc: &NoteDocument) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let feed = |h: &mut u64, bytes: &[u8]| {
        for &b in bytes {
            *h ^= u64::from(b);
            *h = h.wrapping_mul(0x0100_0000_01b3);
        }
        *h ^= 0xff;
    };
    feed(&mut hash, doc.meta.title.as_bytes());
    feed(&mut hash, doc.meta.notebook_id.as_bytes());
    feed(&mut hash, doc.body_markdown.as_bytes());
    for t in &doc.meta.tags {
        feed(&mut hash, t.as_bytes());
    }
    for link in &doc.outgoing_links {
        feed(&mut hash, link.raw_link.as_bytes());
    }
    format!("{hash:016x}")
}

fn pick_best_snippet(
    raw_snip: &str,
    norm_snip: &str,
    preview: &str,
    raw_query: &str,
    q_norm: &str,
) -> String {
    let clean_raw = raw_snip.trim();
    if !clean_raw.is_empty() && normalize_search_text(clean_raw).contains(q_norm) {
        return truncate_chars(clean_raw, 140);
    }
    let clean_norm = norm_snip.trim();
    if !clean_norm.is_empty() && clean_norm.contains(q_norm) {
        return truncate_chars(clean_norm, 140);
    }
    make_snippet(preview, raw_query)
}

fn insert_note_rows(
    tx: &rusqlite::Transaction<'_>,
    doc: &NoteDocument,
    content_sig: &str,
) -> rusqlite::Result<()> {
    let title_norm = normalize_search_text(&doc.meta.title);
    let body_norm = normalize_search_text(&doc.body_markdown);
    let folder_norm = normalize_search_text(&doc.meta.notebook_id);
    let mut all_tags = Vec::new();
    let mut seen_tags = HashSet::new();
    for tag in doc
        .meta
        .tags
        .iter()
        .chain(doc.meta.inline_tags.iter())
        .chain(doc.inline_tags.iter())
    {
        let clean = tag.trim().trim_start_matches('#');
        if !clean.is_empty() && seen_tags.insert(clean.to_lowercase()) {
            all_tags.push(clean.to_string());
        }
    }
    let tags_joined = all_tags.join(" ");
    let tags_norm = normalize_search_text(&tags_joined);
    let preview = truncate_chars(doc.body_markdown.trim(), 240);

    tx.execute(
        "INSERT INTO indexed_notes (note_id, title, folder, updated_at, rel_path, body_preview, content_sig)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            doc.meta.id,
            doc.meta.title,
            doc.meta.notebook_id,
            doc.meta.updated_at,
            doc.meta.rel_path,
            preview,
            content_sig,
        ],
    )?;

    tx.execute(
        "INSERT INTO notes_fts (note_id, title_raw, title_norm, tags_norm, body_raw, body_norm, folder_norm)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            doc.meta.id,
            doc.meta.title,
            title_norm,
            tags_norm,
            doc.body_markdown,
            body_norm,
            folder_norm,
        ],
    )?;

    for link in &doc.outgoing_links {
        tx.execute(
            "INSERT INTO note_backlinks (source_id, target_key, target_title, raw_link)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                doc.meta.id,
                link.target_key,
                link.target_title,
                link.raw_link,
            ],
        )?;
    }

    for tag in all_tags {
        tx.execute(
            "INSERT INTO note_tags (note_id, tag) VALUES (?1, ?2)",
            params![doc.meta.id, tag],
        )?;
    }
    Ok(())
}
