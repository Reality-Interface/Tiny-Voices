# Security & Privacy Policy

## Local-First Privacy Guarantees

Tiny Voices is engineered as an offline, privacy-first utility:
- **Zero telemetry or analytics:** No crash reporters, usage beacons, or remote logs.
- **No background recording:** The microphone stream is opened exclusively during active user-initiated dictation and closed immediately afterward.
- **No transcript leakage:** Diagnostic logs never record transcribed text, audio samples, or clipboard contents.
- **Strict offline mode:** Disables all outbound network requests, including catalog refreshes and model downloads.
- **HTTPS + SHA-256 verification:** When downloading language packs from the pinned Hugging Face `TelegramMessenger/TinyASR` catalog, downloads occur strictly over HTTPS and are verified against pinned SHA-256 digests via atomic temporary-file staging before activation.
- **Protected-field and UIPI compliance:** Never overrides Windows UIPI elevation boundaries or injects into detectable password/secure-input fields.

## Supported Versions

Security updates target the latest `0.1.x` release line.

## Reporting a Vulnerability

Please report security issues responsibly through **GitHub Private Vulnerability Reporting** (Security Advisories) rather than opening a public issue. Include:
1. Platform and Tiny Voices version
2. Reproduction steps or proof of concept
3. Impact assessment (focusing on IPC boundaries, Tauri capabilities, model parsing, or text insertion)
