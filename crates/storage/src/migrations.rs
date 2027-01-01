//! Forward-only transactional SQLite schema migrations.

use rusqlite::Connection;
use tiny_voices_core::{CoreError, Result};

const MIGRATIONS: &[(u32, &str)] = &[(
    1,
    r#"
    CREATE TABLE IF NOT EXISTS app_settings (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        payload_json TEXT NOT NULL,
        updated_at TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS dictionary_entries (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        phrase TEXT NOT NULL,
        replacement TEXT NOT NULL,
        language_code TEXT,
        case_sensitive INTEGER NOT NULL DEFAULT 0,
        enable_context_biasing INTEGER NOT NULL DEFAULT 1,
        enable_post_replace INTEGER NOT NULL DEFAULT 1,
        notes TEXT NOT NULL DEFAULT ''
    );

    CREATE TABLE IF NOT EXISTS voice_snippets (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        trigger TEXT NOT NULL UNIQUE,
        expansion TEXT NOT NULL,
        requires_command_prefix INTEGER NOT NULL DEFAULT 1,
        enabled INTEGER NOT NULL DEFAULT 1,
        description TEXT NOT NULL DEFAULT ''
    );

    CREATE TABLE IF NOT EXISTS app_profiles (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        category TEXT NOT NULL,
        app_identifier TEXT NOT NULL UNIQUE,
        language_override TEXT,
        processing_mode TEXT,
        insertion_behavior TEXT,
        developer_mode INTEGER,
        excluded INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE IF NOT EXISTS transcript_history (
        id TEXT PRIMARY KEY,
        created_at TEXT NOT NULL,
        source TEXT NOT NULL,
        language TEXT NOT NULL,
        raw_text TEXT NOT NULL,
        processed_text TEXT NOT NULL,
        words_json TEXT NOT NULL,
        duration_ms INTEGER NOT NULL,
        latency_ms INTEGER NOT NULL,
        real_time_factor REAL NOT NULL,
        target_app TEXT,
        audio_path TEXT
    );
    CREATE INDEX IF NOT EXISTS idx_history_created ON transcript_history(created_at DESC);
    "#,
)];

/// Ensures `schema_migrations` exists and executes any pending versioned SQL migrations.
pub fn apply(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )
    .map_err(|e| CoreError::Storage(format!("failed creating schema_migrations: {e}")))?;

    let current: u32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )
        .map_err(|e| CoreError::Storage(format!("failed querying schema version: {e}")))?;

    for &(version, sql) in MIGRATIONS {
        if version > current {
            conn.execute_batch(sql)
                .map_err(|e| CoreError::Storage(format!("migration v{version} failed: {e}")))?;
            conn.execute(
                "INSERT INTO schema_migrations(version) VALUES (?1)",
                [version],
            )
            .map_err(|e| {
                CoreError::Storage(format!("failed recording migration v{version}: {e}"))
            })?;
        }
    }

    Ok(())
}
