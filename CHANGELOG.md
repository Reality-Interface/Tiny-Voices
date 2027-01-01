# Changelog

All notable changes to **Tiny Voices** are documented in this file following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.0] - 2027-01-01

### Added
- Complete modular Rust workspace (`tiny-voices-core`, `audio-engine`, `speech-engine`, `text-processor`, `platform`, `storage`, `model-manager`, `benchmark`) and Tauri v2 desktop app (`src-tauri`).
- Pure-Rust local speech recognition via `tinyasr` (INT4 Zipformer/Zapformer), `tinylid` language detection, integrated Silero VAD v5/v6, and optional `tinypar` paragraph segmentation.
- Real-time CPAL microphone capture with bounded SPSC ring buffer and Rubato streaming 16 kHz resampling, plus pure-Rust file decoding via Symphonia (WAV, MP3, FLAC, OGG, M4A/AAC).
- System-wide dictation with Push-to-Talk, Toggle, Cancel, Copy-Only, Review-Before-Insert, and Live Chunk Insertion modes.
- Safe cross-platform text insertion abstraction (Win32 `SendInput` Unicode + UIA password-field/elevation guard on Windows; CoreGraphics + Accessibility + `NSPasteboard` on macOS) with race-safe clipboard preservation.
- Deterministic non-LLM text processing (`Raw`, `Clean`, `Custom`), personal dictionary (with TinyASR context biasing), voice snippets/commands with placeholders, and developer mode casing.
- App-specific dictation profiles, strict Privacy Mode, local transcription studio with word timestamps, and performance/accessibility controls.
- Compact non-activating 240x52 floating recording overlay and system tray / menu-bar controls.
- SHA-256 verified Hugging Face TinyASR model manager with offline `.tzf`/`.onnx`/`.bin`/`.tpar` pack import.
