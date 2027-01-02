//! TinyASR model catalog management, SHA-256 verified downloads, atomic unpacking,
//! and offline pack importing for Tiny Voices.
//!
//! Model assets live in `<app_data>/models/` and never get bundled into the base installer.

pub mod catalog;
pub mod downloader;

pub use catalog::primary_favorite_code;
use catalog::{
    CatalogEntry, ResolvedCatalog, bundled_default_entries, language_display_name, normalize_code,
    pinned_asset_info, resolve_entries,
};
use downloader::{DownloadProgress, download_and_unpack, gunzip_to_atomic};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use tiny_voices_core::{CoreError, Result};

/// Official TinyASR catalog URL on Hugging Face (HTTPS only).
pub const OFFICIAL_CATALOG_URL: &str =
    "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models.json";

/// On-disk sidecar metadata stored next to each unpacked model file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledModelMeta {
    pub file_name: String,
    pub model_url: String,
    pub version: u32,
    pub sha256_gz: Option<String>,
    pub sha256_unpacked: String,
    pub languages: Vec<String>,
    pub installed_at: String,
}

/// UI-facing summary of a language pack or helper model (`silero-vad`, `tinylid`, `tinypar`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguagePackInfo {
    pub id: String,
    pub display_name: String,
    pub languages: Vec<String>,
    pub script_variants: Vec<String>,
    pub file_name: String,
    pub unpacked_file_name: String,
    pub model_url: String,
    pub version: u32,
    pub compatible: bool,
    pub compressed_bytes: u64,
    pub unpacked_bytes: u64,
    pub expected_sha256: Option<String>,
    pub installed: bool,
    pub update_available: bool,
    pub is_helper: bool,
}

/// Local storage summary for the Privacy Dashboard and Model Manager.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStorageStats {
    pub models_dir: String,
    pub total_bytes: u64,
    pub installed_packs: usize,
    pub tinyasr_version: u32,
    pub has_vad: bool,
    pub has_lid: bool,
    pub has_para: bool,
}

/// Manages TinyASR language packs and helper models (`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).
pub struct ModelManager {
    models_dir: PathBuf,
    catalog_cache_path: PathBuf,
}

impl ModelManager {
    /// Creates a new model manager rooted at `app_data_dir/models`.
    pub fn new(app_data_dir: &Path) -> Result<Self> {
        let models_dir = app_data_dir.join("models");
        fs::create_dir_all(&models_dir)
            .map_err(|e| CoreError::Model(format!("failed to create models directory: {e}")))?;
        let catalog_cache_path = models_dir.join("models_catalog_cache.json");
        Ok(Self {
            models_dir,
            catalog_cache_path,
        })
    }

    /// Returns the root directory storing unpacked models and metadata.
    #[must_use]
    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }

    /// Returns the current compiled TinyASR library version (`10`).
    #[must_use]
    pub fn engine_version() -> u32 {
        tinyasr::version()
    }

    /// Loads cached `models.json` or falls back to the pinned embedded snapshot.
    pub fn load_catalog_entries(&self) -> Vec<CatalogEntry> {
        if let Ok(raw) = fs::read_to_string(&self.catalog_cache_path)
            && let Ok(entries) = serde_json::from_str::<Vec<CatalogEntry>>(&raw)
            && !entries.is_empty()
        {
            return entries;
        }
        bundled_default_entries()
    }

    /// Refreshes `models.json` over HTTPS unless `strict_offline_mode` is enabled.
    pub fn refresh_catalog(&self, strict_offline_mode: bool) -> Result<Vec<CatalogEntry>> {
        if strict_offline_mode {
            return Err(CoreError::Network(
                "strict offline mode is active; catalog refresh is disabled".into(),
            ));
        }
        let body = downloader::fetch_https_text(OFFICIAL_CATALOG_URL)?;
        let entries: Vec<CatalogEntry> = serde_json::from_str(&body)
            .map_err(|e| CoreError::Model(format!("invalid models.json catalog: {e}")))?;

        let tmp = self.models_dir.join("models_catalog_cache.json.tmp");
        fs::write(&tmp, &body)
            .map_err(|e| CoreError::Model(format!("failed writing catalog cache: {e}")))?;
        fs::rename(&tmp, &self.catalog_cache_path)
            .map_err(|e| CoreError::Model(format!("failed committing catalog cache: {e}")))?;

        Ok(entries)
    }

    /// Resolves compatible catalog entries for the compiled TinyASR version.
    pub fn resolve(&self) -> ResolvedCatalog {
        let entries = self.load_catalog_entries();
        resolve_entries(&entries, Self::engine_version())
    }

    /// Lists all language packs and helper models with install status, sizes, and hashes.
    pub fn list_packs(&self) -> Vec<LanguagePackInfo> {
        let entries = self.load_catalog_entries();
        let lib_ver = Self::engine_version();
        let resolved = resolve_entries(&entries, lib_ver);
        let mut by_file: BTreeMap<String, LanguagePackInfo> = BTreeMap::new();

        for (code, entry) in &resolved.best {
            let url = &entry.model;
            let file_name = url_file_name(url);
            let unpacked_name = unpacked_file_name(&file_name);
            let unpacked_path = self.models_dir.join(&unpacked_name);
            let meta = self.read_meta(&unpacked_name);
            let installed =
                unpacked_path.exists() && meta.as_ref().is_none_or(|m| m.version <= lib_ver);
            let update_available = installed
                && meta
                    .as_ref()
                    .is_some_and(|m| m.model_url != *url || m.version < entry.version);
            let unpacked_bytes = if installed {
                fs::metadata(&unpacked_path).map_or(0, |m| m.len())
            } else {
                0
            };
            let pinned = pinned_asset_info(&file_name);
            let is_helper = matches!(
                normalize_code(code).as_str(),
                "silero-vad" | "tinylid" | "tinypar"
            );

            let pack = by_file
                .entry(file_name.clone())
                .or_insert_with(|| LanguagePackInfo {
                    id: unpacked_name.clone(),
                    display_name: if is_helper {
                        language_display_name(code)
                    } else {
                        entry
                            .languages
                            .iter()
                            .map(|c| language_display_name(c))
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .collect::<Vec<_>>()
                            .join(" · ")
                    },
                    languages: Vec::new(),
                    script_variants: Vec::new(),
                    file_name: file_name.clone(),
                    unpacked_file_name: unpacked_name,
                    model_url: url.clone(),
                    version: entry.version,
                    compatible: entry.version <= lib_ver,
                    compressed_bytes: pinned.map_or(0, |p| p.size),
                    unpacked_bytes,
                    expected_sha256: pinned.map(|p| p.sha256.to_string()),
                    installed,
                    update_available,
                    is_helper,
                });

            if !pack.languages.iter().any(|l| l.eq_ignore_ascii_case(code)) {
                pack.languages.push(code.clone());
            }
            if code.contains('-') || code.contains('_') {
                pack.script_variants.push(code.clone());
            }
        }

        let mut list: Vec<LanguagePackInfo> = by_file.into_values().collect();
        list.sort_by(|a, b| {
            a.is_helper
                .cmp(&b.is_helper)
                .then(a.display_name.cmp(&b.display_name))
        });
        list
    }

    /// Resolves the unpacked disk path for a specific language code if installed and compatible.
    pub fn find_installed_model_for_language(&self, lang_code: &str) -> Option<PathBuf> {
        let resolved = self.resolve();
        let entry = resolved.get(lang_code)?;
        if entry.version > Self::engine_version() {
            return None;
        }
        let unpacked = unpacked_file_name(&url_file_name(&entry.model));
        let path = self.models_dir.join(&unpacked);
        if path.exists() {
            if let Some(meta) = self.read_meta(&unpacked)
                && meta.version > Self::engine_version()
            {
                return None;
            }
            Some(path)
        } else {
            None
        }
    }

    /// Resolves installed helper model paths (`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).
    pub fn helper_paths(&self) -> (Option<PathBuf>, Option<PathBuf>, Option<PathBuf>) {
        (
            self.find_installed_model_for_language("silero-vad"),
            self.find_installed_model_for_language("tinylid"),
            self.find_installed_model_for_language("tinypar"),
        )
    }

    /// Returns installed language codes usable for TinyLID candidate restriction.
    pub fn installed_language_codes(&self) -> Vec<String> {
        let mut langs = Vec::new();
        for pack in self.list_packs() {
            if pack.installed && !pack.is_helper {
                langs.extend(pack.languages);
            }
        }
        langs
    }

    /// Downloads, verifies SHA-256, unpacks atomically, and registers a model pack by file name or helper id.
    pub fn install_pack<F>(
        &self,
        pack_id_or_file: &str,
        strict_offline_mode: bool,
        cancel_flag: Arc<AtomicBool>,
        on_progress: F,
    ) -> Result<LanguagePackInfo>
    where
        F: FnMut(DownloadProgress),
    {
        if strict_offline_mode {
            return Err(CoreError::Network(
                "strict offline mode prevents downloading model packs; import a local pack instead"
                    .into(),
            ));
        }

        let pack = self
            .list_packs()
            .into_iter()
            .find(|p| {
                p.id == pack_id_or_file
                    || p.file_name == pack_id_or_file
                    || p.languages
                        .iter()
                        .any(|l| l.eq_ignore_ascii_case(pack_id_or_file))
            })
            .ok_or_else(|| {
                CoreError::Model(format!("unknown or incompatible pack '{pack_id_or_file}'"))
            })?;

        let dest_unpacked = self.models_dir.join(&pack.unpacked_file_name);
        let unpacked_sha = download_and_unpack(
            &pack.model_url,
            &dest_unpacked,
            pack.expected_sha256.as_deref(),
            &cancel_flag,
            on_progress,
        )?;

        let meta = InstalledModelMeta {
            file_name: pack.file_name.clone(),
            model_url: pack.model_url.clone(),
            version: pack.version,
            sha256_gz: pack.expected_sha256.clone(),
            sha256_unpacked: unpacked_sha,
            languages: pack.languages.clone(),
            installed_at: jiff::Timestamp::now().to_string(),
        };
        self.write_meta(&pack.unpacked_file_name, &meta)?;

        self.list_packs()
            .into_iter()
            .find(|p| p.id == pack.id)
            .ok_or_else(|| CoreError::Model("installed pack vanished unexpectedly".into()))
    }

    /// Manually imports an offline `.tzf`, `.tzf.gz`, `.onnx`, `.onnx.gz`, `.bin`, `.bin.gz`, `.tpar`, or `.tpar.gz` file.
    pub fn import_offline_pack(&self, source_path: &Path) -> Result<LanguagePackInfo> {
        let src_name = source_path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| CoreError::InvalidInput("invalid model filename".into()))?;

        let matching = self
            .list_packs()
            .into_iter()
            .find(|p| p.file_name == src_name || p.unpacked_file_name == src_name)
            .ok_or_else(|| {
                CoreError::Model(format!(
                    "file '{src_name}' does not match a known TinyASR v{} pack",
                    Self::engine_version()
                ))
            })?;

        let dest_unpacked = self.models_dir.join(&matching.unpacked_file_name);
        let unpacked_sha = if src_name.ends_with(".gz") {
            let gz_sha = compute_file_sha256(source_path)?;
            if let Some(ref expected) = matching.expected_sha256
                && !gz_sha.eq_ignore_ascii_case(expected)
            {
                return Err(CoreError::Model(format!(
                    "SHA-256 mismatch on '{src_name}': expected {expected}, got {gz_sha}"
                )));
            }
            gunzip_to_atomic(source_path, &dest_unpacked)?
        } else {
            let tmp = dest_unpacked.with_extension("import.tmp");
            fs::copy(source_path, &tmp)
                .map_err(|e| CoreError::Model(format!("failed copying model file: {e}")))?;
            let sha = compute_file_sha256(&tmp)?;
            fs::rename(&tmp, &dest_unpacked)
                .map_err(|e| CoreError::Model(format!("failed activating model file: {e}")))?;
            sha
        };

        let meta = InstalledModelMeta {
            file_name: matching.file_name.clone(),
            model_url: matching.model_url.clone(),
            version: matching.version,
            sha256_gz: matching.expected_sha256.clone(),
            sha256_unpacked: unpacked_sha,
            languages: matching.languages.clone(),
            installed_at: jiff::Timestamp::now().to_string(),
        };
        self.write_meta(&matching.unpacked_file_name, &meta)?;

        self.list_packs()
            .into_iter()
            .find(|p| p.id == matching.id)
            .ok_or_else(|| CoreError::Model("imported pack could not be indexed".into()))
    }

    /// Removes an installed pack and its metadata sidecar from disk.
    pub fn remove_pack(&self, pack_id: &str) -> Result<()> {
        let safe_id = sanitize_pack_id(pack_id)?;
        let unpacked_path = self.models_dir.join(safe_id);
        if unpacked_path.exists() {
            fs::remove_file(&unpacked_path)
                .map_err(|e| CoreError::Model(format!("failed deleting model: {e}")))?;
        }
        let meta_path = self.meta_path(safe_id);
        if meta_path.exists() {
            let _ = fs::remove_file(&meta_path);
        }
        Ok(())
    }

    /// Verifies an installed pack's unpacked SHA-256 checksum against its sidecar metadata.
    pub fn verify_pack_integrity(&self, pack_id: &str) -> Result<bool> {
        let safe_id = sanitize_pack_id(pack_id)?;
        let unpacked_path = self.models_dir.join(safe_id);
        if !unpacked_path.exists() {
            return Ok(false);
        }
        let Some(meta) = self.read_meta(safe_id) else {
            return Ok(true);
        };
        let actual = compute_file_sha256(&unpacked_path)?;
        Ok(actual.eq_ignore_ascii_case(&meta.sha256_unpacked))
    }

    /// Computes total disk footprint of installed models.
    pub fn storage_stats(&self) -> ModelStorageStats {
        let packs = self.list_packs();
        let total_bytes = packs.iter().map(|p| p.unpacked_bytes).sum();
        let installed_packs = packs.iter().filter(|p| p.installed && !p.is_helper).count();
        let (vad, lid, para) = self.helper_paths();
        ModelStorageStats {
            models_dir: self.models_dir.display().to_string(),
            total_bytes,
            installed_packs,
            tinyasr_version: Self::engine_version(),
            has_vad: vad.is_some(),
            has_lid: lid.is_some(),
            has_para: para.is_some(),
        }
    }

    fn meta_path(&self, unpacked_name: &str) -> PathBuf {
        self.models_dir.join(format!("{unpacked_name}.meta.json"))
    }

    fn read_meta(&self, unpacked_name: &str) -> Option<InstalledModelMeta> {
        let raw = fs::read_to_string(self.meta_path(unpacked_name)).ok()?;
        serde_json::from_str(&raw).ok()
    }

    fn write_meta(&self, unpacked_name: &str, meta: &InstalledModelMeta) -> Result<()> {
        let path = self.meta_path(unpacked_name);
        let tmp = path.with_extension("json.tmp");
        let payload = serde_json::to_string_pretty(meta)
            .map_err(|e| CoreError::Model(format!("failed serializing model metadata: {e}")))?;
        fs::write(&tmp, payload)
            .map_err(|e| CoreError::Model(format!("failed writing model metadata: {e}")))?;
        fs::rename(&tmp, &path)
            .map_err(|e| CoreError::Model(format!("failed committing model metadata: {e}")))?;
        Ok(())
    }
}

/// Computes lowercase hex SHA-256 of any file on disk using streaming 64 KiB reads.
pub fn compute_file_sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path)
        .map_err(|e| CoreError::Model(format!("failed opening file for hashing: {e}")))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65_536];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| CoreError::Model(format!("failed reading file for hashing: {e}")))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn sanitize_pack_id(pack_id: &str) -> Result<&str> {
    let trimmed = pack_id.trim();
    if trimmed.is_empty()
        || trimmed.contains(['/', '\\', '\0'])
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains("..")
    {
        return Err(CoreError::InvalidInput(format!(
            "invalid model pack identifier '{pack_id}'"
        )));
    }
    Ok(trimmed)
}

fn url_file_name(url: &str) -> String {
    url.rsplit('/').next().unwrap_or("model.tzf.gz").to_string()
}

fn unpacked_file_name(gz_name: &str) -> String {
    gz_name.strip_suffix(".gz").unwrap_or(gz_name).to_string()
}
