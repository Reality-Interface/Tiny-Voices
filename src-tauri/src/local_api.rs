//! Optional, opt-in local loopback integration API (`http://127.0.0.1:<port>`).
//!
//! Security properties:
//! - Disabled by default (`local_api_enabled = false`).
//! - Binds strictly to IPv4 loopback (`127.0.0.1`), never `0.0.0.0`.
//! - Rejects browser `Origin` headers to prevent cross-site requests.
//! - Requires a per-install 256-bit Bearer token verified in constant time on every route.

use crate::state::AppState;
use serde::Deserialize;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

const MAX_REQUEST_BYTES: usize = 32 * 1024;

#[derive(Debug, Deserialize)]
struct SetLanguagePayload {
    language: Option<String>,
}

/// Generates a fresh 256-bit prefixed Bearer API key for loopback integrations.
#[must_use]
pub fn generate_api_token() -> String {
    format!("tv_{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

/// Reconciles the running loopback HTTP listener with current `local_api_enabled` / `local_api_port`.
pub fn sync_local_api_server(app: &AppHandle, enabled: bool, port: u16) {
    let state = app.state::<AppState>();
    if let Ok(mut guard) = state.local_api_stop.lock()
        && let Some(prev_stop) = guard.take()
    {
        prev_stop.store(true, Ordering::Release);
    }

    if !enabled {
        return;
    }

    let stop_flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut guard) = state.local_api_stop.lock() {
        *guard = Some(Arc::clone(&stop_flag));
    }

    let app_handle = app.clone();
    thread::Builder::new()
        .name("tv-local-api".into())
        .spawn(move || run_listener(app_handle, port, stop_flag))
        .ok();
}

fn run_listener(app: AppHandle, port: u16, stop_flag: Arc<AtomicBool>) {
    let addr = format!("127.0.0.1:{port}");
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(err) => {
            tracing::warn!("local integration API failed binding {addr}: {err}");
            return;
        }
    };
    if let Err(err) = listener.set_nonblocking(true) {
        tracing::warn!("local integration API failed configuring nonblocking socket: {err}");
        return;
    }

    tracing::info!("local integration API listening on http://{addr}");
    while !stop_flag.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                let app_c = app.clone();
                thread::Builder::new()
                    .name("tv-local-api-conn".into())
                    .spawn(move || handle_connection(stream, &app_c))
                    .ok();
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(40));
            }
            Err(err) => {
                tracing::warn!("local integration API accept error: {err}");
                break;
            }
        }
    }
}

fn handle_connection(mut stream: TcpStream, app: &AppHandle) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let mut raw = vec![0u8; MAX_REQUEST_BYTES];
    let n = match stream.read(&mut raw) {
        Ok(0) | Err(_) => return,
        Ok(n) => n,
    };
    let req_text = String::from_utf8_lossy(&raw[..n]);
    let Some((head, body)) = split_head_body(&req_text) else {
        write_json(
            &mut stream,
            400,
            "Bad Request",
            r#"{"error":"malformed HTTP request"}"#,
        );
        return;
    };

    let mut lines = head.lines();
    let Some(req_line) = lines.next() else {
        write_json(
            &mut stream,
            400,
            "Bad Request",
            r#"{"error":"missing request line"}"#,
        );
        return;
    };
    let parts: Vec<&str> = req_line.split_whitespace().collect();
    if parts.len() < 2 {
        write_json(
            &mut stream,
            400,
            "Bad Request",
            r#"{"error":"invalid request line"}"#,
        );
        return;
    }
    let method = parts[0];
    let path = parts[1].split('?').next().unwrap_or(parts[1]);

    let mut has_browser_origin = false;
    let mut host_header: Option<&str> = None;
    let mut auth_header: Option<&str> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let val = v.trim();
            if key.eq_ignore_ascii_case("origin") || key.eq_ignore_ascii_case("referer") {
                has_browser_origin = true;
            } else if key.eq_ignore_ascii_case("host") {
                host_header = Some(val);
            } else if key.eq_ignore_ascii_case("authorization") {
                auth_header = Some(val);
            }
        }
    }

    if has_browser_origin || !is_loopback_host(host_header) {
        write_json(
            &mut stream,
            403,
            "Forbidden",
            r#"{"error":"cross-origin or non-loopback host rejected"}"#,
        );
        return;
    }

    let state = app.state::<AppState>();
    let Ok(settings) = state.storage.load_settings() else {
        write_json(
            &mut stream,
            500,
            "Internal Server Error",
            r#"{"error":"settings unavailable"}"#,
        );
        return;
    };
    if !settings.local_api_enabled || settings.local_api_token.trim().is_empty() {
        write_json(
            &mut stream,
            503,
            "Service Unavailable",
            r#"{"error":"local API disabled"}"#,
        );
        return;
    }

    let token = auth_header
        .and_then(|h| {
            h.strip_prefix("Bearer ")
                .or_else(|| h.strip_prefix("bearer "))
        })
        .map(str::trim)
        .unwrap_or("");
    if !constant_time_eq(token.as_bytes(), settings.local_api_token.as_bytes()) {
        write_json(
            &mut stream,
            401,
            "Unauthorized",
            r#"{"error":"invalid bearer token"}"#,
        );
        return;
    }

    match (method, path) {
        ("GET", "/v1/health") => {
            let payload = serde_json::json!({
                "ok": true,
                "version": env!("CARGO_PKG_VERSION"),
                "offline": true,
                "privacyMode": settings.privacy_mode,
            });
            write_json(&mut stream, 200, "OK", &payload.to_string());
        }
        ("GET", "/v1/status") => {
            let mut snap = state.current_snapshot();
            if settings.privacy_mode {
                snap.partial_text.clear();
                snap.committed_text.clear();
                snap.processed_text.clear();
            }
            let json = serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into());
            write_json(&mut stream, 200, "OK", &json);
        }
        ("GET", "/v1/languages") => {
            let payload = serde_json::json!({
                "installed": state.model_manager.installed_language_codes(),
                "manualLanguage": settings.manual_language,
                "favorites": settings.favorite_languages,
            });
            write_json(&mut stream, 200, "OK", &payload.to_string());
        }
        ("POST", "/v1/dictation/start") => match state.start_dictation(app) {
            Ok(snap) => {
                let json = serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into());
                write_json(&mut stream, 200, "OK", &json);
            }
            Err(err) => {
                let payload = serde_json::json!({ "error": err.to_string() });
                write_json(&mut stream, 409, "Conflict", &payload.to_string());
            }
        },
        ("POST", "/v1/dictation/stop") => match state.stop_and_finalize(app) {
            Ok(mut snap) => {
                if settings.privacy_mode {
                    snap.partial_text.clear();
                    snap.committed_text.clear();
                    snap.processed_text.clear();
                }
                let json = serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into());
                write_json(&mut stream, 200, "OK", &json);
            }
            Err(err) => {
                let payload = serde_json::json!({ "error": err.to_string() });
                write_json(&mut stream, 409, "Conflict", &payload.to_string());
            }
        },
        ("POST", "/v1/dictation/cancel") => {
            state.cancel_dictation(app);
            write_json(&mut stream, 200, "OK", r#"{"cancelled":true}"#);
        }
        ("POST", "/v1/language") => {
            let Ok(req) = serde_json::from_str::<SetLanguagePayload>(body.trim()) else {
                write_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    r#"{"error":"invalid JSON payload"}"#,
                );
                return;
            };
            let target = req.language.unwrap_or_else(|| "auto".into());
            match state.switch_live_language(app, &target) {
                Ok(()) => write_json(&mut stream, 200, "OK", r#"{"updated":true}"#),
                Err(err) => {
                    let payload = serde_json::json!({ "error": err.to_string() });
                    write_json(&mut stream, 400, "Bad Request", &payload.to_string());
                }
            }
        }
        ("POST", "/v1/token/rotate") => {
            use tauri::Emitter;
            let mut next = settings.clone();
            next.local_api_token = generate_api_token();
            match state.storage.save_settings(&next) {
                Ok(()) => {
                    let _ = app.emit("tiny-voices://settings-updated", &next);
                    let payload = serde_json::json!({ "token": next.local_api_token });
                    write_json(&mut stream, 200, "OK", &payload.to_string());
                }
                Err(err) => {
                    let payload = serde_json::json!({ "error": err.to_string() });
                    write_json(
                        &mut stream,
                        500,
                        "Internal Server Error",
                        &payload.to_string(),
                    );
                }
            }
        }
        _ => write_json(
            &mut stream,
            404,
            "Not Found",
            r#"{"error":"unknown endpoint"}"#,
        ),
    }

    let _ = stream.shutdown(Shutdown::Both);
}

fn split_head_body(raw: &str) -> Option<(&str, &str)> {
    raw.split_once("\r\n\r\n")
        .or_else(|| raw.split_once("\n\n"))
}

fn is_loopback_host(host_header: Option<&str>) -> bool {
    let Some(host) = host_header else {
        return true;
    };
    let hostname = host.split(':').next().unwrap_or(host).trim();
    hostname.eq_ignore_ascii_case("localhost") || hostname == "127.0.0.1"
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn write_json(stream: &mut TcpStream, code: u16, status: &str, json: &str) {
    let resp = format!(
        "HTTP/1.1 {code} {status}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{json}",
        json.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tokens_in_constant_time_and_generates_unique_tokens() {
        let t1 = generate_api_token();
        let t2 = generate_api_token();
        assert!(t1.starts_with("tv_"));
        assert_eq!(t1.len(), 67);
        assert_ne!(t1, t2);
        assert!(constant_time_eq(t1.as_bytes(), t1.as_bytes()));
        assert!(!constant_time_eq(t1.as_bytes(), t2.as_bytes()));
        assert!(!constant_time_eq(b"", b""));
        assert!(is_loopback_host(Some("127.0.0.1:48215")));
        assert!(is_loopback_host(Some("localhost:48215")));
        assert!(!is_loopback_host(Some("evil.example.com:48215")));
    }
}
