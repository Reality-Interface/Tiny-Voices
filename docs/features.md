# Tiny Voices — Complete Feature Inventory

**Tagline:** *Your voice. Your device. Your privacy.*  
**License:** Tiny Voices Software License (Freeware / Source-Available — see [LICENSE](../LICENSE)) · **Targets:** Windows (10 / 11+ x64) & macOS (Apple Silicon & Intel)

Every feature listed below is implemented across the modular Rust workspace (`crates/*`, `src-tauri`) and Svelte 5 frontend (`src/`). Note: Windows Defender ASR currently blocks running compiled unsigned Rust executables in this local build environment (see [Testing, Benchmarking & Signing](testing-and-signing.md)), and macOS targets require macOS hardware or CI runners to execute.

---

## 1. Offline CPU Speech Engine (`crates/speech-engine`)
- **Zero-cloud ASR:** Powered directly by `dkaraush/tinyasr` (INT4 quantized Zipformer2, API `v10`) — no LLMs, no Whisper, no Python, no accounts, no telemetry.
- **Integrated Silero VAD:** Configurable sensitivity, silence timeout, and speech padding inside TinyASR without duplicate VAD engines.
- **TinyLID Language Detection:** Automatic spoken-language identification constrained to user favorite/installed packs with progressive checkpoints (1 s, 2 s, 5 s, 10 s, 20 s), confidence thresholds (`0.85` / `0.75` / `0.60` / `0.40`), last-confident language fallback, instant manual language switching, and buffered audio replay on switch.
- **TinyPar Paragraph Segmentation:** Optional automatic paragraph breaks on longer utterances (`>300` characters).
- **Streaming Accuracy Controls:** Separate ephemeral partials from finalized commits (`Commit` / `Replace` / `Eou`), word timestamps, Unicode join-aware formatting across Latin, Cyrillic, CJK, and Brahmic/Khmer scripts, plus **Accurate** (beam 4 + second pass) and **Fast** (beam 1 / low-CPU) presets.

## 2. Audio Capture & File Decoding (`crates/audio-engine`)
- **Native Microphone Engine:** `CPAL` capture over WASAPI (Windows) and CoreAudio (macOS) with device enumeration, selection, and disconnect/error reporting.
- **Real-Time Safe Pipeline:** Lock-free 16-second `ringbuf` sample transfer (no allocations, locks, or disk/network I/O in audio callbacks), mono conversion, streaming `Rubato` 16 kHz resampling, live RMS metering, and immediate mic release when idle.
- **Audio Cues & Native File Decoders:** Optional async start/stop chimes; pure-Rust `Symphonia` decoding for `.wav`, `.mp3`, `.flac`, `.ogg`, `.m4a`, and `.aac` with zero FFmpeg dependency.

## 3. System-Wide Dictation & Safe Insertion (`crates/platform`, `src-tauri`)
- **Activation & Shortcuts:** **Push-to-Talk**, **Toggle**, and **Hands-Free** modes; global shortcuts (`CmdOrCtrl+Shift+Space` default) with conflict rollback; active-session `Escape` cancel shortcut.
- **Insertion Modes:** **Auto-Insert**, **Live Chunk Insertion**, **Review Before Insert**, and **Copy Only**.
- **Focus-Safe Native Guarantees:** Captures foreground target PID/app identity at activation and diverts transcript for manual copy if focus changes; refuses password/secure-input fields and Windows UIPI-elevated windows; never automatically presses `Enter`; optionally preserves and conditionally restores clipboard contents (`preserve_clipboard`).
- **Desktop Utility Shell:** Single-instance lock, system tray / macOS menu bar controls, and optional Start at Login (`tauri-plugin-autostart`).

## 4. Deterministic Non-LLM Text Processing (`crates/text-processor`)
- **Three Processing Modes:** **Raw** (engine output unchanged), **Clean** (safe normalization & spoken commands), and **Custom** (adds dictionary replacements and developer formatting).
- **Deterministic Rules:** Unicode NFC normalization, duplicate punctuation cleanup, auto-capitalization, optional isolated filler removal (`um`, `uh`, `erm`), correction markers (`scratch that`, `delete that`), spoken punctuation (`comma`, `period`, `question mark`, quotes/parentheses), `new line` / `new paragraph`, and lists (`bullet point`, `numbered item`).
- **Developer Mode:** Spoken `camelCase`, `snake_case`, `PascalCase`, `kebab-case`, programming symbols (`=>`, `::`, `==`, `===`, braces, brackets, pipes), and spoken file paths (`path src lib rs`).
- **Non-Destructive Traceability:** Always retains `rawText` alongside `processedText`.

## 5. Personal Dictionary, Snippets & App Profiles (`crates/storage`, `crates/text-processor`)
- **Personal Dictionary:** Distinct toggles per term for TinyASR acoustic context biasing (hotwords) vs. case-sensitive/language-scoped post-replacement; live search and JSON/CSV import & export.
- **Voice Snippets & Safe Commands:** Custom spoken triggers with optional command prefix gating (`command <trigger>`), template placeholders (`{{date}}`, `{{time}}`, `{{datetime}}`, `{{weekday}}`, custom vars), and `"undo dictation"` (`Ctrl/Cmd+Z`). Arbitrary shell execution is disallowed.
- **App-Specific Profiles:** Matches Windows executable names (`Code.exe`) or macOS bundle IDs (`com.microsoft.VSCode`) by category (`Email`, `Messaging`, `CodeEditor`, `Browser`, `Documents`, `Custom`) to override language, processing mode, insertion behavior, developer mode, or exclude the app.

## 6. Offline Batch Transcription & Transcript Studio (`src/`, `src-tauri`)
- **Transcribe Files View:** Multi-file offline queue with streaming progress bars, cancellation, per-file language override, and **TXT**, **SRT**, **VTT**, and timestamped **JSON** export via native OS Save dialogs.
- **History & Transcript Studio:** Opt-in transcript history with search, raw-vs-processed comparison, word timestamp inspection, manual editing, copy, and format export.

## 7. Verified Model Manager (`crates/model-manager`)
- **Official TinyASR Catalog:** Lists language packs and helper models (`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`) with compressed/unpacked size, version compatibility (`<= 10`), language codes, and script tags.
- **Integrity & Air-Gapped Support:** HTTPS-only downloads (`ureq` + `rustls`), atomic `.tmp` write/unpack replacement, pinned SHA-256 checksum verification, cancel/remove/re-verify actions, and manual offline pack file import.

## 8. Privacy, Performance, Benchmarks & UI (`src/`, `crates/benchmark`, `src-tauri`)
- **Privacy & Security:** **Privacy Mode** (no transcript retention, disables dictionary context biasing, scrubs PCM audio buffers on `Drop`), **Strict Offline Mode**, Privacy Storage Dashboard (SQLite + model disk footprint), and one-click **Delete All User Data**; restrictive CSP and least-privilege Tauri capabilities.
- **Performance Controls & Diagnostics:** Configurable CPU threads, **Battery Saver Mode**, **Low-Memory Mode**, optional model preloading, idle model unloading (`120s` default), and local diagnostic benchmark (`crates/benchmark` CLI + Settings UI measuring model load ms, inference ms, RTF, WER, CER).
- **UI, Floating Widget & Accessibility:** 8-tab minimalist workspace, compact `240×52` non-activating floating recording overlay with a searchable upward-expanding language dropdown (short code badge + full language name, persisted across restarts), cohesive searchable dropdown in Overview, Command Palette (`Ctrl/Cmd+K`), 5-step resumable onboarding with Step 1 language and text-size pickers, 22 UI locales (`en` default, full `de` support, plus `system` auto-detection with RTL layout for `ar`/`fa`), Light/Dark/System/**High-Contrast** themes, **Reduced Motion**, customizable **Interface Text Size (`95–150%`, `115%` comfortable default)**, adjustable **Transcript Font Size (`14–28 px`, `18 px` default)**, keyboard navigation, audio cues, multi-cue status badges, and Settings **About** + GitHub Sponsors links (**Gowtham Sridhar** / **Reality Interface Organization** / `https://www.gowthamsridhar.com/`).
- **Secured Local Integration API:** Opt-in loopback-only HTTP/1.1 API (`127.0.0.1`) guarded by generated 256-bit `tv_...` Bearer tokens and Origin/Referer/Host checks (see [Local Integration API](local-api.md)).
