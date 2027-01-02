<div align="center">
  <img alt="Tiny Voices — Your voice. Your device. Your privacy." src="logo/tiny-voices-logo-16x9-banner.png" width="540" />

  <p><strong>Your voice. Your device. Your privacy.</strong></p>
  <p>A fast, lightweight voice-to-text app for Windows and macOS that runs 100% on your computer — no internet, no accounts, and no AI cloud.</p>
  <p>Created by <a href="https://www.gowthamsridhar.com/">Gowtham Sridhar</a> · Reality Interface Organization</p>

  <p>
    <a href="https://github.com/sponsors/Reality-Interface">
      <img alt="Sponsor Tiny Voices on GitHub" src="https://img.shields.io/badge/Sponsor_Tiny_Voices-111111?style=for-the-badge&logo=githubsponsors&logoColor=ea4aaa" />
    </a>
  </p>

  <p>
    <a href="#download--install">Download &amp; Install</a> ·
    <a href="#what-you-can-do">Features</a> ·
    <a href="#speed--size">Speed &amp; Size</a> ·
    <a href="#documentation">Documentation</a> ·
    <a href="#license">License</a>
  </p>
</div>

> **Support Tiny Voices & Help Remove OS Security Warnings**
>
> Tiny Voices gives you fast, unlimited offline dictation with **zero accounts, zero cloud fees, zero telemetry, and zero ads**. Publishing trusted native installers costs real money — especially **Apple Developer ($99/year)** and **Windows Authenticode Code Signing** certificates needed so installers open smoothly without *"Unverified Developer"* warnings.
>
> If Tiny Voices helps your daily workflow or protects your privacy, [**sponsor Reality Interface on GitHub**](https://github.com/sponsors/Reality-Interface) — every contribution goes directly toward code-signing certificates and ongoing maintenance.

---

## Why Use Tiny Voices?

- **100% Offline & Private:** Everything runs directly on your laptop. Your microphone audio and transcripts never leave your device.
- **Zero Subscriptions or Logins:** Free to download and use locally with no accounts, limits, or tracking.
- **Runs Smoothly on CPU:** Designed to stay fast and light without needing a dedicated graphics card.
- **Works in Every App:** Press a single shortcut while typing in emails, documents, chat apps, browsers, or code editors.
- **Distraction-Free Grayscale Design:** Clean white-to-black interface in Light, Dark, and High Contrast modes, paired with a tiny floating recording pill.

---

## Download & Install

[**Download the Latest Release**](https://github.com/Reality-Interface/Tiny-Voices/releases/latest) — always points directly to the newest Windows and macOS installers.

### Supported Systems

| Platform | Package on GitHub Releases | Status |
|---|---|---|
| **Windows 10 / 11+ (64-bit)** | `Tiny Voices_*_x64-setup.exe` or `.msi` | Built & verified locally + Windows CI |
| **macOS 15+ (Sequoia, Tahoe 26, Golden Gate 27+)** | `Tiny Voices_*_aarch64.dmg` (Apple Silicon) / `_x64.dmg` (Intel) | Verified on `macos-26` & `macos-15-intel` CI (older EOL macOS ≤14 excluded) |

### Quick Install Steps

1. Open the [**Latest Release page**](https://github.com/Reality-Interface/Tiny-Voices/releases/latest) and download the installer for your OS (`.exe` / `.msi` for Windows, or `.dmg` matching Apple Silicon vs. Intel for Mac).
2. **Windows:** Double-click the installer to install cleanly into your user folder (no Admin prompt needed).
   - *First-launch prompt (until signing is funded):* If SmartScreen shows *"Windows protected your PC"*, click **More info → Run anyway**.
3. **macOS:** Open the `.dmg` and drag **Tiny Voices** into **Applications**.
   - *First-launch prompt (until Apple Notarization is funded):* Right-click (or go to **System Settings → Privacy & Security**) and choose **Open Anyway**.
4. **Setup Wizard:** Launch **Tiny Voices**, pick your **App Language** (22 languages supported), grant Microphone (and Accessibility on macOS), install your preferred offline speech packs, pick your hotkey (`Ctrl+Shift+Space` / `Cmd+Shift+Space`), and dictate anywhere.

<details>
<summary><strong>Verify Release Integrity & Developer Build Instructions</strong></summary>

Every release ships `SHA256SUMS-*.txt` checksums alongside the installers.

For local builds from source (requires **Rust 1.85+**, **Node.js 24+ / 20+**, MSVC/LLVM on Windows or Xcode CLI on macOS):

```bash
npm install
npm run check && npm test && npm run build
cargo clippy --workspace --all-targets --no-deps -- -D warnings
cargo test --workspace
npm run tauri build
```

See **[Build & Setup](docs/build-and-setup.md)** and **[Testing & Code Signing](docs/testing-and-signing.md)** for full details.

</details>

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

## Speed & Size

Measured directly on **Windows 11 x64** (8-core laptop CPU, no GPU) with quantized offline models:

| Metric | Measured Result |
|---|---|
| **Windows Installer Size** | **~5.2 MB** (`5.22 MiB`) |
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
