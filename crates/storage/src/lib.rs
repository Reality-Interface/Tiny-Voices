//! Local SQLite persistence layer for Tiny Voices.
//!
//! Uses WAL mode, parameterized queries, explicit migrations, atomic JSON settings
//! updates, and privacy controls (opt-in history, retention purging, full data wipe).

pub mod history_repo;
pub mod library_repo;
pub mod migrations;
pub mod settings_repo;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tiny_voices_core::{CoreError, Result};

/// Storage usage snapshot displayed in the Privacy Dashboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivacyStorageInfo {
    pub database_path: String,
    pub database_bytes: u64,
    pub models_bytes: u64,
    pub history_count: usize,
    pub dictionary_count: usize,
    pub snippet_count: usize,
    pub profile_count: usize,
}

/// Thread-safe handle over the local SQLite database (`tiny_voices.db`).
pub struct Storage {
    db_path: PathBuf,
    conn: Mutex<Connection>,
}

impl Storage {
    /// Opens (or creates) `app_data_dir/tiny_voices.db`, configures WAL mode, and runs migrations.
    pub fn open(app_data_dir: &Path) -> Result<Self> {
        fs::create_dir_all(app_data_dir)
            .map_err(|e| CoreError::Storage(format!("failed creating app data directory: {e}")))?;
        let db_path = app_data_dir.join("tiny_voices.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| CoreError::Storage(format!("failed opening sqlite database: {e}")))?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
        )
        .map_err(|e| CoreError::Storage(format!("failed configuring sqlite pragmas: {e}")))?;
        migrations::apply(&conn)?;

        Ok(Self {
            db_path,
            conn: Mutex::new(conn),
        })
    }

    /// Opens an in-memory SQLite database (used in unit and integration tests).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()
            .map_err(|e| CoreError::Storage(format!("failed opening in-memory sqlite: {e}")))?;
        migrations::apply(&conn)?;
        Ok(Self {
            db_path: PathBuf::from(":memory:"),
            conn: Mutex::new(conn),
        })
    }

    /// Runs a closure inside an exclusive lock on the underlying SQLite connection.
    pub(crate) fn with_conn<T>(&self, f: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| CoreError::Storage("storage mutex poisoned".into()))?;
        f(&mut guard)
    }

    /// Returns file size and record counts for the Privacy Dashboard.
    pub fn privacy_info(&self, models_bytes: u64) -> Result<PrivacyStorageInfo> {
        let db_bytes = fs::metadata(&self.db_path).map_or(0, |m| m.len());
        self.with_conn(|conn| {
            let count = |table: &str| -> usize {
                conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| {
                    r.get::<_, i64>(0)
                })
                .unwrap_or(0) as usize
            };
            Ok(PrivacyStorageInfo {
                database_path: self.db_path.display().to_string(),
                database_bytes: db_bytes,
                models_bytes,
                history_count: count("transcript_history"),
                dictionary_count: count("dictionary_entries"),
                snippet_count: count("voice_snippets"),
                profile_count: count("app_profiles"),
            })
        })
    }

    /// Permanently deletes all user data (history, dictionary, snippets, profiles, and resets settings).
    pub fn delete_all_user_data(&self) -> Result<()> {
        self.with_conn(|conn| {
            let tx = conn
                .transaction()
                .map_err(|e| CoreError::Storage(format!("tx begin failed: {e}")))?;
            tx.execute_batch(
                "DELETE FROM transcript_history;
                 DELETE FROM dictionary_entries;
                 DELETE FROM voice_snippets;
                 DELETE FROM app_profiles;
                 DELETE FROM app_settings;",
            )
            .map_err(|e| CoreError::Storage(format!("failed clearing user data: {e}")))?;
            tx.commit()
                .map_err(|e| CoreError::Storage(format!("tx commit failed: {e}")))?;
            Ok(())
        })
    }
}
