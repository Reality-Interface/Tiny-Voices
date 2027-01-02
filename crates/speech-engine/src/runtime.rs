//! Thread-safe runtime caching for loaded TinyASR, Silero VAD, TinyPar, and TinyLID models.

use model_manager::ModelManager;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tiny_voices_core::{CoreError, Result};
use tinyasr::Models;
use tinyasr::lid::Model as LidModel;

/// Holds an active immutable `tinyasr::Models` instance alongside the disk path it came from.
pub struct LoadedModels {
    pub pack_path: PathBuf,
    pub supported_langs: Vec<String>,
    pub models: Models,
    pub has_para: bool,
}

/// Manages active ASR and TinyLID model instances in memory, supporting lazy load,
/// dual-pack hot-swapping, thread tuning, and automatic idle unloading for low-RAM devices.
pub struct ModelRuntime {
    cached_asr: Mutex<Vec<Arc<LoadedModels>>>,
    max_asr_packs: Mutex<usize>,
    current_lid: Mutex<Option<Arc<LidModel>>>,
    last_used: Mutex<Instant>,
}

impl Default for ModelRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelRuntime {
    /// Creates an empty runtime; models load lazily unless preloaded explicitly.
    #[must_use]
    pub fn new() -> Self {
        Self {
            cached_asr: Mutex::new(Vec::with_capacity(2)),
            max_asr_packs: Mutex::new(2),
            current_lid: Mutex::new(None),
            last_used: Mutex::new(Instant::now()),
        }
    }

    /// Configures how many recent ASR packs remain warm in RAM (1 in low-memory mode, 2 normally for instant switching).
    pub fn set_low_memory(&self, low_memory: bool) {
        let cap = if low_memory { 1 } else { 2 };
        if let Ok(mut max_g) = self.max_asr_packs.lock() {
            *max_g = cap;
        }
        if let Ok(mut cache) = self.cached_asr.lock() {
            cache.truncate(cap);
        }
        if low_memory {
            self.unload_lid();
        }
    }

    /// Returns optimal CPU thread count (user override, battery-saver cap, or physical/fast core count).
    #[must_use]
    pub fn resolve_threads(requested: u32, battery_saver: bool) -> usize {
        if requested > 0 {
            return requested as usize;
        }
        let cores = recommended_threads();
        if battery_saver {
            (cores / 2).max(1)
        } else {
            cores
        }
    }

    /// Marks the runtime as actively used (resets idle unload timer).
    pub fn touch(&self) {
        if let Ok(mut g) = self.last_used.lock() {
            *g = Instant::now();
        }
    }

    /// Returns elapsed seconds since last recognition call.
    #[must_use]
    pub fn idle_seconds(&self) -> u64 {
        self.last_used.lock().map_or(0, |g| g.elapsed().as_secs())
    }

    /// Unloads cached ASR and TinyLID weights from RAM.
    pub fn unload_all(&self) {
        if let Ok(mut g) = self.cached_asr.lock() {
            g.clear();
        }
        if let Ok(mut g) = self.current_lid.lock() {
            *g = None;
        }
    }

    /// Unloads only TinyLID weights (used in Low-Memory Mode right after language selection).
    pub fn unload_lid(&self) {
        if let Ok(mut g) = self.current_lid.lock() {
            *g = None;
        }
    }

    /// Returns `true` when an ASR language pack is currently resident in memory.
    #[must_use]
    pub fn is_asr_loaded(&self) -> bool {
        self.cached_asr.lock().is_ok_and(|g| !g.is_empty())
    }

    /// Returns a warm cached bundle immediately without disk I/O if already loaded for `lang_code`.
    #[must_use]
    pub fn cached_for_language(
        &self,
        manager: &ModelManager,
        lang_code: &str,
        enable_para: bool,
    ) -> Option<Arc<LoadedModels>> {
        let asr_path = manager.find_installed_model_for_language(lang_code)?;
        let (_, _, para_opt) = manager.helper_paths();
        let want_para = enable_para && para_opt.is_some();
        let mut cache = self.cached_asr.lock().ok()?;
        let pos = cache
            .iter()
            .position(|m| m.pack_path == asr_path && m.has_para == want_para)?;
        let hit = cache.remove(pos);
        cache.insert(0, Arc::clone(&hit));
        Some(hit)
    }

    /// Loads (or reuses cached) TinyASR + Silero VAD + optional TinyPar bundle for `lang_code`.
    pub fn load_for_language(
        &self,
        manager: &ModelManager,
        lang_code: &str,
        threads: usize,
        enable_para: bool,
    ) -> Result<Arc<LoadedModels>> {
        self.touch();

        let asr_path = manager
            .find_installed_model_for_language(lang_code)
            .ok_or_else(|| {
                CoreError::Model(format!(
                    "no installed TinyASR language pack covers '{lang_code}'; install one in Language Packs"
                ))
            })?;
        let (vad_opt, _, para_opt) = manager.helper_paths();
        let vad_path = vad_opt.ok_or_else(|| {
            CoreError::Model("Silero VAD (silero_vad.onnx) is not installed".into())
        })?;
        let want_para = enable_para && para_opt.is_some();

        // Fast path: reuse warm cached model if `.tzf` pack and TinyPar setting match.
        {
            let mut cache = self
                .cached_asr
                .lock()
                .map_err(|_| CoreError::SpeechEngine("ASR cache lock poisoned".into()))?;
            if let Some(pos) = cache
                .iter()
                .position(|loaded| loaded.pack_path == asr_path && loaded.has_para == want_para)
            {
                let hit = cache.remove(pos);
                cache.insert(0, Arc::clone(&hit));
                return Ok(hit);
            }
        }

        let loaded = load_models_from_disk(
            &asr_path,
            &vad_path,
            if enable_para {
                para_opt.as_deref()
            } else {
                None
            },
            threads,
        )?;
        let arc = Arc::new(loaded);

        let max_packs = self.max_asr_packs.lock().map_or(2, |g| *g).max(1);
        let mut cache = self
            .cached_asr
            .lock()
            .map_err(|_| CoreError::SpeechEngine("ASR cache lock poisoned".into()))?;
        cache.retain(|m| m.pack_path != arc.pack_path || m.has_para != arc.has_para);
        cache.insert(0, Arc::clone(&arc));
        cache.truncate(max_packs);
        Ok(arc)
    }

    /// Loads (or reuses cached) TinyLID model with Silero VAD attached.
    pub fn load_lid(
        &self,
        manager: &ModelManager,
        threads: usize,
    ) -> Result<Option<Arc<LidModel>>> {
        self.touch();
        let (vad_opt, lid_opt, _) = manager.helper_paths();
        let (Some(vad_path), Some(lid_path)) = (vad_opt, lid_opt) else {
            return Ok(None);
        };

        {
            let guard = self
                .current_lid
                .lock()
                .map_err(|_| CoreError::SpeechEngine("TinyLID cache lock poisoned".into()))?;
            if let Some(ref lid) = *guard {
                return Ok(Some(Arc::clone(lid)));
            }
        }

        let mut lid = LidModel::from_file(&lid_path)
            .map_err(|e| CoreError::Model(format!("failed loading TinyLID: {e}")))?;
        let vad_bytes = fs::read(&vad_path)
            .map_err(|e| CoreError::Model(format!("failed reading Silero VAD: {e}")))?;
        lid.set_vad(&vad_bytes).map_err(|e| {
            CoreError::Model(format!("failed attaching Silero VAD to TinyLID: {e}"))
        })?;
        lid.set_threads(threads.max(1));

        let arc = Arc::new(lid);
        let mut guard = self
            .current_lid
            .lock()
            .map_err(|_| CoreError::SpeechEngine("TinyLID cache lock poisoned".into()))?;
        *guard = Some(Arc::clone(&arc));
        Ok(Some(arc))
    }
}

fn load_models_from_disk(
    asr_path: &Path,
    vad_path: &Path,
    para_path: Option<&Path>,
    threads: usize,
) -> Result<LoadedModels> {
    let mut models = Models::load_file(asr_path, vad_path).map_err(|e| {
        CoreError::Model(format!(
            "failed loading TinyASR pack '{}': {e}",
            asr_path.display()
        ))
    })?;

    let mut has_para = false;
    if let Some(para) = para_path
        && para.exists()
    {
        models
            .set_para_file(Some(para))
            .map_err(|e| CoreError::Model(format!("failed loading TinyPar model: {e}")))?;
        has_para = true;
    }

    models.set_threads(threads.max(1));
    let supported_langs = models.langs().into_iter().map(str::to_string).collect();

    Ok(LoadedModels {
        pack_path: asr_path.to_path_buf(),
        supported_langs,
        models,
        has_para,
    })
}

/// Returns recommended fast/physical thread count following `tinyasr.h` guidance.
#[must_use]
pub fn recommended_threads() -> usize {
    let logical = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        logical.clamp(1, 8)
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        // On desktop x86_64/Intel, cap at logical / 2 (approx physical cores) min 2 to avoid HT contention.
        if logical >= 4 {
            (logical / 2).clamp(2, 8)
        } else {
            logical.max(1)
        }
    }
}
