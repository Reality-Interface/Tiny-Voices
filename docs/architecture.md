# Architecture Overview

Tiny Voices is a local-first desktop dictation and transcription application built on **Tauri v2**, **Rust**, **Svelte 5**, and **TinyASR**.

## Design Principles

- **Zero cloud / zero LLM**: All audio capture, VAD, language ID, ASR, paragraphing, and text formatting run locally on CPU.
- **Business logic in Rust**: The Svelte frontend is a thin reactive presentation layer over typed Tauri IPC commands and events.
- **Real-time audio safety**: CPAL callbacks perform zero allocations, zero disk I/O, and zero inference; audio passes through a lock-free SPSC ring buffer (`ringbuf`) to dedicated worker threads.
- **Explicit platform boundary**: OS-specific window detection, UI Automation / Accessibility checks, secure field guards, and keyboard/paste insertion live solely in `crates/platform/`.

## Repository Structure

```text
Tiny Voices/
├── crates/
│   ├── tiny-voices-core/   # Shared DTOs, dictation state machine, error types
│   ├── audio-engine/       # CPAL capture, device enumeration, Rubato 16 kHz resampling, Symphonia file decoding
│   ├── speech-engine/      # TinyASR, TinyLID, Silero VAD, TinyPar integration + streaming/batch pipelines
│   ├── text-processor/     # Deterministic Raw/Clean/Custom formatting, snippets, dictionary, dev casing
│   ├── platform/           # Cross-platform OS traits + Windows (Win32/WASAPI/UIA) & macOS (AppKit/AX/CGEvent)
│   ├── storage/            # SQLite migrations, settings, dictionary, snippets, profiles, opt-in history
│   ├── model-manager/      # TinyASR models.json resolver, SHA-256 verification, HTTPS atomic downloader
│   └── benchmark/          # Latency, RTF, RSS memory, and WER/CER benchmark harness
├── src-tauri/              # Tauri v2 app binary, IPC handlers, tray, global shortcuts, 240x52 overlay
├── src/                    # Svelte 5 + TypeScript + Tailwind v4 + Bits UI + Lucide UI
├── third_party/tinyasr/    # Pinned unmodified upstream dkaraush/tinyasr runtime (Apache-2.0)
├── tests/                  # End-to-end workspace integration tests
└── docs/                   # Concise technical & user documentation
```

## Speech Processing Pipeline

```text
Microphone (CPAL)
  └─▶ Lock-free SPSC RingBuffer (no alloc in audio callback)
        └─▶ Mono mix + Rubato streaming resample to 16 kHz f32 [-1, 1]
              └─▶ Silero VAD (v5/v6) + TinyLID confidence-gated language detection
                    └─▶ TinyASR Session (streaming partials + full-context commits + EOU)
                          └─▶ Optional TinyPar paragraph breaks (>300 chars)
                                └─▶ Deterministic Text Processor (Raw / Clean / Custom)
                                      └─▶ Safe Platform Text Inserter (UIA/AX guarded)
```

## Dictation State Machine

`Idle` → `LoadingModel` → `Listening` ↔ `SpeechDetected` → `Processing` → `ReadyToInsert` / `Completed` → `Idle` (or `Error` / `Cancelled` at any active state).

- Microphone hardware is opened exclusively when leaving `Idle` and dropped immediately on `Completed`, `Cancelled`, or `Error`.
- Focus changes during dictation divert output to **Review / Manual Copy** instead of pasting into an unintended application.

## IPC & Multi-Window Model

- **Main window (`main`)**: Full management workspace (Overview, History, File Studio, Dictionary, Snippets, Language Packs, App Profiles, Settings + About).
- **Floating overlay (`overlay`)**: Minimal `240×52` non-activating, transparent pill (`overlay.html`) that hides while `Idle`, throttles OS window/tray calls to state transitions only (preventing UI stall at 25 Hz audio updates), and expands upward cleanly when opening its searchable language dropdown while keeping the target window focus-safe.
- **Capabilities**: Split across `src-tauri/capabilities/default.json` and `overlay.json` with least-privilege permissions and strict CSP (`default-src 'self'`). External project links use an allowlisted Rust opener (`open_verified_link`) with no wildcard shell access.
