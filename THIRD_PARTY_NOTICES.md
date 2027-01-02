# Third-Party Notices & License Inventory

Tiny Voices is distributed under the **Tiny Voices Software License** ([LICENSE](LICENSE)). All third-party open-source dependencies, speech models, and frontend packages are used in compliance with their respective licenses and documented below.

## Speech Recognition & Models

| Component | Source | Pinned Revision | License | Notes |
|---|---|---|---|---|
| **TinyASR** (`tinyasr`) | [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr) | `82df8aaa266baacd80f54f80459028dd24e55b31` | Apache-2.0 | Zero-dependency Rust INT4 Zipformer/Zapformer runtime by Daniil Karaush, includes TinyLID & TinyPar |
| **TinyASR, TinyLID & TinyPar Models** (`*.tzf.gz`, `tinylid.bin.gz`, `tinypar.tpar.gz`) | [TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) | `688bb321efd4609a4ff1378647faba0a6ce4e48e` | Apache-2.0 | Downloaded on demand with SHA-256 verification; trained primarily on [YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (ESPnet, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)) with Uzbek collaboration by [kotib.ai](https://kotib.ai/) |
| **Silero VAD** (`silero_vad.onnx.gz`) | [snakers4/silero-vad](https://github.com/snakers4/silero-vad) | Hosted in TinyASR models tree | MIT | Executed via TinyASR's pure-Rust Silero VAD v5/v6 implementation |

## Core Rust Crates

- `tauri` / `tauri-build` / `tauri-plugin-global-shortcut` / `tauri-plugin-single-instance` / `tauri-plugin-autostart` / `tauri-plugin-dialog` — Apache-2.0 OR MIT
- `cpal` — Apache-2.0 (native WASAPI on Windows, CoreAudio on macOS)
- `rubato` — MIT (streaming audio resampling)
- `ringbuf` — MIT OR Apache-2.0 (lock-free bounded SPSC ring buffer)
- `rusqlite` (bundled SQLite) — MIT (`rusqlite`) + Public Domain (`SQLite`)
- `symphonia` — MPL-2.0 (unmodified library dependency for pure-Rust WAV/MP3/FLAC/OGG/AAC/MP4 audio decoding; no FFmpeg binary required)
- `hound` — Apache-2.0 (WAV fixture generation/export)
- `arboard` — MIT OR Apache-2.0 (clipboard preservation & restore fallback)
- `windows` — MIT OR Apache-2.0 (Win32 `SendInput`, foreground HWND, UI Automation)
- `jiff` — Unlicense OR MIT (timestamps and timezone-aware snippet placeholders)
- `serde` / `serde_json` / `thiserror` / `sha2` / `hex` / `flate2` / `ureq` / `rustls` / `unicode-normalization` — MIT OR Apache-2.0 (and ISC for `ring`/`rustls` primitives)

> **Patent & Codec Note:** Symphonia's `aac` / `isomp4` decoders are pure-Rust MPL-2.0 implementations. Distributors targeting jurisdictions with third-party codec patent considerations may disable the `aac` feature flag in `crates/audio-engine/Cargo.toml` if desired.

## Frontend Packages

- `svelte` / `@sveltejs/vite-plugin-svelte` — MIT
- `bits-ui` — MIT
- `@lucide/svelte` — ISC
- `tailwindcss` / `@tailwindcss/vite` — MIT
- `clsx` / `tailwind-merge` / `tailwind-variants` — MIT
- `@tauri-apps/api` & Tauri JS plugins — Apache-2.0 OR MIT
- `@fontsource/nunito` (`Nunito` wordmark font, Latin 700 subset) — SIL Open Font License 1.1 (The Nunito Project Authors)
