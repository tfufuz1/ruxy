//! Der Speicher: Öffnen, Erfassen von Text, Lesen und Volltextsuche.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use ruxy_core::{ErrorCode, ItemId, Kind, Limits, RuxyError, VersionId};
use ruxy_text::stats;
use sha2::{Digest, Sha256};

use crate::error::StoreError;
use crate::migrate::migrate;

/// Ergebnis einer Erfassung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddOutcome {
    /// Neues Element angelegt.
    Created(ItemId),
    /// Gleicher Inhalt innerhalb des Dedup-Fensters: bestehendes Element aktualisiert (FR-DAT-004).
    Deduplicated(ItemId),
}

/// Handle auf die Datenbank. Schreibzugriffe laufen über `&mut self` und damit seriell.
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Öffnet eine Datenbankdatei, setzt die Pragmas und führt ausstehende Migrationen aus.
    ///
    /// # Errors
    /// Liefert `StoreError`, wenn die Datei nicht geöffnet oder migriert werden kann.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::from_connection(Connection::open(path)?)
    }

    /// Öffnet eine flüchtige Datenbank im Speicher (für Tests).
    ///
    /// # Errors
    /// Liefert `StoreError`, wenn die Migration fehlschlägt.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(mut conn: Connection) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "busy_timeout", 5000)?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    /// Aktuelle Schemaversion der geöffneten Datenbank.
    ///
    /// # Errors
    /// Liefert `StoreError` bei Lesefehlern.
    pub fn schema_version(&self) -> Result<u32, StoreError> {
        Ok(self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?)
    }

    /// Führt `PRAGMA quick_check` aus. `true` bedeutet: keine Auffälligkeiten (NFR-REL-003).
    ///
    /// # Errors
    /// Liefert `StoreError` bei Lesefehlern.
    pub fn quick_check(&self) -> Result<bool, StoreError> {
        let verdict: String = self
            .conn
            .query_row("PRAGMA quick_check", [], |row| row.get(0))?;
        Ok(verdict == "ok")
    }

    /// Anzahl aller Elemente, auch im Papierkorb.
    ///
    /// # Errors
    /// Liefert `StoreError` bei Lesefehlern.
    pub fn item_count(&self) -> Result<u64, StoreError> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM item", [], |row| row.get(0))?;
        Ok(to_u64(n))
    }

    /// Anzahl der Elemente im Eingangsordner. Jedes Element liegt dort mindestens einmal (FR-DAT-011).
    ///
    /// # Errors
    /// Liefert `StoreError` bei Lesefehlern.
    pub fn inbox_count(&self) -> Result<u64, StoreError> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM folder_item WHERE folder_id = 'sys-inbox'",
            [],
            |row| row.get(0),
        )?;
        Ok(to_u64(n))
    }

    /// Erfasst einen Text als neues Element oder verdichtet ihn mit einer Dublette.
    ///
    /// `now_ms` kommt vom Aufrufer (Unix-Millisekunden UTC), damit die Funktion deterministisch bleibt.
    ///
    /// # Errors
    /// - `E_LIMIT`, wenn der Text größer als `max_text_bytes` ist.
    /// - `E_UNSUPPORTED`, wenn er über `max_inline_repr_bytes` liegt; die Blob-Ablage folgt in M1.
    /// - `StoreError::Sqlite` bei Datenbankfehlern.
    pub fn add_text(
        &mut self,
        text: &str,
        kind: Kind,
        now_ms: i64,
        limits: &Limits,
    ) -> Result<AddOutcome, StoreError> {
        if text.len() > limits.max_text_bytes {
            return Err(RuxyError::new(
                ErrorCode::Limit,
                format!(
                    "Text hat {} Bytes, erlaubt sind {}",
                    text.len(),
                    limits.max_text_bytes
                ),
            )
            .into());
        }
        if text.len() > limits.max_inline_repr_bytes {
            return Err(RuxyError::new(
                ErrorCode::Unsupported,
                "Texte über der Inline-Grenze brauchen die Blob-Ablage (Meilenstein M1, noch offen)",
            )
            .into());
        }

        let hash = Sha256::digest(text.as_bytes()).to_vec();
        let window_start = now_ms.saturating_sub(duration_ms(limits.dedup_window));
        let tx = self.conn.transaction()?;

        let existing: Option<String> = tx
            .query_row(
                "SELECT id FROM item
                 WHERE content_hash = ?1 AND trashed_at IS NULL
                   AND COALESCE(last_used_at, created_at) >= ?2
                 ORDER BY created_at DESC LIMIT 1",
                params![hash, window_start],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id_text) = existing {
            tx.execute(
                "UPDATE item SET last_used_at = ?1, use_count = use_count + 1 WHERE id = ?2",
                params![now_ms, id_text],
            )?;
            tx.commit()?;
            return Ok(AddOutcome::Deduplicated(parse_item_id(&id_text)?));
        }

        let item_id = ItemId::new();
        let version_id = VersionId::new();
        let counts = stats(text);
        let item_text = item_id.to_string();
        let version_text = version_id.to_string();

        tx.execute(
            "INSERT INTO item (id, kind, created_at, updated_at, content_hash, current_version)
             VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
            params![item_text, kind.as_str(), now_ms, hash, version_text],
        )?;
        let item_rowid = tx.last_insert_rowid();

        tx.execute(
            "INSERT INTO version (id, item_id, seq, created_at, origin, bytes_text, chars, lines)
             VALUES (?1, ?2, 1, ?3, 'capture', ?4, ?5, ?6)",
            params![
                version_text,
                item_text,
                now_ms,
                to_i64(text.len()),
                to_i64(counts.chars),
                to_i64(counts.lines)
            ],
        )?;

        tx.execute(
            "INSERT INTO representation (version_id, mime, codec, data, size, is_primary)
             VALUES (?1, 'text/plain;charset=utf-8', 'none', ?2, ?3, 1)",
            params![version_text, text.as_bytes(), to_i64(text.len())],
        )?;

        let position: f64 = tx.query_row(
            "SELECT COALESCE(MAX(position), 0) + 1 FROM folder_item WHERE folder_id = 'sys-inbox'",
            [],
            |row| row.get(0),
        )?;
        tx.execute(
            "INSERT INTO folder_item (folder_id, item_id, position, added_at)
             VALUES ('sys-inbox', ?1, ?2, ?3)",
            params![item_text, position, now_ms],
        )?;

        // Die Volltextsuche wird im selben Commit gepflegt wie das Element (D-3).
        tx.execute(
            "INSERT INTO item_fts (rowid, title, body, note, tags) VALUES (?1, '', ?2, '', '')",
            params![item_rowid, text],
        )?;

        tx.commit()?;
        Ok(AddOutcome::Created(item_id))
    }

    /// Liest den Text der aktuellen Version eines Elements. `None`, wenn es das Element nicht gibt.
    ///
    /// # Errors
    /// Liefert `StoreError::Corrupt`, wenn die gespeicherten Bytes kein UTF-8 sind.
    pub fn get_text(&self, id: ItemId) -> Result<Option<String>, StoreError> {
        let bytes: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT r.data FROM item i
                 JOIN representation r ON r.version_id = i.current_version AND r.is_primary = 1
                 WHERE i.id = ?1 AND r.data IS NOT NULL",
                params![id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        bytes
            .map(|b| {
                String::from_utf8(b).map_err(|_| {
                    StoreError::Corrupt(format!("Element {id} ist kein gültiges UTF-8"))
                })
            })
            .transpose()
    }

    /// Volltextsuche. Jedes Suchwort muss vorkommen (UND-Verknüpfung), Groß-/Kleinschreibung
    /// und Akzente werden ignoriert. Ergebnis neueste zuerst, ohne Papierkorb.
    ///
    /// # Errors
    /// Liefert `StoreError` bei Datenbankfehlern.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<ItemId>, StoreError> {
        let terms: Vec<String> = query
            .split_whitespace()
            .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
            .collect();
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let match_expr = terms.join(" ");
        let mut stmt = self.conn.prepare(
            "SELECT i.id FROM item_fts
             JOIN item i ON i.rowid = item_fts.rowid
             WHERE item_fts MATCH ?1 AND i.trashed_at IS NULL
             ORDER BY i.created_at DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![match_expr, to_i64(limit)], |row| {
            row.get::<_, String>(0)
        })?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(parse_item_id(&row?)?);
        }
        Ok(ids)
    }
}

fn parse_item_id(text: &str) -> Result<ItemId, StoreError> {
    text.parse::<ItemId>()
        .map_err(|_| StoreError::Corrupt(format!("ungültige Element-ID: {text}")))
}

fn to_i64(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn to_u64(n: i64) -> u64 {
    u64::try_from(n).unwrap_or(0)
}

fn duration_ms(d: std::time::Duration) -> i64 {
    i64::try_from(d.as_millis()).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::migrate::LATEST_SCHEMA_VERSION;

    const T0: i64 = 1_700_000_000_000;
    const ELF_MINUTEN_MS: i64 = 11 * 60 * 1000;

    fn store() -> Store {
        Store::open_in_memory().expect("Speicher im Arbeitsspeicher")
    }

    fn created(outcome: AddOutcome) -> ItemId {
        match outcome {
            AddOutcome::Created(id) => id,
            AddOutcome::Deduplicated(_) => panic!("Neuanlage erwartet"),
        }
    }

    #[test]
    fn migrates_to_latest_schema_and_passes_quick_check() {
        let s = store();
        assert_eq!(s.schema_version().ok(), Some(LATEST_SCHEMA_VERSION));
        assert!(s.quick_check().unwrap_or(false));
    }

    #[test]
    fn added_text_reads_back_unchanged() {
        let mut s = store();
        let id = created(
            s.add_text("Hallo Welt", Kind::Text, T0, &Limits::default())
                .expect("add"),
        );
        assert_eq!(s.get_text(id).ok().flatten().as_deref(), Some("Hallo Welt"));
    }

    #[test]
    fn every_new_item_lands_in_the_inbox() {
        let mut s = store();
        s.add_text("eins", Kind::Text, T0, &Limits::default())
            .expect("add");
        s.add_text("zwei", Kind::Text, T0 + 1, &Limits::default())
            .expect("add");
        assert_eq!(s.inbox_count().ok(), Some(2));
    }

    #[test]
    fn identical_text_inside_window_is_deduplicated() {
        let mut s = store();
        let limits = Limits::default();
        let first = created(s.add_text("gleich", Kind::Text, T0, &limits).expect("add"));
        let second = s
            .add_text("gleich", Kind::Text, T0 + 60_000, &limits)
            .expect("add");
        assert_eq!(second, AddOutcome::Deduplicated(first));
        assert_eq!(s.item_count().ok(), Some(1));
    }

    #[test]
    fn identical_text_after_window_creates_a_new_item() {
        let mut s = store();
        let limits = Limits::default();
        s.add_text("gleich", Kind::Text, T0, &limits).expect("add");
        let later = s
            .add_text("gleich", Kind::Text, T0 + ELF_MINUTEN_MS, &limits)
            .expect("add");
        assert!(matches!(later, AddOutcome::Created(_)));
        assert_eq!(s.item_count().ok(), Some(2));
    }

    #[test]
    fn search_ignores_case_and_diacritics() {
        let mut s = store();
        let id = created(
            s.add_text("Grüße aus Köln", Kind::Text, T0, &Limits::default())
                .expect("add"),
        );
        assert_eq!(s.search("KOLN", 10).ok(), Some(vec![id]));
        assert_eq!(s.search("gruesse", 10).ok(), Some(Vec::new()));
        assert_eq!(s.search("aus koln", 10).ok(), Some(vec![id]));
        assert_eq!(s.search("nichtvorhanden", 10).ok(), Some(Vec::new()));
    }

    #[test]
    fn oversized_text_is_rejected_with_limit_code() {
        let mut s = store();
        let limits = Limits {
            max_text_bytes: 4,
            ..Limits::default()
        };
        let err = s.add_text("zu lang", Kind::Text, T0, &limits).err();
        assert_eq!(err.map(|e| e.code()), Some(ErrorCode::Limit));
    }

    #[test]
    fn text_above_inline_limit_is_refused_not_truncated() {
        let mut s = store();
        let limits = Limits {
            max_inline_repr_bytes: 4,
            ..Limits::default()
        };
        let err = s.add_text("länger als vier", Kind::Text, T0, &limits).err();
        assert_eq!(err.map(|e| e.code()), Some(ErrorCode::Unsupported));
        assert_eq!(s.item_count().ok(), Some(0));
    }

    #[test]
    fn data_survives_reopening_the_file() {
        let path: PathBuf = std::env::temp_dir().join(format!("ruxy-test-{}.db", ItemId::new()));
        {
            let mut s = Store::open(&path).expect("öffnen");
            s.add_text("bleibt", Kind::Text, T0, &Limits::default())
                .expect("add");
        }
        let reopened = Store::open(&path).expect("erneut öffnen");
        assert_eq!(reopened.item_count().ok(), Some(1));
        drop(reopened);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }
}
