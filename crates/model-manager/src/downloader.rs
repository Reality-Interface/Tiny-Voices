//! Interruption-safe HTTPS model downloads, SHA-256 verification, gzip unpacking,
//! and atomic file replacement.

use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use tiny_voices_core::{CoreError, Result};

/// Approved download origin prefixes (HTTPS strictly enforced).
const ALLOWED_URL_PREFIXES: &[&str] = &["https://huggingface.co/TelegramMessenger/TinyASR/"];

/// Progress snapshot emitted during model archive downloading and unpacking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub file_name: String,
    pub phase: String,
    pub bytes_downloaded: u64,
    pub total_bytes: Option<u64>,
}

// Use pure-Rust `ring` TLS crypto provider to avoid CMake/NASM build requirements across Windows and macOS.
#[allow(deprecated)]
fn ensure_tls_provider() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

/// Fetches small UTF-8 metadata documents over HTTPS (no HTTP fallback).
pub fn fetch_https_text(url: &str) -> Result<String> {
    ensure_tls_provider();
    validate_https_url(url)?;
    let mut resp = ureq::get(url)
        .call()
        .map_err(|e| CoreError::Network(format!("HTTPS request failed: {e}")))?;
    resp.body_mut()
        .read_to_string()
        .map_err(|e| CoreError::Network(format!("failed reading response text: {e}")))
}

/// Downloads a `.gz` model archive to a temp file, verifies its SHA-256 digest if known,
/// gunzips to a second temp file, and atomically replaces `dest_unpacked`.
/// Returns the lowercase hex SHA-256 of the unpacked file.
pub fn download_and_unpack<F>(
    url: &str,
    dest_unpacked: &Path,
    expected_gz_sha256: Option<&str>,
    cancel_flag: &AtomicBool,
    mut on_progress: F,
) -> Result<String>
where
    F: FnMut(DownloadProgress),
{
    ensure_tls_provider();
    validate_https_url(url)?;
    let file_name = url.rsplit('/').next().unwrap_or("model.gz").to_string();
    let gz_tmp = dest_unpacked.with_extension("download.tmp");

    let mut resp = ureq::get(url)
        .call()
        .map_err(|e| CoreError::Network(format!("model download failed: {e}")))?;
    let total_bytes = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());

    let mut reader = resp.body_mut().as_reader();
    let mut out_file = BufWriter::new(
        File::create(&gz_tmp)
            .map_err(|e| CoreError::Model(format!("failed creating download temp file: {e}")))?,
    );
    let mut gz_hasher = Sha256::new();
    let mut buf = [0u8; 65_536];
    let mut downloaded = 0u64;

    loop {
        if cancel_flag.load(Ordering::Acquire) {
            let _ = fs::remove_file(&gz_tmp);
            return Err(CoreError::Model("download cancelled by user".into()));
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| CoreError::Network(format!("stream read interrupted: {e}")))?;
        if n == 0 {
            break;
        }
        out_file
            .write_all(&buf[..n])
            .map_err(|e| CoreError::Model(format!("disk write failed: {e}")))?;
        gz_hasher.update(&buf[..n]);
        downloaded += n as u64;
        on_progress(DownloadProgress {
            file_name: file_name.clone(),
            phase: "downloading".into(),
            bytes_downloaded: downloaded,
            total_bytes,
        });
    }
    out_file
        .flush()
        .map_err(|e| CoreError::Model(format!("failed flushing download file: {e}")))?;
    drop(out_file);

    let actual_gz_sha = hex::encode(gz_hasher.finalize());
    if let Some(expected) = expected_gz_sha256
        && !actual_gz_sha.eq_ignore_ascii_case(expected)
    {
        let _ = fs::remove_file(&gz_tmp);
        return Err(CoreError::Model(format!(
            "SHA-256 checksum mismatch for {file_name}: expected {expected}, got {actual_gz_sha}"
        )));
    }

    on_progress(DownloadProgress {
        file_name,
        phase: "unpacking".into(),
        bytes_downloaded: downloaded,
        total_bytes,
    });

    let unpacked_sha = gunzip_to_atomic(&gz_tmp, dest_unpacked)?;
    let _ = fs::remove_file(&gz_tmp);
    Ok(unpacked_sha)
}

/// Decompresses a `.gz` archive via a temporary file and atomically swaps it into `dest_unpacked`.
pub fn gunzip_to_atomic(gz_path: &Path, dest_unpacked: &Path) -> Result<String> {
    let unpack_tmp = dest_unpacked.with_extension("unpack.tmp");
    let src = File::open(gz_path)
        .map_err(|e| CoreError::Model(format!("failed opening compressed pack: {e}")))?;
    let mut decoder = GzDecoder::new(BufReader::new(src));
    let mut dst = BufWriter::new(
        File::create(&unpack_tmp)
            .map_err(|e| CoreError::Model(format!("failed creating unpack temp file: {e}")))?,
    );
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65_536];

    loop {
        let n = decoder
            .read(&mut buf)
            .map_err(|e| CoreError::Model(format!("corrupt gzip archive: {e}")))?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])
            .map_err(|e| CoreError::Model(format!("failed writing unpacked model: {e}")))?;
        hasher.update(&buf[..n]);
    }
    dst.flush()
        .map_err(|e| CoreError::Model(format!("failed flushing unpacked model: {e}")))?;
    drop(dst);

    if dest_unpacked.exists() {
        let _ = fs::remove_file(dest_unpacked);
    }
    fs::rename(&unpack_tmp, dest_unpacked)
        .map_err(|e| CoreError::Model(format!("atomic model swap failed: {e}")))?;

    Ok(hex::encode(hasher.finalize()))
}

fn validate_https_url(url: &str) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(CoreError::Network(
            "only HTTPS model downloads are permitted".into(),
        ));
    }
    if !ALLOWED_URL_PREFIXES.iter().any(|pfx| url.starts_with(pfx)) {
        return Err(CoreError::Network(format!(
            "download URL is outside approved Hugging Face TinyASR origin: {url}"
        )));
    }
    Ok(())
}
