//! Atomic settings persistence backed by SQLite JSON storage.

use crate::Storage;
use jiff::Timestamp;
use rusqlite::OptionalExtension;
use tiny_voices_core::{AppSettings, CoreError, Result};

impl Storage {
    /// Loads saved [`AppSettings`] or returns defaults on first run.
    pub fn load_settings(&self) -> Result<AppSettings> {
        self.with_conn(|conn| {
            let raw: Option<String> = conn
                .query_row(
                    "SELECT payload_json FROM app_settings WHERE id = 1",
                    [],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| CoreError::Storage(format!("failed reading settings: {e}")))?;

            match raw {
                Some(json) => serde_json::from_str(&json)
                    .map_err(|e| CoreError::Storage(format!("corrupt settings JSON: {e}"))),
                None => Ok(AppSettings::default()),
            }
        })
    }

    /// Atomically persists [`AppSettings`] inside a SQLite transaction.
    pub fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        let json = serde_json::to_string(settings)
            .map_err(|e| CoreError::Storage(format!("failed serializing settings: {e}")))?;
        let now = Timestamp::now().to_string();
        self.with_conn(|conn| {
            let tx = conn
                .transaction()
                .map_err(|e| CoreError::Storage(format!("settings tx failed: {e}")))?;
            tx.execute(
                "INSERT INTO app_settings (id, payload_json, updated_at)
                 VALUES (1, ?1, ?2)
                 ON CONFLICT(id) DO UPDATE SET payload_json = excluded.payload_json, updated_at = excluded.updated_at",
                rusqlite::params![json, now],
            )
            .map_err(|e| CoreError::Storage(format!("failed saving settings: {e}")))?;
            tx.commit()
                .map_err(|e| CoreError::Storage(format!("settings commit failed: {e}")))?;
            Ok(())
        })
    }
}
