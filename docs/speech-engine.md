# Speech Engine Integration

Tiny Voices integrates **dkaraush/tinyasr** directly as a pinned pure-Rust crate dependency (`third_party/tinyasr`, commit `82df8aaa266baacd80f54f80459028dd24e55b31`, API version `10`, Apache-2.0).

## Models & Runtime Components

| Component | Format | Role | Typical Size |
|---|---|---|---|
| **TinyASR** | `.tzf` (INT4 Zipformer/Zapformer) | Acoustic recognition, EOU head, punctuation, timestamps | ~30–38 MiB (`.tzf.gz`) |
| **Silero VAD** | `silero_vad.onnx` (v5 or v6) | Frame-accurate speech/silence detection | ~1.9 MiB (`.onnx.gz`) |
| **TinyLID** | `tinylid.bin` (4-bit Whisper-tiny) | 78-language spoken identification over VAD-filtered speech | ~3.9 MiB (`.bin.gz`) |
| **TinyPar** | `tinypar.tpar` (INT4 TPAR4) | Optional line/paragraph breaks (`> 300` Unicode chars) | ~0.7 MiB (`.tpar.gz`) |

## Model Catalog & Version Rule (`models.json`)

Tiny Voices resolves language packs from the pinned Hugging Face manifest (`TelegramMessenger/TinyASR`, commit `688bb321efd4609a4ff1378647faba0a6ce4e48e`) using upstream's exact per-code resolution rule:
1. Ignore any catalog entry where `entry.version > tinyasr::version()`.
2. Normalize language tags case-insensitively (`_` treated identically to `-`).
3. Keep the highest compatible `version` per language code (first entry wins on tie).
4. Verify SHA-256 digests against pinned LFS checksums before atomic `.tmp` → final unpack/rename.

## Streaming vs. Batch Recognition

- **Live dictation (`tinyasr::Session`)**:
  - Receives 16 kHz mono `f32` chunks.
  - Emits `Partial { open, tail }` (displayed ephemerally, never treated as committed), `Commit(words)` (finalized words with timestamps and `join` spacing), `Eou { at, p }` (end-of-turn probability), and `Replace(words)` (full-session paragraph formatting at `finish()` when TinyPar is enabled).
  - Supports **Fast** (`beam = 1`, `low_cpu = true` option) and **Accurate** (`beam = 4`) modes, plus an optional second-pass `Transcription` polish on retained session audio when requested.
- **File transcription (`tinyasr::Transcription`)**:
  - Processes finished audio via full-context sliding window (`~2–3 MiB` audio RAM regardless of duration).
  - Emits timestamped words compatible with TXT, SRT, VTT, and JSON export.

## Spoken Language Identification (`TinyLID`)

TinyASR enforces **one language code per recognition session** (no arbitrary mid-sentence multilingual code-switching).

1. Candidate list is restricted to languages the user enabled/downloaded (plus optional keyboard/system hints), reducing false positives.
2. `tinylid::Model` attaches `silero_vad.onnx` so non-speech audio is excluded.
3. During live auto-detect, detection runs on cumulative buffered speech of the active segment at **1 s, 2 s, 5 s, 10 s, and 20 s** using upstream confidence gates (`0.85` at 1 s, `0.75` at 2 s, `0.60` at ≥5 s, and `0.40` fallback threshold on finish).
4. **Non-blocking live switching**: Selecting a manual language (or returning to `Auto`) from the Overview or popup dropdown persists the setting immediately, checks the warm dual-pack `ModelRuntime` cache (1 pack in Low-Memory Mode), and loads any uncached `.tzf` pack on a helper thread (`tv-lang-loader`) while audio capture keeps draining its 16-second ring buffer smoothly. Short active segments (`≤ 10 s`) replay buffered audio in the new language; longer sessions preserve prior committed speech cleanly and stream forward in the new language without stalling.

## Contextual Biasing

User dictionary phrases (custom names, technical vocabulary) are compiled into TinyASR's shallow-fusion Aho-Corasick `ContextGraph` (`set_context_phrases`), separated explicitly from post-transcription deterministic replacement rules.
