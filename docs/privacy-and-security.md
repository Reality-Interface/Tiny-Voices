# Privacy & Security Architecture

**Tagline:** *Your voice. Your device. Your privacy.*

## Data Guarantees

- **Offline Speech Processing**: All speech recognition, VAD, language identification, and formatting execute 100% locally. Audio and transcripts never leave the machine.
- **No Ephemeral Audio Retention**: By default, microphone audio stays only in bounded in-memory buffers during an active session and is zeroed/dropped immediately after transcription or cancellation.
- **Opt-In Transcript History**: History persistence in SQLite is user-controlled (`history_enabled`) with configurable retention limits and instant one-click wipe.
- **Privacy Mode**: One toggle disables transcript history, drops raw audio immediately, ignores app-context biasing, and enables strict offline mode.
- **Strict Offline Mode**: Blocks all outbound HTTPS requests (including `models.json` catalog refreshes). Users can still import verified `.tzf` / `.onnx` / `.bin` / `.tpar` model files offline.

## Security Boundaries

- **Least-Privilege Tauri Capabilities**:
  - `src-tauri/capabilities/default.json` grants only scoped IPC and explicit plugin permissions for `main`.
  - `src-tauri/capabilities/overlay.json` restricts `overlay` to minimal event/command access.
  - No unrestricted `fs` or `shell` plugin permissions are exposed to the webview.
- **Content Security Policy (CSP)**: Configured in `src-tauri/tauri.conf.json` to block remote scripts, frames, and external network calls from the webview (`default-src 'self'`).
- **Sanitized Logging**: Diagnostic logs redact transcript text, dictionary values, and snippet contents.
- **Safe Snippets & Commands**: Spoken triggers expand static/template text (such as `{{date}}`, `{{time}}`, saved variables) only. Arbitrary shell commands are never executed from speech.
- **Model Integrity**: Catalog downloads require HTTPS and verify SHA-256 checksums before unpacking `.tmp` files into the active model store.
