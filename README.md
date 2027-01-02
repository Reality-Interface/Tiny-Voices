<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/tiny-voices-logo-16x9-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="logo/tiny-voices-logo-16x9-transparent.png" />
    <img alt="Tiny Voices — Your voice. Your device. Your privacy." src="logo/tiny-voices-logo-16x9-transparent.png" width="540" />
  </picture>

  <p><strong>Your voice. Your device. Your privacy.</strong></p>
  <p>A fast, lightweight voice-to-text app for Windows and macOS that runs 100% on your computer — no internet, no accounts, and no AI cloud.</p>
  <p>Created by <a href="https://www.gowthamsridhar.com/">Gowtham Sridhar</a> · Reality Interface Organization</p>

  <p>
    <a href="https://github.com/sponsors/Reality-Interface"><strong>Support on GitHub Sponsors</strong></a> ·
    <a href="#getting-started">Getting Started</a> ·
    <a href="#what-you-can-do">Features</a> ·
    <a href="#speed--size">Speed & Size</a> ·
    <a href="#documentation">Documentation</a> ·
    <a href="#license">License</a>
  </p>
</div>

> **Help Keep Tiny Voices Alive & Remove OS Install Warnings**
>
> Tiny Voices gives you fast, unlimited offline dictation with **zero accounts, zero cloud fees, zero telemetry, and zero ads**. Maintaining native Windows and macOS releases costs real money — especially **Apple Developer ($99/year)** and **Windows Authenticode Code Signing** certificates needed so installers open smoothly without *"Unverified Developer"* warnings.
>
> If Tiny Voices saves you time or protects your privacy, please consider [**sponsoring Reality Interface on GitHub**](https://github.com/sponsors/Reality-Interface) — every contribution directly funds code-signing keys and future updates.

---

## Why Use Tiny Voices?

- **100% Offline & Private:** Everything runs directly on your laptop. Your microphone audio and transcripts never leave your device.
- **Zero Subscriptions or Logins:** Free to download and use locally with no accounts, limits, or tracking.
- **Runs Smoothly on CPU:** Designed to stay fast and light without needing a dedicated graphics card.
- **Works in Every App:** Press a single shortcut while typing in emails, documents, chat apps, browsers, or code editors.
- **Distraction-Free Grayscale Design:** Clean white-to-black interface in Light, Dark, and High Contrast modes, paired with a tiny floating recording pill.

---

## What You Can Do

| Capability | How It Helps You |
|---|---|
| **Dictate Anywhere** | Hold, toggle, or speak hands-free (`Ctrl+Shift+Space` / `Cmd+Shift+Space`) and insert text cleanly into your active window |
| **Floating Recording Bar** | Shows live mic levels, detected language, and recording timer without stealing focus from your work |
| **Smart Text Cleanup** | Fixes spacing, punctuation, spoken commands (`"new paragraph"`, `"bullet point"`, `"scratch that"`), and code naming without LLMs |
| **Personal Dictionary** | Add names, technical terms, and custom word replacements so your vocabulary stays accurate |
| **Quick Voice Snippets** | Turn short spoken triggers like `"command my email"` into full text templates with today's date or time |
| **Audio File Transcription** | Drop in `.wav`, `.mp3`, `.flac`, `.ogg`, or `.m4a` files locally and export as **TXT**, **SRT**, **VTT**, or **JSON** |
| **75+ Offline Languages** | Automatic spoken-language detection and downloadable language packs verified with SHA-256 checksums |
| **Full Privacy Controls** | Disable history, exclude sensitive apps or password fields automatically, or delete all local data in one click |

For the complete list of built-in capabilities, see **[All Features](docs/features.md)**.

---

## Getting Started

### Supported Systems

| Platform | Target | Status |
|---|---|---|
| **Windows 10 / 11+ (64-bit)** | `x86_64` installer & app | Built & verified locally (live mic hardware testing pending interactive use) |
| **macOS 13+ (Apple Silicon & Intel)** | `arm64` & `x64` `.dmg` | Configured in GitHub Actions (hardware/CI verification pending) |

### Quick Setup
1. Download the latest installer for Windows (`Tiny Voices_*_x64-setup.exe`) or macOS (`Tiny Voices_*.dmg`).
2. Open **Tiny Voices** and follow the guided 5-step setup:
   - Choose your microphone.
   - Install your preferred language pack (or import one offline).
   - Set your dictation shortcut and test it right away.

> **First-Time Security Note:** Until official code-signing certificates are added to automated releases, Windows may show a SmartScreen *"More info → Run anyway"* prompt on first install, and macOS users can approve the first launch in **System Settings → Privacy & Security → Open Anyway**. See [Testing & Code Signing](docs/testing-and-signing.md).

<details>
<summary><strong>Developer Setup & Build Commands</strong></summary>

Prerequisites: **Rust 1.85+**, **Node.js 20+**, and platform build tools (MSVC/LLVM on Windows, Xcode Command Line Tools on macOS).

```bash
npm install
npm run check && npm test && npm run build
cargo clippy --workspace --all-targets --no-deps -- -D warnings
cargo test --workspace
npm run tauri build
```

See **[Build & Setup](docs/build-and-setup.md)** and **[Testing & Code Signing](docs/testing-and-signing.md)** for full instructions across Windows and macOS (including offline model fixtures, auto-start testing, and code signing).

</details>

---

## Speed & Size

Measured directly on **Windows 11 x64** (8-core laptop CPU, no GPU) with quantized offline models:

| Metric | Measured Result |
|---|---|
| **Windows Installer Size** | **~5 MB** (`4.98 MiB`) |
| **App Window Startup** | **~0.35 s** (`348 ms`) |
| **Idle CPU Usage** | **0.13%** |
| **Cold Model Load** | **~0.14 s** (`136 ms`) |
| **Transcribing 10 s Speech Clip** | **~0.20 s** (`196 ms`, ~52× faster than real-time) |

---

## Documentation

| Guide | What You'll Find |
|---|---|
| [All Features](docs/features.md) | Concise inventory of every capability |
| [Local Integration API](docs/local-api.md) | Opt-in loopback automation endpoints & Bearer auth |
| [Privacy & Security](docs/privacy-and-security.md) | Offline guarantees, local storage, and OS safety rules |
| [Windows & macOS Support](docs/platform-support.md) | OS integrations, permissions, and safe text insertion |
| [Troubleshooting](docs/troubleshooting.md) | Quick fixes for microphones, shortcuts, and OS security prompts |
| [Architecture Overview](docs/architecture.md) | Modular crate layout, audio pipeline, and dictation states |
| [Speech Engine](docs/speech-engine.md) | How TinyASR, Silero VAD, TinyLID, and TinyPar fit together |
| [Performance & Benchmarks](docs/performance-and-benchmarks.md) | Reproducible speed, accuracy (WER/CER), and memory numbers |
| [Build & Setup](docs/build-and-setup.md) | Developer environment and compiler configuration |
| [Testing & Code Signing](docs/testing-and-signing.md) | Automated tests, local exclusions, and release signing |

---

## Speech Models & Credits

Tiny Voices' offline speech engine would not exist without the work of these open-source model creators and dataset maintainers:

| Component | Credit & Source | License | Role in Tiny Voices |
|---|---|---|---|
| **TinyASR** | [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr) · [TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) | Apache-2.0 | Fast, CPU-first INT4 speech recognition, punctuation, and timestamps across 75 languages |
| **TinyLID** | Included in [TinyASR](https://github.com/dkaraush/tinyasr) | Apache-2.0 | 78-language spoken language identification |
| **TinyPar** | Included in [TinyASR](https://github.com/dkaraush/tinyasr) | Apache-2.0 | Automatic paragraph splitting for longer transcripts (`>300` chars) |
| **Silero VAD** | [snakers4/silero-vad](https://github.com/snakers4/silero-vad) | MIT | Frame-accurate speech vs. silence detection |
| **YODAS v3 & kotib.ai** | [espnet/yodas3](https://huggingface.co/datasets/espnet/yodas3) · [kotib.ai](https://kotib.ai/) | CC BY 3.0 | Core multilingual training corpus and Uzbek benchmark collaboration |

Full dependency details and pinned revisions are listed in **[NOTICE](NOTICE)** and **[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)**.

---

## License

- **Tiny Voices Software:** Free to download and use for personal or workplace use (`Copyright © 2027 Gowtham Sridhar · Reality Interface Organization`). Source code is published transparently so anyone can inspect and audit privacy guarantees; redistribution, derivative products, and commercial reuse require permission. See **[LICENSE](LICENSE)**.
- **Third-Party Libraries:** Incorporates open-source libraries and speech components including TinyASR, Silero VAD, Tauri, and Symphonia under their respective licenses — see **[NOTICE](NOTICE)** and **[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)**.
