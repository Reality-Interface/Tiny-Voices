# Performance & Benchmarks

## Design Targets

| Metric | Target | Architecture Strategy |
|---|---|---|
| Base installer (no bundled models) | `< 25 MB` / arch | LTO + symbol stripping, tiny Rust workspace, zero Chromium/Python/ONNX Runtime |
| Compressed frontend assets | `< 1 MB` | Svelte 5 compiled output, Tailwind v4 tree-shaking, split `overlay.html` entry |
| Idle CPU usage | `< 1%` | Event-driven state machine, no background polling timers, mic closed while idle |
| Warm recording activation | `< 150 ms` | Optional preloaded `Models` (~120 MiB RAM), fast CPAL stream open |
| Cold startup | `< 2 s` | Lazy model load, minimal SQLite migration check |
| Short dictation finalize | `< 1 s` | Streaming transducer + pause-compressed full-context beam pass |

## Memory-Saving Controls

- **Model Preloading vs. On-Demand Unload**: Configurable idle unload timer frees the ~120 MiB ASR model + ~31 MiB TinyLID weights when inactive.
- **Low-Memory Mode**: Unloads TinyLID immediately after detection and keeps single-file audio decoding within TinyASR's ~2–3 MiB sliding window.
- **Battery Saver / Thread Control**: Exposes `fast` mode (`beam = 1`, `low_cpu = true`) and explicit CPU thread count capping (`tinyasr::Models::set_threads`).

## Measured Results (Windows 11 x64, 8 Logical Cores, CPU-Only Release LTO)

| Metric | Target | Measured Value |
|---|---|---|
| Base NSIS installer (`Tiny Voices_0.1.0_x64-setup.exe`) | `< 25 MB` | **4.98 MiB** (`5,220,532` B) |
| Release binary (`tiny-voices.exe` / `benchmark.exe`) | Minimal | **18.04 MiB** / **3.22 MiB** |
| Compressed frontend assets (`vite build`) | `< 1 MB` | **~84.5 kB** gzipped |
| Cold window ready time | `< 2 s` | **348 ms** |
| Idle CPU usage (full process tree) | `< 1%` | **0.130%** |
| Idle Rust host memory | Minimal | **9.15 MiB** Private (**45.96 MiB** Working Set) |
| Total process-tree memory (host + dual WebView2 instances) | Low RAM | **226.88 MiB** Private (**490.62 MiB** Working Set incl. shared OS Edge pages) |
| Cold ASR + VAD model load (`en-ru-uk.tzf` + `silero_vad.onnx`) | `< 150 ms` warm | **136 ms** |

### Speech Benchmarks (`en-ru-uk.tzf`, 4 Threads, CPU-Only)

| Sample | Mode | Duration | Load Time | Inference | RTF | WER / CER |
|---|---|---|---|---|---|---|
| LibriSpeech (`librispeech_mr_quilter.wav`) | Accurate (`beam=4`) | `5,855 ms` | `136 ms` | **78 ms** | **0.0133×** | **0.000 / 0.000** |
| LibriSpeech (`librispeech_mr_quilter.wav`) | Fast (`beam=1`) | `5,855 ms` | `138 ms` | **52 ms** | **0.0089×** | `0.118 / 0.024` |
| Belinda (`belinda.wav`) | Accurate (`beam=4`) | `10,166 ms` | `138 ms` | **196 ms** | **0.0193×** | — (no reference text) |

## Benchmark Harness (`crates/benchmark`)

Run reproducible local benchmarks (cold load time, warm inference latency, real-time factor RTF, and WER/CER against reference transcripts) via:

```bash
cargo run --release -p benchmark -- --data-dir <dir> --wav <file.wav> --lang en --ref "<expected text>"
```

All reported RTF, latency, memory, and WER/CER figures are measured directly on the test hardware and dataset without extrapolating across incompatible corpora. Live microphone, tray, shortcut, and macOS metrics require interactive desktop hardware testing on Windows and Apple Silicon/Intel Macs.
