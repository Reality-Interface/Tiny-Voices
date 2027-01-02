//! Opt-in transcript history repository with search, studio editing, and retention cleanup.

use crate::Storage;
use jiff::{SignedDuration, Timestamp};
use rusqlite::params;
use tiny_voices_core::{CoreError, Result, TranscriptRecord, TranscriptWord};

impl Storage {
    /// Stores a completed transcript record (call only when `history_enabled && !privacy_mode`).
    pub fn insert_history(&self, rec: &TranscriptRecord) -> Result<()> {
        let words_json = serde_json::to_string(&rec.words)
            .map_err(|e| CoreError::Storage(format!("serialize words: {e}")))?;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR REPLACE INTO transcript_history
                 (id, created_at, source, language, raw_text, processed_text, words_json,
                  duration_ms, latency_ms, real_time_factor, target_app, audio_path)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    rec.id,
                    rec.created_at,
                    rec.source,
                    rec.language,
                    rec.raw_text,
                    rec.processed_text,
                    words_json,
                    rec.duration_ms as i64,
                    rec.latency_ms as i64,
                    rec.real_time_factor,
                    rec.target_app,
                    rec.audio_path,
                ],
            )
            .map_err(|e| CoreError::Storage(format!("insert history: {e}")))?;
            Ok(())
        })
    }

    /// Queries stored transcripts filtered by optional case-insensitive search substring.
    pub fn list_history(&self, query: Option<&str>, limit: usize) -> Result<Vec<TranscriptRecord>> {
        let q = query.map(|s| {
            let escaped = s
                .trim()
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            format!("%{escaped}%")
        });
        self.with_conn(|conn| {
            let sql = if q.as_ref().is_some_and(|s| s.len() > 2) {
                "SELECT id, created_at, source, language, raw_text, processed_text, words_json,
                        duration_ms, latency_ms, real_time_factor, target_app, audio_path
                 FROM transcript_history
                 WHERE processed_text LIKE ?1 ESCAPE '\\' OR raw_text LIKE ?1 ESCAPE '\\' OR language LIKE ?1 ESCAPE '\\'
                 ORDER BY created_at DESC LIMIT ?2"
            } else {
                "SELECT id, created_at, source, language, raw_text, processed_text, words_json,
                        duration_ms, latency_ms, real_time_factor, target_app, audio_path
                 FROM transcript_history
                 ORDER BY created_at DESC LIMIT ?1"
            };
            let mut stmt = conn
                .prepare(sql)
                .map_err(|e| CoreError::Storage(format!("prepare list_history: {e}")))?;

            let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<TranscriptRecord> {
                let words_raw: String = r.get(6)?;
                let words: Vec<TranscriptWord> =
                    serde_json::from_str(&words_raw).unwrap_or_default();
                Ok(TranscriptRecord {
                    id: r.get(0)?,
                    created_at: r.get(1)?,
                    source: r.get(2)?,
                    language: r.get(3)?,
                    raw_text: r.get(4)?,
                    processed_text: r.get(5)?,
                    words,
                    duration_ms: r.get::<_, i64>(7)? as u64,
                    latency_ms: r.get::<_, i64>(8)? as u64,
                    real_time_factor: r.get(9)?,
                    target_app: r.get(10)?,
                    audio_path: r.get(11)?,
                })
            };

            let rows = if let Some(ref pattern) = q.filter(|s| s.len() > 2) {
                stmt.query_map(params![pattern, limit as i64], map_row)
            } else {
                stmt.query_map(params![limit as i64], map_row)
            }
            .map_err(|e| CoreError::Storage(format!("query list_history: {e}")))?;

            rows.collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|e| CoreError::Storage(format!("map history row: {e}")))
        })
    }

    /// Updates processed text inside the Local Transcription Studio.
    pub fn update_history_text(&self, id: &str, processed_text: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE transcript_history SET processed_text = ?1 WHERE id = ?2",
                params![processed_text, id],
            )
            .map_err(|e| CoreError::Storage(format!("update history text: {e}")))?;
            Ok(())
        })
    }

    /// Deletes a single transcript entry by ID.
    pub fn delete_history_item(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM transcript_history WHERE id = ?1", [id])
                .map_err(|e| CoreError::Storage(format!("delete history item: {e}")))?;
            Ok(())
        })
    }

    /// Removes history entries older than `retention_days` (0 disables auto-purge).
    pub fn purge_expired_history(&self, retention_days: u32) -> Result<usize> {
        if retention_days == 0 {
            return Ok(0);
        }
        let cutoff = (Timestamp::now()
            - SignedDuration::from_hours(i64::from(retention_days) * 24))
        .to_string();
        self.with_conn(|conn| {
            let deleted = conn
                .execute(
                    "DELETE FROM transcript_history WHERE created_at < ?1",
                    [cutoff],
                )
                .map_err(|e| CoreError::Storage(format!("purge history: {e}")))?;
            Ok(deleted)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_searches_and_deletes_history() {
        let store = Storage::open_in_memory().unwrap();
        let rec = TranscriptRecord {
            id: "rec-1".into(),
            created_at: Timestamp::now().to_string(),
            source: "dictation".into(),
            language: "en".into(),
            raw_text: "hello world".into(),
            processed_text: "Hello world.".into(),
            words: vec![],
            duration_ms: 1200,
            latency_ms: 110,
            real_time_factor: 0.09,
            target_app: Some("Notepad".into()),
            audio_path: None,
        };
        store.insert_history(&rec).unwrap();
        let found = store.list_history(Some("Hello"), 10).unwrap();
        assert_eq!(found.len(), 1);
        store.delete_history_item("rec-1").unwrap();
        assert!(store.list_history(None, 10).unwrap().is_empty());
    }
}
