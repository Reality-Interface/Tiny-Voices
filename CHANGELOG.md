# Changelog

All notable changes to **Tiny Voices** are documented in this file following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.0] - 2027-01-01

### Added
- Complete modular Rust workspace (`tiny-voices-core`, `audio-engine`, `speech-engine`, `text-processor`, `platform`, `storage`, `model-manager`, `benchmark`) and Tauri v2 desktop app (`src-tauri`).
- Pure-Rust local speech recognition via `tinyasr` (INT4 Zipformer/Zapformer), `tinylid` language detection, integrated Silero VAD v5/v6, and optional `tinypar` paragraph segmentation.
- Real-time CPAL microphone capture with bounded SPSC ring buffer (`ringbuf` 0.6) and Rubato streaming 16 kHz resampling, plus pure-Rust file decoding via Symphonia (WAV, MP3, FLAC, OGG, M4A/AAC).
- System-wide dictation with Push-to-Talk, Toggle, Cancel, Copy-Only, Review-Before-Insert, and Live Chunk Insertion modes, plus OS start-at-login (`--autostart`) synchronized with Windows Startup and macOS LaunchAgents.
- Safe cross-platform text insertion abstraction (Win32 `SendInput` Unicode + UIA password-field/elevation guard on Windows; CoreGraphics + `AVFoundation` + Accessibility + `NSPasteboard` on macOS) with race-safe clipboard preservation.
- Deterministic non-LLM text processing (`Raw`, `Clean`, `Custom`), personal dictionary (with TinyASR context biasing), voice snippets/commands with `jiff` temporal placeholders, and developer mode casing.
- App-specific dictation profiles, strict Privacy Mode, local transcription studio with word timestamps, refined monochrome Light/Dark/High-Contrast/System themes, customizable **Interface Text Size** (`95–150%`, `115%` comfortable default) & `14–28 px` transcript font size, 22 UI locales (English default, full German parity, RTL Arabic/Persian, system locale auto-detection, and Step 1 setup pickers), cohesive searchable language dropdown (short badge + full language name, persisted to SQLite) in Overview and the floating overlay, Settings About + GitHub Sponsors card (**Gowtham Sridhar** / **Reality Interface Organization** / `https://www.gowthamsridhar.com/`), and performance/accessibility controls.
- Optional opt-in loopback integration API (`src-tauri/src/local_api.rs`, `127.0.0.1`) secured by per-install 256-bit `tv_...` Bearer keys and Origin/Referer/Host rejection.
- Compact non-activating 240x52 floating recording overlay (upward-expanding dropdown, state-transition OS updates) and system tray / menu-bar controls with `v0.1.0` branding and rounded pulse icon assets.
- SHA-256 verified Hugging Face TinyASR model manager with offline `.tzf`/`.onnx`/`.bin`/`.tpar` pack import and auto-favorite language registration.

### Fixed & Security
- Fixed live mid-recording freezes when switching spoken languages: increased capture SPSC ring buffer to 16 s, added dual-pack `ModelRuntime` caching + asynchronous background model swaps (`tv-lang-loader`), prevented 25 Hz Win32/AppKit overlay & tray redraw churn, enabled returning to `Auto` mid-session, locked manual overrides against TinyLID auto-revert, and constrained batch candidates to installed packs.
- Resolved startup `AppState` initialization race causing Onboarding Step 2 permission/device checks to stay stuck on `Checking…`, and added multi-key Windows mic privacy detection, high-DPI overlay positioning, and async global shortcut dispatch.
- Upgraded `rusqlite` (`0.44`, patching SQLite CVE-2026-119375 / RUSTSEC-2026-0459), `ringbuf` (`0.6`, patching RUSTSEC-2026-0293), `vitest` (`5.1.2`), `jsdom` (`31.3.0`), and migrated from unmaintained `chrono` to `jiff` (`1.2`).
