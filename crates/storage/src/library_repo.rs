//! Repositories for personal dictionary entries, voice snippets, and application profiles,
//! including CSV and JSON import/export support.

use crate::Storage;
use rusqlite::params;
use tiny_voices_core::{
    AppProfile, CoreError, DictionaryEntry, InsertionBehavior, ProcessingMode, ProfileCategory,
    Result, VoiceSnippet,
};

impl Storage {
    // ---- Dictionary ----

    /// Lists all personal dictionary entries sorted alphabetically by phrase.
    pub fn list_dictionary(&self) -> Result<Vec<DictionaryEntry>> {
        self.with_conn(|conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT id, phrase, replacement, language_code, case_sensitive,
                            enable_context_biasing, enable_post_replace, notes
                     FROM dictionary_entries ORDER BY phrase COLLATE NOCASE ASC",
                )
                .map_err(|e| CoreError::Storage(format!("prepare list_dictionary: {e}")))?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(DictionaryEntry {
                        id: r.get(0)?,
                        phrase: r.get(1)?,
                        replacement: r.get(2)?,
                        language_code: r.get(3)?,
                        case_sensitive: r.get::<_, i32>(4)? != 0,
                        enable_context_biasing: r.get::<_, i32>(5)? != 0,
                        enable_post_replace: r.get::<_, i32>(6)? != 0,
                        notes: r.get(7)?,
                    })
                })
                .map_err(|e| CoreError::Storage(format!("query list_dictionary: {e}")))?;
            rows.collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|e| CoreError::Storage(format!("map dictionary row: {e}")))
        })
    }

    /// Inserts or updates a personal dictionary entry.
    pub fn upsert_dictionary_entry(&self, entry: &DictionaryEntry) -> Result<DictionaryEntry> {
        self.with_conn(|conn| {
            if entry.id > 0 {
                conn.execute(
                    "UPDATE dictionary_entries
                     SET phrase = ?1, replacement = ?2, language_code = ?3, case_sensitive = ?4,
                         enable_context_biasing = ?5, enable_post_replace = ?6, notes = ?7
                     WHERE id = ?8",
                    params![
                        entry.phrase,
                        entry.replacement,
                        entry.language_code,
                        i32::from(entry.case_sensitive),
                        i32::from(entry.enable_context_biasing),
                        i32::from(entry.enable_post_replace),
                        entry.notes,
                        entry.id
                    ],
                )
                .map_err(|e| CoreError::Storage(format!("update dictionary: {e}")))?;
                return Ok(entry.clone());
            }
            conn.execute(
                "INSERT INTO dictionary_entries
                 (phrase, replacement, language_code, case_sensitive, enable_context_biasing, enable_post_replace, notes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    entry.phrase,
                    entry.replacement,
                    entry.language_code,
                    i32::from(entry.case_sensitive),
                    i32::from(entry.enable_context_biasing),
                    i32::from(entry.enable_post_replace),
                    entry.notes,
                ],
            )
            .map_err(|e| CoreError::Storage(format!("insert dictionary: {e}")))?;
            let id = conn.last_insert_rowid();
            Ok(DictionaryEntry { id, ..entry.clone() })
        })
    }

    /// Deletes a personal dictionary entry by ID.
    pub fn delete_dictionary_entry(&self, id: i64) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM dictionary_entries WHERE id = ?1", [id])
                .map_err(|e| CoreError::Storage(format!("delete dictionary: {e}")))?;
            Ok(())
        })
    }

    /// Exports personal dictionary entries as formatted JSON.
    pub fn export_dictionary_json(&self) -> Result<String> {
        let entries = self.list_dictionary()?;
        serde_json::to_string_pretty(&entries)
            .map_err(|e| CoreError::Storage(format!("export dictionary json: {e}")))
    }

    /// Exports personal dictionary entries as RFC-4180 CSV.
    pub fn export_dictionary_csv(&self) -> Result<String> {
        let entries = self.list_dictionary()?;
        let mut out = String::from(
            "phrase,replacement,language_code,case_sensitive,context_bias,post_replace,notes\n",
        );
        for e in entries {
            out.push_str(&format!(
                "{},{},{},{},{},{},{}\n",
                csv_escape(&e.phrase),
                csv_escape(&e.replacement),
                csv_escape(e.language_code.as_deref().unwrap_or("")),
                e.case_sensitive,
                e.enable_context_biasing,
                e.enable_post_replace,
                csv_escape(&e.notes)
            ));
        }
        Ok(out)
    }

    /// Imports dictionary entries from JSON or CSV text, returning inserted count.
    pub fn import_dictionary(&self, content: &str, is_csv: bool) -> Result<usize> {
        let items: Vec<DictionaryEntry> = if is_csv {
            parse_dictionary_csv(content)
        } else {
            serde_json::from_str(content)
                .map_err(|e| CoreError::InvalidInput(format!("invalid dictionary JSON: {e}")))?
        };
        let mut count = 0;
        for mut item in items {
            item.id = 0;
            if !item.phrase.trim().is_empty() {
                self.upsert_dictionary_entry(&item)?;
                count += 1;
            }
        }
        Ok(count)
    }

    // ---- Snippets ----

    /// Lists all saved voice snippets sorted by trigger.
    pub fn list_snippets(&self) -> Result<Vec<VoiceSnippet>> {
        self.with_conn(|conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT id, trigger, expansion, requires_command_prefix, enabled, description
                     FROM voice_snippets ORDER BY trigger COLLATE NOCASE ASC",
                )
                .map_err(|e| CoreError::Storage(format!("prepare list_snippets: {e}")))?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(VoiceSnippet {
                        id: r.get(0)?,
                        trigger: r.get(1)?,
                        expansion: r.get(2)?,
                        requires_command_prefix: r.get::<_, i32>(3)? != 0,
                        enabled: r.get::<_, i32>(4)? != 0,
                        description: r.get(5)?,
                    })
                })
                .map_err(|e| CoreError::Storage(format!("query list_snippets: {e}")))?;
            rows.collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|e| CoreError::Storage(format!("map snippet row: {e}")))
        })
    }

    /// Inserts or updates a voice snippet.
    pub fn upsert_snippet(&self, snippet: &VoiceSnippet) -> Result<VoiceSnippet> {
        self.with_conn(|conn| {
            if snippet.id > 0 {
                conn.execute(
                    "UPDATE voice_snippets
                     SET trigger = ?1, expansion = ?2, requires_command_prefix = ?3,
                         enabled = ?4, description = ?5
                     WHERE id = ?6",
                    params![
                        snippet.trigger,
                        snippet.expansion,
                        i32::from(snippet.requires_command_prefix),
                        i32::from(snippet.enabled),
                        snippet.description,
                        snippet.id
                    ],
                )
                .map_err(|e| CoreError::Storage(format!("update snippet: {e}")))?;
                return Ok(snippet.clone());
            }
            conn.execute(
                "INSERT INTO voice_snippets (trigger, expansion, requires_command_prefix, enabled, description)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    snippet.trigger,
                    snippet.expansion,
                    i32::from(snippet.requires_command_prefix),
                    i32::from(snippet.enabled),
                    snippet.description,
                ],
            )
            .map_err(|e| CoreError::Storage(format!("insert snippet: {e}")))?;
            let id = conn.last_insert_rowid();
            Ok(VoiceSnippet {
                id,
                ..snippet.clone()
            })
        })
    }

    /// Deletes a voice snippet by ID.
    pub fn delete_snippet(&self, id: i64) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM voice_snippets WHERE id = ?1", [id])
                .map_err(|e| CoreError::Storage(format!("delete snippet: {e}")))?;
            Ok(())
        })
    }

    // ---- Application Profiles ----

    /// Lists all configured application-specific dictation profiles.
    pub fn list_profiles(&self) -> Result<Vec<AppProfile>> {
        self.with_conn(|conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT id, name, category, app_identifier, language_override,
                            processing_mode, insertion_behavior, developer_mode, excluded
                     FROM app_profiles ORDER BY name COLLATE NOCASE ASC",
                )
                .map_err(|e| CoreError::Storage(format!("prepare list_profiles: {e}")))?;
            let rows = stmt
                .query_map([], |r| {
                    let cat_s: String = r.get(2)?;
                    let proc_s: Option<String> = r.get(5)?;
                    let ins_s: Option<String> = r.get(6)?;
                    let dev_i: Option<i32> = r.get(7)?;
                    Ok(AppProfile {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        category: parse_enum(&cat_s).unwrap_or(ProfileCategory::Custom),
                        app_identifier: r.get(3)?,
                        language_override: r.get(4)?,
                        processing_mode: proc_s.and_then(|s| parse_enum::<ProcessingMode>(&s)),
                        insertion_behavior: ins_s.and_then(|s| parse_enum::<InsertionBehavior>(&s)),
                        developer_mode: dev_i.map(|v| v != 0),
                        excluded: r.get::<_, i32>(8)? != 0,
                    })
                })
                .map_err(|e| CoreError::Storage(format!("query list_profiles: {e}")))?;
            rows.collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|e| CoreError::Storage(format!("map profile row: {e}")))
        })
    }

    /// Inserts or updates an application-specific profile.
    pub fn upsert_profile(&self, profile: &AppProfile) -> Result<AppProfile> {
        let cat = encode_enum(&profile.category);
        let proc_s = profile.processing_mode.as_ref().map(encode_enum);
        let ins_s = profile.insertion_behavior.as_ref().map(encode_enum);
        let dev_i = profile.developer_mode.map(i32::from);

        self.with_conn(|conn| {
            if profile.id > 0 {
                conn.execute(
                    "UPDATE app_profiles
                     SET name = ?1, category = ?2, app_identifier = ?3, language_override = ?4,
                         processing_mode = ?5, insertion_behavior = ?6, developer_mode = ?7, excluded = ?8
                     WHERE id = ?9",
                    params![
                        profile.name,
                        cat,
                        profile.app_identifier,
                        profile.language_override,
                        proc_s,
                        ins_s,
                        dev_i,
                        i32::from(profile.excluded),
                        profile.id
                    ],
                )
                .map_err(|e| CoreError::Storage(format!("update profile: {e}")))?;
                return Ok(profile.clone());
            }
            conn.execute(
                "INSERT INTO app_profiles
                 (name, category, app_identifier, language_override, processing_mode, insertion_behavior, developer_mode, excluded)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    profile.name,
                    cat,
                    profile.app_identifier,
                    profile.language_override,
                    proc_s,
                    ins_s,
                    dev_i,
                    i32::from(profile.excluded),
                ],
            )
            .map_err(|e| CoreError::Storage(format!("insert profile: {e}")))?;
            let id = conn.last_insert_rowid();
            Ok(AppProfile {
                id,
                ..profile.clone()
            })
        })
    }

    /// Deletes an application profile by ID.
    pub fn delete_profile(&self, id: i64) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM app_profiles WHERE id = ?1", [id])
                .map_err(|e| CoreError::Storage(format!("delete profile: {e}")))?;
            Ok(())
        })
    }
}

fn encode_enum<T: serde::Serialize>(val: &T) -> String {
    serde_json::to_string(val)
        .unwrap_or_default()
        .trim_matches('"')
        .to_string()
}

fn parse_enum<T: serde::de::DeserializeOwned>(s: &str) -> Option<T> {
    serde_json::from_str(&format!("\"{s}\"")).ok()
}

fn csv_escape(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn parse_dictionary_csv(raw: &str) -> Vec<DictionaryEntry> {
    let mut out = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || (idx == 0 && trimmed.to_lowercase().starts_with("phrase,")) {
            continue;
        }
        let cols: Vec<&str> = trimmed
            .split(',')
            .map(|c| c.trim().trim_matches('"'))
            .collect();
        if cols.len() >= 2 {
            out.push(DictionaryEntry {
                id: 0,
                phrase: cols[0].to_string(),
                replacement: cols[1].to_string(),
                language_code: cols
                    .get(2)
                    .filter(|s| !s.is_empty())
                    .map(|s| (*s).to_string()),
                case_sensitive: cols.get(3).is_some_and(|s| *s == "true" || *s == "1"),
                enable_context_biasing: cols.get(4).is_none_or(|s| *s != "false" && *s != "0"),
                enable_post_replace: cols.get(5).is_none_or(|s| *s != "false" && *s != "0"),
                notes: cols.get(6).unwrap_or(&"").to_string(),
            });
        }
    }
    out
}
